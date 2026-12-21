//! Local editing session. Only Apply changes the project or starting bags.
use super::*;
use crate::rpg_rules::encounter::{Appearance, Garment, Loadout, Slot};

const fn profile(female: bool, garment: Garment, v: [u8; 7]) -> Appearance {
    let [face, skin, hair, beard, hair_color, tunic, leather] = v;
    Appearance {
        garment,
        female,
        face,
        skin,
        hair,
        beard,
        hair_color,
        tunic,
        leather,
    }
}
pub(super) const BUILTINS: [(&str, Appearance); 8] = [
    (
        "Traveller",
        profile(false, Garment::Travel, [2, 2, 0, 1, 2, 2, 1]),
    ),
    (
        "Scout",
        profile(true, Garment::Ranger, [1, 5, 1, 0, 4, 3, 2]),
    ),
    (
        "Knight",
        profile(false, Garment::Surcoat, [3, 1, 8, 2, 3, 5, 4]),
    ),
    ("Mage", profile(false, Garment::Gown, [4, 3, 7, 4, 6, 6, 2])),
    (
        "Smith",
        profile(false, Garment::Apron, [4, 2, 4, 1, 4, 4, 1]),
    ),
    (
        "Rogue",
        profile(true, Garment::Ranger, [5, 3, 7, 0, 4, 2, 5]),
    ),
    (
        "Healer",
        profile(true, Garment::Habit, [0, 1, 9, 0, 3, 4, 0]),
    ),
    (
        "Innkeeper",
        profile(false, Garment::Vest, [4, 3, 0, 3, 5, 4, 0]),
    ),
];
pub(super) const HAIRSTYLES: [&str; 10] = [
    "Swept back",
    "Curls",
    "Cropped",
    "Long",
    "Bald",
    "Tied back",
    "Braids",
    "Cowl",
    "Coif",
    "Veil",
];
pub(super) const BEARDS: [&str; 5] = ["None", "Full", "Goatee", "Moustache", "Long"];
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Edit {
    Open,
    Cancel,
    Apply,
    Reset,
    Random,
    Save,
    Remove(usize),
    Page(i32),
    Preset(usize),
    Turn(i32),
    View(u8),
    Pose(usize),
    Pause,
    Equipment(bool),
    Gear(Slot, i32),
    Female(bool),
    Face(i32),
    Cut(i32),
    Hair(i32),
    Beard(i32),
    Skin(u8),
    HairColor(u8),
    Tunic(u8),
    Leather(u8),
}
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Draft {
    pub look: Appearance,
    pub gear: Loadout,
    presets: Vec<(String, Appearance)>,
}
pub(super) struct Creator {
    pub actor: u32,
    pub draft: Draft,
    pub page: usize,
    pub equipment: bool,
    pub view: u8,
    pub pose: usize,
    pub paused: bool,
    start: Instant,
    elapsed: f32,
    seed: u32,
    undo: Vec<Draft>,
    redo: Vec<Draft>,
}
impl Creator {
    pub fn preset(&self, index: usize) -> Option<(&str, Appearance)> {
        if index < 8 {
            Some(BUILTINS[index])
        } else {
            self.draft
                .presets
                .get(index - 8)
                .map(|(n, a)| (n.as_str(), *a))
        }
    }
    pub fn pages(&self) -> usize {
        1 + self.draft.presets.len().div_ceil(8)
    }
    pub fn seconds(&self) -> f32 {
        self.elapsed
            + if self.paused {
                0.
            } else {
                self.start.elapsed().as_secs_f32()
            }
    }
    fn record(&mut self, old: Draft) {
        if old != self.draft {
            if self.undo.len() >= 64 {
                self.undo.remove(0);
            }
            self.undo.push(old);
            self.redo.clear();
        }
        self.page = self.page.min(self.pages() - 1);
    }
    pub fn history(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(d) = from.pop() {
            to.push(std::mem::replace(&mut self.draft, d));
        }
        self.page = self.page.min(self.pages() - 1);
    }
    pub fn can_save(&self) -> bool {
        self.draft.presets.len() < Appearance::MAX_PRESETS
    }
    pub fn save(&mut self, value: &str) {
        if value.is_empty() || !self.can_save() {
            return;
        }
        let old = self.draft.clone();
        self.draft.presets.push((
            value.chars().take(Appearance::MAX_NAME).collect(),
            self.draft.look,
        ));
        self.page = self.pages() - 1;
        self.record(old);
    }
    fn roll(&mut self, n: u32) -> u8 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed % n) as u8
    }
    fn random(&mut self) -> Appearance {
        let female = self.roll(2) == 1;
        profile(
            female,
            Garment::ALL[self.roll(Garment::ALL.len() as u32) as usize],
            [
                self.roll(6),
                self.roll(7),
                self.roll(10),
                if female { 0 } else { self.roll(5) },
                self.roll(7),
                self.roll(7),
                self.roll(7),
            ],
        )
    }
}
impl Editor {
    pub(super) fn create(&mut self, cmd: Edit) {
        use Edit::*;
        let r = &self.state.project.rules;
        if cmd == Open {
            let Some(b) = self.book.filter(|b| b.tab == library::Tab::Actors) else {
                return;
            };
            if self.lib.costume(r, b.id, None).is_none() {
                return;
            }
            let actor = &r.actors[&b.id];
            self.creator = Some(Creator {
                actor: b.id,
                draft: Draft {
                    look: actor.profile.appearance,
                    gear: actor.loadout(r),
                    presets: r.catalogs.presets.clone(),
                },
                page: 0,
                equipment: false,
                view: 1,
                pose: 0,
                paused: false,
                start: Instant::now(),
                elapsed: 0.,
                seed: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos()
                    | 1,
                undo: vec![],
                redo: vec![],
            });
            self.canvas
                .uploads
                .push((0, direction::END, ui::creator_stage()));
            self.clear_keys();
            return;
        }
        let Some(mut c) = self.creator.take() else {
            return;
        };
        let old = c.draft.clone();
        let a = &mut c.draft.look;
        let shift = |v: u8, d: i32, n: i32| (v as i32 + d).rem_euclid(n) as u8;
        match cmd {
            Open => unreachable!(),
            Cancel => {
                self.clear_keys();
                return;
            }
            Apply => {
                self.clear_keys();
                self.begin();
                let r = &mut self.state.project.rules;
                let actor = r.actors.get_mut(&c.actor).unwrap();
                actor.profile.appearance = c.draft.look;
                actor.profile.loadout = Some(c.draft.gear);
                for &slot in Slot::ALL {
                    if let Some(id) = c.draft.gear.get(slot) {
                        actor.inventory.entry(id).or_insert(1);
                    }
                }
                r.catalogs.presets = c.draft.presets;
                self.commit();
                return;
            }
            Reset => {
                let actor = &r.actors[&c.actor];
                *a = actor.profile.appearance;
                c.draft.gear = actor.loadout(r);
            }
            Random => c.draft.look = c.random(),
            Save => {
                self.rule_text = Some((encounter::Field::Preset, r.actors[&c.actor].name.clone()));
            }
            Remove(i) => {
                if i >= 8 && i < 8 + c.draft.presets.len() {
                    c.draft.presets.remove(i - 8);
                }
            }
            Page(d) => c.page = (c.page as i32 + d).rem_euclid(c.pages() as i32) as usize,
            Preset(i) => {
                if let Some((_, look)) = c.preset(i) {
                    c.draft.look = look;
                }
            }
            Turn(d) => c.view = shift(c.view, d, 8),
            View(i) => c.view = i,
            Pose(i) => {
                c.pose = i;
                c.start = Instant::now();
                c.elapsed = 0.;
                c.paused = false;
            }
            Pause => {
                c.elapsed = c.seconds();
                c.start = Instant::now();
                c.paused = !c.paused;
            }
            Equipment(on) => c.equipment = on,
            Gear(slot, d) => {
                let mut list = vec![None];
                list.extend(library::compatible_items(r, slot).into_iter().map(Some));
                *c.draft.gear.slot_mut(slot) = library::next(&list, c.draft.gear.get(slot), d);
            }
            Female(v) => a.female = v,
            Cut(d) => a.garment.shift(d),
            Face(d) => a.face = shift(a.face, d, 6),
            Hair(d) => a.hair = shift(a.hair, d, 10),
            Beard(d) => a.beard = shift(a.beard, d, 5),
            Skin(v) => a.skin = v,
            HairColor(v) => a.hair_color = v,
            Tunic(v) => a.tunic = v,
            Leather(v) => a.leather = v,
        }
        c.record(old);
        self.creator = Some(c);
    }
}
