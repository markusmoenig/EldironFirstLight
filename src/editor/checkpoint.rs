//! A checkpoint is bound to the exact authored project. Runtime maps are
//! validated separately and never become the undo baseline or the saved draft.
use super::*;
use crate::rpg_rules::encounter::{Fixtures, Player};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{io::Write, path::PathBuf};

#[derive(Serialize, Deserialize)]
pub(super) struct Save {
    source: String,
    pub(super) project: Project,
    map: usize,
    camera: Camera,
    minute: u16,
    doors: BTreeMap<usize, Doors>,
    opened: Doors,
    player: Player,
    fixtures: Fixtures,
    adventure: adventure::Adventure,
}
impl Editor {
    fn source_id(&self) -> String {
        format!("{:x}", Sha256::digest(self.encode()))
    }
    fn checkpoint_path(&self) -> Result<PathBuf, String> {
        let base = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("HOME"))
            .ok_or("No user folder")?;
        Ok(PathBuf::from(base)
            .join(".eldiron-first-light")
            .join(format!("{}.save", self.source_id())))
    }
    pub(super) fn checkpoint(&mut self, save: bool) -> Result<(), String> {
        let path = self.checkpoint_path()?;
        if save {
            let data = self.checkpoint_bytes()?;
            write_snapshot(&path, &data)?;
        } else {
            let bytes = std::fs::read(path).map_err(|_| "No checkpoint for this project")?;
            self.restore_checkpoint(&bytes)?;
        }
        Ok(())
    }
    pub(super) fn checkpoint_bytes(&self) -> Result<Vec<u8>, String> {
        let s = self.playing.as_ref().ok_or("Start Play first")?;
        if s.adventure.question.is_some() || !s.adventure.queue.is_empty() || s.adventure.rolling {
            return Err("Finish the conversation first".into());
        }
        serde_json::to_vec(&self.save_view()?).map_err(|err| err.to_string())
    }
    pub(super) fn save_view(&self) -> Result<SaveView<'_>, String> {
        let s = self.playing.as_ref().ok_or("Start Play first")?;
        Ok(SaveView {
            source: self.source_id(),
            project: &self.state.project,
            map: self.state.map,
            camera: self.camera,
            minute: s.clock.minute_at(self.now_ms()) as u16,
            doors: &s.doors,
            opened: &self.opened,
            player: &s.player,
            fixtures: &s.fixtures,
            adventure: &s.adventure,
        })
    }
    pub(super) fn restore_checkpoint(&mut self, data: &[u8]) -> Result<(), String> {
        self.restore_save(serde_json::from_slice(data).map_err(|e| e.to_string())?)
    }
    pub(super) fn restore_save(&mut self, mut saved: Save) -> Result<(), String> {
        if saved.source != self.source_id() {
            return Err("Checkpoint belongs to another project revision".into());
        }
        self.validate_project(&mut saved.project, true)?;
        let p = &saved.player;
        let r = &saved.project.rules;
        let c = saved.camera;
        if p.tint.is_some_and(|t| t > 3)
            || p.companions.iter().any(|(id, c)| {
                !r.actors.contains_key(id)
                    || !p.party.contains(id)
                    || !c.equipped.valid(r, &r.actors[id].inventory)
                    || c.spells.iter().any(|s| !r.spells.contains_key(s))
                    || c.position.is_some_and(|(m, l, q)| {
                        !saved.project.index(m).is_some_and(|i| {
                            saved.project.maps[i]
                                .layers()
                                .any(|(z, cells)| z == l && cells.contains_key(&q))
                        })
                    })
            })
            || saved.minute >= 1440
            || !saved
                .project
                .maps
                .get(saved.map)
                .is_some_and(|m| m.has_level(c.level) && m.layer(c.level).contains_key(&c.point()))
            || saved
                .adventure
                .lines
                .iter()
                .filter_map(|page| page.speaker)
                .any(|id| !r.actors.contains_key(&id))
            || p.actor != r.player
            || !p.equipped.valid(r, &p.inventory)
            || p.inventory
                .keys()
                .copied()
                .chain(p.torch)
                .any(|i| !r.items.contains_key(&i))
            || p.spells.iter().any(|i| !r.spells.contains_key(i))
            || p.favorites.iter().any(|i| !p.spells.contains(i))
            || saved
                .adventure
                .fields
                .iter()
                .any(|f| !f.valid(&saved.project))
            || saved
                .adventure
                .visuals
                .iter()
                .any(|v| v.tint > 3 || !r.behaviors.contains_key(&v.b.behavior))
        {
            return Err("Invalid checkpoint".into());
        }
        let now = self.now_ms();
        let session = self.playing.as_mut().ok_or("Start Play first")?;
        session.clock.minute = saved.minute;
        session.clock.start_ms = now;
        session.doors = saved.doors;
        session.adventure = saved.adventure;
        session.test.selected = None;
        session.player = saved.player;
        session.fixtures = saved.fixtures.into();
        self.state.project = saved.project;
        self.state.map = saved.map;
        self.camera = saved.camera;
        self.opened = saved.opened;
        self.preview = self.resolved();
        self.clear_entry();
        self.clear_keys();
        self.poll_changes(true);
        Ok(())
    }
}

#[derive(Serialize)]
pub(super) struct SaveView<'a> {
    source: String,
    project: &'a Project,
    map: usize,
    camera: Camera,
    minute: u16,
    doors: &'a BTreeMap<usize, Doors>,
    opened: &'a Doors,
    player: &'a Player,
    fixtures: &'a Fixtures,
    adventure: &'a adventure::Adventure,
}
pub(super) fn write_snapshot(path: &std::path::Path, data: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|err| err.to_string())?;
    file.write_all(data)
        .and_then(|_| file.as_file().sync_all())
        .map_err(|err| err.to_string())?;
    file.persist(path).map_err(|err| err.to_string())?;
    Ok(())
}
