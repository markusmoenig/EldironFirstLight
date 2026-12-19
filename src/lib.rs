//! Eldiron: First Light's first built-in brush catalog. No host or GPU is required.
pub mod architecture;
#[cfg(feature = "editor")]
pub mod rpg_color;
pub mod rpg_rules;
pub mod rpg_visual;
pub mod terrain;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Stable across renames, repacking and artwork replacements. Never recycle.
pub type BrushId = u32;

/// Initial placement defaults. The placed object owns its configuration.
/// A server can load these independently of the artwork.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Placement {
    Wall,
    Floor,
    WallLight,
    StandingLight,
    Door,
    SolidProp,
    Chest,
    Pickup,
    Npc,
    Monster,
}

pub fn placement_defaults() -> Result<BTreeMap<BrushId, Placement>, serde_json::Error> {
    serde_json::from_str(include_str!("../assets/brush-rules.json"))
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Catalog {
    pub cell_px: u32,
    pub sheets: BTreeMap<String, String>,
    pub next_brush_index: BrushId,
    pub entries: Vec<Brush>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Brush {
    pub brush_index: BrushId,
    pub id: String,
    pub name: String,
    pub group: String,
    pub sheet: String,
    /// Zero-based [column, row, width, height] in source cells.
    pub frames: Vec<[u32; 4]>,
    /// A second identical sequence on the sheet, excluded from playback.
    #[serde(default)]
    pub duplicate_frames: Vec<[u32; 4]>,
    /// Only explicit loops play automatically. Other frames are poses or states.
    pub frame_ms: Option<u32>,
    /// Provisional assignments stay out of the default picker.
    #[serde(default)]
    pub review: bool,
}

impl Catalog {
    pub fn bundled() -> Result<Self, serde_json::Error> {
        serde_json::from_str(include_str!("../assets/tileset.json"))
    }

    pub fn resolve(&self, index: BrushId) -> Option<&Brush> {
        self.entries.iter().find(|b| b.brush_index == index)
    }

    pub fn by_role(&self, role: &str) -> Option<&Brush> {
        self.entries.iter().find(|b| b.id == role)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_visible_cell_has_one_owner() {
        let catalog = Catalog::bundled().unwrap();
        let mut indices = HashSet::new();
        let mut roles = HashSet::new();
        let cell = catalog.cell_px;
        for b in &catalog.entries {
            assert!(indices.insert(b.brush_index) && b.brush_index < catalog.next_brush_index);
            assert!(roles.insert(&b.id) && !b.name.is_empty());
            assert_eq!(b.id.split_once('.').unwrap().0, b.group);
            assert!(catalog.sheets.contains_key(&b.sheet));
            assert!(!b.frames.is_empty());
            if let Some(ms) = b.frame_ms {
                assert!(ms > 0 && b.frames.len() > 1 && !b.review);
            }
        }
        for (sheet, file) in &catalog.sheets {
            let image = image::open(format!("assets/{file}")).unwrap().into_rgba8();
            let (width, height) = image.dimensions();
            assert_eq!((width % cell, height % cell), (0, 0));
            let mut used = HashSet::new();
            for b in catalog.entries.iter().filter(|b| b.sheet == *sheet) {
                if !b.duplicate_frames.is_empty() {
                    assert_eq!(b.frames.len(), b.duplicate_frames.len());
                    let pixels = |&[x, y, w, h]: &[u32; 4]| {
                        image::imageops::crop_imm(&image, x * cell, y * cell, w * cell, h * cell)
                            .to_image()
                    };
                    for (a, b) in b.frames.iter().zip(&b.duplicate_frames) {
                        assert_eq!(pixels(a), pixels(b));
                    }
                }
                for &[x, y, w, h] in b.frames.iter().chain(&b.duplicate_frames) {
                    assert!(x + w <= width / cell && y + h <= height / cell, "{}", b.id);
                    let mut visible = false;
                    for j in y..y + h {
                        for i in x..x + w {
                            assert!(used.insert((i, j)), "overlap in {}", b.id);
                            visible |= (j * cell..(j + 1) * cell).any(|py| {
                                (i * cell..(i + 1) * cell).any(|px| image.get_pixel(px, py)[3] != 0)
                            });
                        }
                    }
                    assert!(visible, "empty frame in {}", b.id);
                }
            }
            for (x, y, pixel) in image.enumerate_pixels() {
                if pixel[3] != 0 {
                    assert!(
                        used.contains(&(x / cell, y / cell)),
                        "{sheet} R{}C{}",
                        y / cell + 1,
                        x / cell + 1
                    );
                }
            }
        }
    }

    #[test]
    fn default_placements_resolve_without_guessing_from_art() {
        let catalog = Catalog::bundled().unwrap();
        let defaults = placement_defaults().unwrap();
        for id in defaults.keys() {
            let b = catalog.resolve(*id).unwrap();
            assert!(!b.review && b.sheet != "interface");
        }
        for (role, kind) in [
            ("Lights.WallTorch", Placement::WallLight),
            ("Props.Chest", Placement::Chest),
            ("Doors.OakDoor", Placement::Door),
            ("Monsters.Goblin", Placement::Monster),
        ] {
            let brush = catalog.by_role(role).unwrap();
            assert_eq!(defaults[&brush.brush_index], kind);
        }
        assert!(catalog.resolve(catalog.next_brush_index).is_none());
        assert_eq!(catalog.by_role("Lights.WallTorch").unwrap().frames.len(), 4);
        assert_eq!(catalog.by_role("Surfaces.Lava").unwrap().frames.len(), 2);
    }
}

#[cfg(feature = "editor")]
pub mod editor;
