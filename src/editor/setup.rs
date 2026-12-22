use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Type {
    #[default]
    None,
    Door,
    Chest,
    Trap,
    Chair,
    Bed,
    Lever,
    Plate,
    Secret,
    Book,
    Harvest,
    Plot,
    Station,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Fixture {
    #[serde(default)]
    pub facing: u8,
    #[serde(default)]
    pub hours: u32,
    pub text: u32,
    pub kind: Type,
    pub key: u32,
    pub art: u32,
    #[serde(default)]
    pub max_yield: u32,
    pub amount: u32,
    pub target: [i32; 2],
    pub active: bool,
    #[serde(default)]
    pub sealed: bool,
    pub ready: u32,
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub return_seed: bool,
    #[serde(default)]
    pub station: crate::rpg_rules::encounter::Station,
    #[serde(default)]
    pub planted: bool,
}

use super::library::next;
use super::*;
use crate::rpg_rules::encounter::{Id, Key, Place, Step};
const TYPES: &[(Type, &str)] = &[
    (Type::None, "None"),
    (Type::Door, "Door"),
    (Type::Chest, "Chest"),
    (Type::Trap, "Trap"),
    (Type::Chair, "Chair"),
    (Type::Bed, "Bed"),
    (Type::Lever, "Lever"),
    (Type::Plate, "Pressure plate"),
    (Type::Secret, "Secret passage"),
    (Type::Book, "Book"),
    (Type::Harvest, "Resource"),
    (Type::Plot, "Crop plot"),
    (Type::Station, "Crafting station"),
];

#[derive(Default)]
pub(super) struct Setup {
    pub audio: adventure::Adventure,
    pub open: bool,
    pub page: usize,
    pub variables: bool,
    pub flag: usize,
    pub search: String,
    pub location: Id,
    pub sound: Id,
    pub ingredient: Id,
    pub skill: usize,
    pub local: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Edit {
    Toggle,
    Tab(usize),
    Filter,
    Flag,
    Description,
    Symbols,
    NewFlag,
    Waveform,
    EndPitch,
    Search,
    Usage(usize),
    Location,
    NewLocation,
    Pin,
    Radius,
    LocationName,
    Sound,
    NewSound,
    SoundName,
    Pitch,
    Length,
    Listen,
    Weather(usize),
    Facing,
    Hours,
    Undead,
    Summon,
    Alignment,
    NewSkill,
    Skill,
    Rank,
    Group,
    Gold,
    Loot,
    Min,
    Max,
    Reach,
    Lit,
    Spent,
    Animated,
    Reagent,
    LocalRecipe,
    Days,
    HighYield,
    RenameLook,
    RemoveLook,
    LocalItem,
    MakeVariant,
    Ingredient,
    Units,
    Station,
    Yield,
    Seed,
    ReturnSeed,
    Harvest,
    Variant,
    Appearance,
    Fixture,
    KeyItem,
    Artwork,
    Value,
    TargetX,
    TargetZ,
    Book,
    Range,
    Area,
    SpellPower,
    Duration,
    Destination,
}
impl Edit {
    pub fn text(self) -> bool {
        matches!(
            self,
            Self::Flag
                | Self::Description
                | Self::Search
                | Self::LocationName
                | Self::SoundName
                | Self::Book
                | Self::NewSkill
                | Self::RenameLook
                | Self::Variant
        )
    }
    pub fn button(self) -> bool {
        matches!(
            self,
            Self::Symbols
                | Self::NewFlag
                | Self::MakeVariant
                | Self::RemoveLook
                | Self::NewLocation
                | Self::NewSound
                | Self::Pin
                | Self::Listen
                | Self::Usage(_)
                | Self::Filter
        )
    }
}
pub(super) type Row = (Edit, &'static str, String);
impl Editor {
    pub(super) fn flag_list(&self) -> Vec<String> {
        let q = self.setup.search.to_lowercase();
        let rules = &self.state.project.rules;
        rules
            .symbols(self.setup.variables)
            .into_iter()
            .filter(|k| {
                k.to_lowercase().contains(&q)
                    || rules
                        .registry(self.setup.variables)
                        .get(k)
                        .is_some_and(|v| v.to_lowercase().contains(&q))
            })
            .collect()
    }
    fn flag_uses(&self, key: &str) -> Vec<(usize, Level, Point, String)> {
        let mut hits = Vec::new();
        for (index, map) in self.state.project.maps.iter().enumerate() {
            for (level, cells) in map.layers() {
                for (&p, c) in cells {
                    for b in [c.tile, c.binding, c.ground].into_iter().flatten() {
                        let behavior = &self.state.project.rules.behaviors[&b.behavior];
                        let references = behavior.events.values().any(|g| {
                            g.nodes.iter().any(|(id, step)| {
                                let Step::Op(op) = step else {
                                    return false;
                                };
                                op.key == key
                                    && g.references_symbol(*id, op.kind, self.setup.variables)
                            }) || g.settings.values().any(|s| {
                                s.key
                                    == (if self.setup.variables {
                                        Key::Variable
                                    } else {
                                        Key::Flag
                                    })
                                    && s.name == key
                            })
                        });
                        if references {
                            hits.push((
                                index,
                                level,
                                p,
                                format!("{} · {},{}", map.name, p[0], p[1]),
                            ));
                        }
                    }
                }
            }
        }
        hits
    }
    pub(super) fn setup_rows(&self) -> Vec<Row> {
        use Edit::*;
        let a = &self.setup;
        let r = &self.state.project.rules;
        let item = |id| {
            r.items
                .get(&id)
                .map_or("None", |v| v.name.as_str())
                .to_string()
        };
        let art = |id| {
            if id == 0 {
                "Default".to_string()
            } else {
                self.lib.brush(id).name.clone()
            }
        };
        let mut rows = Vec::new();
        match a.page {
            1 => {
                let weather = r
                    .catalogs
                    .weather
                    .get(&self.map().id)
                    .copied()
                    .unwrap_or_default();
                for (i, label) in ["Rain %", "Fog %", "Storm %"].into_iter().enumerate() {
                    rows.push((Weather(i), label, weather[i].to_string()));
                }
                rows.push((NewLocation, "", "+ Location here".into()));
                rows.push((
                    Location,
                    "Location",
                    r.catalogs
                        .locations
                        .get(&a.location)
                        .map_or("Choose", |l| &l.name)
                        .into(),
                ));
                if let Some(l) = r.catalogs.locations.get(&a.location) {
                    rows.extend([
                        (LocationName, "Name", l.name.clone()),
                        (Radius, "Area radius", l.radius.to_string()),
                        (
                            Pin,
                            "",
                            format!("Move to selection · {},{}", l.point[0], l.point[1]),
                        ),
                    ]);
                }
            }
            2 => {
                let label = if a.variables { "Variable" } else { "Flag" };
                rows.push((
                    Symbols,
                    "",
                    if a.variables {
                        "Show flags"
                    } else {
                        "Show variables"
                    }
                    .into(),
                ));
                rows.push((NewFlag, "", format!("+ {label}")));
                rows.push((
                    Search,
                    "Search",
                    if a.search.is_empty() {
                        format!("All {}s", label.to_lowercase())
                    } else {
                        a.search.clone()
                    },
                ));
                let list = self.flag_list();
                if let Some(name) = list.get(a.flag.min(list.len().saturating_sub(1))) {
                    rows.push((Flag, label, name.clone()));
                    rows.push((
                        Description,
                        "Description",
                        r.registry(a.variables)
                            .get(name)
                            .cloned()
                            .unwrap_or_default(),
                    ));
                    for (i, (_, _, _, label)) in self.flag_uses(name).into_iter().enumerate() {
                        rows.push((Usage(i), "Used by", label));
                    }
                }
            }
            3 => {
                rows.push((NewSound, "", "+ Sound".into()));
                rows.push((
                    Sound,
                    "Sound",
                    r.catalogs
                        .sounds
                        .get(&a.sound)
                        .map_or("Choose", |s| &s.name)
                        .into(),
                ));
                if let Some(s) = r.catalogs.sounds.get(&a.sound) {
                    rows.extend([
                        (SoundName, "Name", s.name.clone()),
                        (Waveform, "Waveform", s.wave.label().into()),
                        (EndPitch, "End Hz (0 = steady)", s.end_hz.to_string()),
                        (Pitch, "Frequency (Hz)", s.hz.to_string()),
                        (Length, "Duration (ms)", s.ms.to_string()),
                        (Listen, "", "Play sound".into()),
                    ]);
                }
            }
            _ => {
                if let Some(b) = self.book.filter(|b| b.id != 0) {
                    match b.tab {
                        library::Tab::Actors => {
                            let p = &r.actors[&b.id].profile;
                            rows.extend([
                                (Alignment, "Alignment", p.alignment.label().into()),
                                (Undead, "Undead", if p.undead { "Yes" } else { "No" }.into()),
                                (Group, "Group size", p.group.max(1).to_string()),
                                (Gold, "Gold on defeat", p.gold.to_string()),
                                (Loot, "Loot", item(p.loot)),
                                (Min, "Min items", p.amount[0].to_string()),
                                (Max, "Max items", p.amount[1].to_string()),
                                (NewSkill, "New skill", "Name…".into()),
                            ]);
                            if let Some((name, value)) = p
                                .skills
                                .iter()
                                .nth(a.skill.min(p.skills.len().saturating_sub(1)))
                            {
                                rows.push((Skill, "Skill", name.clone()));
                                rows.push((Rank, "Starting rank", value.to_string()));
                            }
                        }
                        library::Tab::Items => {
                            let p = &r.items[&b.id].goods;
                            rows.extend([
                                (Reach, "Weapon / light reach", p.reach.to_string()),
                                (Lit, "Lit artwork", art(p.lit)),
                                (Spent, "Spent artwork", art(p.spent)),
                                (
                                    Animated,
                                    "Animate",
                                    if p.animated { "Yes" } else { "No" }.into(),
                                ),
                                (Station, "Required station", p.station.label().into()),
                                (Yield, "Batch size", p.yield_count.max(1).to_string()),
                                (Ingredient, "Recipe ingredient", item(a.ingredient)),
                                (
                                    Units,
                                    "Units needed",
                                    p.recipe.get(&a.ingredient).unwrap_or(&0).to_string(),
                                ),
                                (
                                    Reagent,
                                    "Spell ingredient",
                                    if p.reagent { "Yes" } else { "No" }.into(),
                                ),
                                (
                                    LocalRecipe,
                                    "Recipe availability",
                                    if p.local {
                                        "Local only"
                                    } else {
                                        "All stations"
                                    }
                                    .into(),
                                ),
                                (Days, "Growth days (0 = steps)", p.days.to_string()),
                                (Harvest, "Regrowth steps", p.harvest.to_string()),
                                (Variant, "New appearance", "Name…".into()),
                                (
                                    Appearance,
                                    "Use appearance",
                                    p.appearances
                                        .iter()
                                        .find(|(_, v)| **v == r.items[&b.id].icon)
                                        .map(|(k, _)| k.clone())
                                        .unwrap_or_else(|| art(r.items[&b.id].icon)),
                                ),
                            ]);
                            if let Some((name, _)) = p
                                .appearances
                                .iter()
                                .find(|(_, id)| **id == r.items[&b.id].icon)
                            {
                                rows.push((RenameLook, "Rename appearance", name.clone()));
                                rows.push((RemoveLook, "", "Remove appearance".into()));
                            }
                        }
                        library::Tab::Spells => {
                            let s = &r.spells[&b.id];
                            use super::scripts::{Action as Card, Owner};
                            use crate::rpg_rules::magic::SpellEffect as Fx;
                            let script = self.state.project.script(Owner::Cast(b.id));
                            if script
                                .actions
                                .values()
                                .any(|a| matches!(a, Card::Magic(Fx::Summon { .. })))
                            {
                                rows.push((
                                    Summon,
                                    "Guardian",
                                    r.catalogs
                                        .summon
                                        .get(&b.id)
                                        .and_then(|v| r.actors.get(v))
                                        .map_or("Player likeness", |a| &a.name)
                                        .into(),
                                ));
                            }
                            if self.state.project.aimed(b.id) {
                                rows.push((
                                    Range,
                                    "Range",
                                    if s.range == 0 { 2 } else { s.range }.to_string(),
                                ));
                            }
                            if script.area(s).1 {
                                rows.push((Area, "Wall radius", s.radius.to_string()));
                            }
                            if script.actions.values().any(|a| {
                                matches!(
                                    a,
                                    Card::Magic(
                                        Fx::Member(crate::rpg_rules::magic::MemberSpell::Revive)
                                            | Fx::Field(..)
                                    )
                                )
                            }) {
                                rows.push((SpellPower, "Power", s.power.to_string()));
                            }
                            if script
                                .actions
                                .values()
                                .any(|a| matches!(a, Card::Magic(Fx::Haste | Fx::Expose(_))))
                            {
                                rows.push((Duration, "Effect steps", s.duration.to_string()));
                            }
                            if script.actions.values().any(|a| *a == Card::Travel) {
                                rows.push((
                                    Destination,
                                    "Destination",
                                    r.catalogs
                                        .locations
                                        .get(&s.destination)
                                        .map_or("Entrance", |l| &l.name)
                                        .into(),
                                ));
                            }
                        }
                    }
                } else if let Some(cell) = self
                    .selected
                    .and_then(|p| self.cells().get(&p))
                    .filter(|c| c.gate.is_none())
                {
                    let f = cell.fixture;
                    rows.extend([
                        (
                            Fixture,
                            "Fixture",
                            TYPES.iter().find(|pair| pair.0 == f.kind).unwrap().1.into(),
                        ),
                        (KeyItem, "Key or harvest", item(f.key)),
                        (Artwork, "Active artwork", art(f.art)),
                        (Value, "Damage / yield", f.amount.to_string()),
                        (TargetX, "Target X", f.target[0].to_string()),
                        (TargetZ, "Target Z", f.target[1].to_string()),
                    ]);
                    if f.kind == Type::Chair {
                        rows.truncate(1);
                        rows.push((
                            Facing,
                            "Face",
                            ["North", "East", "South", "West"][(f.facing % 4) as usize].into(),
                        ));
                    }
                    if f.kind == Type::Bed {
                        rows.truncate(1);
                        rows.push((
                            Hours,
                            "Rest hours",
                            if f.hours == 0 { 8 } else { f.hours }.to_string(),
                        ));
                    }
                    if f.kind == Type::Station {
                        rows.truncate(1);
                        rows.push((Station, "Station", f.station.label().into()));
                        rows.push((LocalItem, "Local recipe", item(f.key)));
                    }
                    if matches!(f.kind, Type::Plot | Type::Harvest) {
                        rows.truncate(4);
                        rows.push((
                            HighYield,
                            "Maximum yield",
                            f.max_yield.max(f.amount).to_string(),
                        ));
                        if f.kind == Type::Plot {
                            rows.push((Seed, "Seed", item(f.seed)));
                            rows.push((
                                ReturnSeed,
                                "Return seed",
                                if f.return_seed { "Yes" } else { "No" }.into(),
                            ));
                        }
                    }
                    if cell.binding.is_some_and(|b| {
                        r.behaviors[&b.behavior].speaker.is_some()
                            || matches!(
                                r.behaviors[&b.behavior].owner,
                                Some(crate::rpg_rules::encounter::Owner::Item(_))
                            )
                    }) {
                        rows.push((MakeVariant, "", "Make placement variant".into()));
                    }
                    if f.kind == Type::Book {
                        rows.push((
                            Book,
                            "Read text",
                            r.catalogs.books.get(&f.text).cloned().unwrap_or_default(),
                        ));
                    }
                }
            }
        }
        rows
    }
    pub(super) fn setup_edit(&mut self, k: Edit, d: i32, text: Option<&str>) {
        use Edit::*;
        if self.playing.is_some() {
            return;
        }
        if k == Toggle {
            self.setup.open = !self.setup.open;
            self.setup.page = 0;
            self.events.scroll = 0.;
            return;
        }
        if let Tab(n) = k {
            self.setup.page = n;
            self.events.scroll = 0.;
            return;
        }
        if k == Filter {
            self.setup.local = !self.setup.local;
            return;
        }
        if k == Symbols {
            self.setup.variables = !self.setup.variables;
            self.setup.search.clear();
            self.setup.flag = 0;
            return;
        }
        if k == Search {
            self.setup.search = text.unwrap_or_default().into();
            self.setup.flag = 0;
            return;
        }
        let flags = self.flag_list();
        let idx = self.setup.flag.min(flags.len().saturating_sub(1));
        if let Usage(i) = k {
            if let Some((m, l, p, _)) = flags
                .get(idx)
                .and_then(|f| self.flag_uses(f).get(i).cloned())
            {
                self.show_tiles();
                self.switch_map(m);
                self.camera.level = l;
                self.select(p);
                self.center = p.map(|v| v as f32);
                self.setup.open = false;
            }
            return;
        }
        if k == MakeVariant {
            self.placement_variant();
            return;
        }
        if k == Listen {
            if let Some(s) = self
                .state
                .project
                .rules
                .catalogs
                .sounds
                .get(&self.setup.sound)
            {
                self.setup.audio.play_sound(s);
            }
            return;
        }
        let map = self.map().id;
        let level = self.camera.level;
        let point = self.selected.unwrap_or(self.camera.point());
        let amount = |v: u32, max: u32| {
            text.and_then(|s| s.parse().ok())
                .unwrap_or_else(|| v.saturating_add_signed(d))
                .min(max)
        };
        let shift = |ids: Vec<Id>, old| {
            if ids.is_empty() {
                0
            } else if !ids.contains(&old) {
                ids[0]
            } else {
                next(&ids, old, d)
            }
        };
        let art = |v| {
            shift(
                std::iter::once(0)
                    .chain(
                        self.lib
                            .catalog
                            .entries
                            .iter()
                            .filter(|a| a.sheet != "interface")
                            .map(|a| a.brush_index)
                            .filter(|i| *i != 0),
                    )
                    .collect(),
                v,
            )
        };
        let art_value = match k {
            Artwork => self.cells().get(&point).map(|c| art(c.fixture.art)),
            Lit | Spent => self
                .book
                .and_then(|b| self.state.project.rules.items.get(&b.id))
                .map(|v| art(if k == Lit { v.goods.lit } else { v.goods.spent })),
            _ => None,
        };
        self.begin();
        let a = &mut self.setup;
        let r = &mut self.state.project.rules;
        let items: Vec<_> = std::iter::once(0).chain(r.items.keys().copied()).collect();
        let title = text.unwrap_or_default();
        let new_id = |last: Option<&Id>| last.copied().unwrap_or(0).saturating_add(1);
        match k {
            Weather(i) => {
                let weather = r.catalogs.weather.entry(map).or_default();
                weather[i] = amount(weather[i] as u32, 100) as u8;
            }
            NewLocation => {
                a.location = new_id(r.catalogs.locations.keys().next_back());
                r.catalogs.locations.insert(
                    a.location,
                    Place {
                        name: format!("Location {}", a.location),
                        map,
                        level,
                        point,
                        radius: 2,
                    },
                );
            }
            Location => {
                a.location = shift(r.catalogs.locations.keys().copied().collect(), a.location)
            }
            Pin | LocationName | Radius => {
                if let Some(l) = r.catalogs.locations.get_mut(&a.location) {
                    match k {
                        Pin => {
                            l.point = point;
                            l.map = map;
                            l.level = level
                        }
                        LocationName => l.name = title.into(),
                        _ => l.radius = amount(l.radius, 999),
                    }
                }
            }
            NewSound => {
                a.sound = new_id(r.catalogs.sounds.keys().next_back());
                r.catalogs.sounds.insert(
                    a.sound,
                    crate::rpg_rules::encounter::Sound {
                        name: format!("Cue {}", a.sound),
                        hz: 440,
                        ms: 240,
                        ..Default::default()
                    },
                );
            }
            Sound => a.sound = shift(r.catalogs.sounds.keys().copied().collect(), a.sound),
            SoundName | Pitch | Length | Waveform | EndPitch => {
                if let Some(s) = r.catalogs.sounds.get_mut(&a.sound) {
                    match k {
                        SoundName => s.name = title.into(),
                        Waveform => s.wave.shift(d),
                        EndPitch => s.end_hz = amount(s.end_hz, 5000),
                        Pitch => s.hz = amount(s.hz, 5000).max(40),
                        _ => s.ms = amount(s.ms, 5000).max(20),
                    }
                }
            }
            NewFlag => {
                a.search.clear();
                let names = r.symbols(a.variables);
                let name = (1..)
                    .map(|n| format!("{} {n}", if a.variables { "Variable" } else { "Flag" }))
                    .find(|v| !names.contains(v))
                    .unwrap();
                r.registry_mut(a.variables)
                    .insert(name.clone(), String::new());
                a.flag = r
                    .symbols(a.variables)
                    .iter()
                    .position(|f| *f == name)
                    .unwrap();
            }
            Flag if !flags.is_empty() => {
                if text.is_some() {
                    if r.rename_symbol(a.variables, &flags[idx], title) {
                        a.search.clear();
                        a.flag = r
                            .symbols(a.variables)
                            .iter()
                            .position(|v| v == title)
                            .unwrap();
                    }
                } else {
                    a.flag = (idx as i32 + d).rem_euclid(flags.len() as i32) as usize
                }
            }
            Description if !flags.is_empty() => {
                r.registry_mut(a.variables)
                    .insert(flags[idx].clone(), title.into());
            }
            _ => {
                if let Some(b) = self.book.filter(|b| b.id != 0) {
                    match b.tab {
                        library::Tab::Actors => {
                            let p = &mut r.actors.get_mut(&b.id).unwrap().profile;
                            match k {
                                Undead => p.undead = !p.undead,
                                Alignment => p.alignment.shift(d),
                                NewSkill if !title.is_empty() => {
                                    p.skills.entry(title.into()).or_insert(1);
                                    a.skill = p.skills.keys().position(|v| v == title).unwrap();
                                }
                                Skill if !p.skills.is_empty() => {
                                    a.skill = (a.skill.min(p.skills.len() - 1) as i32 + d)
                                        .rem_euclid(p.skills.len() as i32)
                                        as usize;
                                }
                                Rank => {
                                    let i = a.skill.min(p.skills.len().saturating_sub(1));
                                    if let Some(rank) = p.skills.values_mut().nth(i) {
                                        *rank = amount((*rank).max(0) as u32, 100) as i32;
                                    }
                                }
                                Group => p.group = amount(p.group.max(1).into(), 12).max(1) as u8,
                                Gold => p.gold = amount(p.gold, 99999),
                                Loot => p.loot = shift(items, p.loot),
                                Min => {
                                    p.amount[0] = amount(p.amount[0], 999);
                                    p.amount[1] = p.amount[1].max(p.amount[0]);
                                }
                                Max => p.amount[1] = amount(p.amount[1], 999).max(p.amount[0]),
                                _ => (),
                            }
                        }
                        library::Tab::Items => {
                            let i = r.items.get_mut(&b.id).unwrap();
                            let p = &mut i.goods;
                            match k {
                                Station => p.station.shift(d),
                                Yield => p.yield_count = amount(p.yield_count.max(1), 999).max(1),
                                Reach => p.reach = amount(p.reach, 30),
                                Lit => p.lit = art_value.unwrap(),
                                Spent => p.spent = art_value.unwrap(),
                                Reagent => p.reagent = !p.reagent,
                                LocalRecipe => p.local = !p.local,
                                Days => p.days = amount(p.days, 365),
                                Animated => {
                                    p.animated = !p.animated;
                                    for (name, _) in
                                        p.appearances.iter().filter(|(_, v)| **v == i.icon)
                                    {
                                        if p.animated {
                                            p.still.remove(name);
                                        } else {
                                            p.still.insert(name.clone());
                                        }
                                    }
                                }
                                RenameLook | RemoveLook => {
                                    if let Some(name) = p
                                        .appearances
                                        .iter()
                                        .find(|(_, v)| **v == i.icon)
                                        .map(|(n, _)| n.clone())
                                        && (k == RemoveLook
                                            || (!title.is_empty()
                                                && !p.appearances.contains_key(title)))
                                    {
                                        p.appearances.remove(&name);
                                        p.still.remove(&name);
                                        if k == RenameLook {
                                            p.appearances.insert(title.into(), i.icon);
                                            if !p.animated {
                                                p.still.insert(title.into());
                                            }
                                        }
                                    }
                                }
                                Ingredient => {
                                    a.ingredient = shift(
                                        items.into_iter().filter(|&id| id != b.id).collect(),
                                        a.ingredient,
                                    )
                                }
                                Units
                                    if a.ingredient != 0
                                        && a.ingredient != b.id
                                        && items.contains(&a.ingredient) =>
                                {
                                    let n = amount(
                                        *p.recipe.get(&a.ingredient).unwrap_or(&0) as u32,
                                        999,
                                    );
                                    if n == 0 {
                                        p.recipe.remove(&a.ingredient);
                                    } else {
                                        p.recipe.insert(a.ingredient, n as usize);
                                    }
                                }
                                Harvest => p.harvest = amount(p.harvest, 9999),
                                Variant => {
                                    p.appearances.retain(|_, v| *v != i.icon);
                                    p.appearances.insert(title.into(), i.icon);
                                    p.still.retain(|name| p.appearances.contains_key(name));
                                    if p.animated {
                                        p.still.remove(title);
                                    } else {
                                        p.still.insert(title.into());
                                    }
                                }
                                Appearance => {
                                    let mut ids = Vec::new();
                                    for &id in p.appearances.values() {
                                        if !ids.contains(&id) {
                                            ids.push(id);
                                        }
                                    }
                                    if !ids.is_empty() {
                                        let old = i.icon;
                                        i.icon = shift(ids, i.icon);
                                        p.animated = p
                                            .appearances
                                            .iter()
                                            .any(|(n, v)| *v == i.icon && !p.still.contains(n));
                                        for map in &mut self.state.project.maps {
                                            for cells in std::iter::once(&mut map.cells).chain(
                                                map.storeys.values_mut().map(|l| &mut l.cells),
                                            ) {
                                                for cell in cells.values_mut().filter(|c| {
                                                    c.object == Some(old)
                                                        && c.binding.is_some_and(|t| {
                                                            r.behaviors[&t.behavior].owner
                                                                == b.owner()
                                                        })
                                                }) {
                                                    cell.object = Some(i.icon);
                                                }
                                            }
                                        }
                                    }
                                }
                                _ => (),
                            }
                        }
                        library::Tab::Spells => {
                            let s = r.spells.get_mut(&b.id).unwrap();
                            match k {
                                Summon => {
                                    let n = shift(
                                        std::iter::once(0)
                                            .chain(r.actors.keys().copied())
                                            .collect(),
                                        r.catalogs.summon.get(&b.id).copied().unwrap_or(0),
                                    );
                                    if n == 0 {
                                        r.catalogs.summon.remove(&b.id);
                                    } else {
                                        r.catalogs.summon.insert(b.id, n);
                                    }
                                }
                                Range => {
                                    s.range =
                                        amount(if s.range == 0 { 2 } else { s.range }, 32).max(1)
                                }
                                Area => s.radius = amount(s.radius, 8),
                                SpellPower => s.power = amount(s.power, 999).max(1),
                                Duration => s.duration = amount(s.duration, 999),
                                Destination => {
                                    s.destination = shift(
                                        std::iter::once(0)
                                            .chain(r.catalogs.locations.keys().copied())
                                            .collect(),
                                        s.destination,
                                    )
                                }
                                _ => (),
                            }
                        }
                    }
                } else if let Some(c) = self.state.project.maps[self.state.map]
                    .layer_mut(level)
                    .get_mut(&point)
                {
                    let f = &mut c.fixture;
                    match k {
                        Fixture => {
                            let i = TYPES.iter().position(|v| v.0 == f.kind).unwrap();
                            f.kind =
                                TYPES[(i as i32 + d).rem_euclid(TYPES.len() as i32) as usize].0;
                        }
                        Station => f.station.shift(d),
                        Hours => {
                            f.hours = amount(if f.hours == 0 { 8 } else { f.hours }, 24).max(1)
                        }
                        Facing => f.facing = (f.facing as i32 + d).rem_euclid(4) as u8,
                        Seed => f.seed = shift(items, f.seed),
                        ReturnSeed => f.return_seed = !f.return_seed,
                        HighYield => {
                            f.max_yield = amount(f.max_yield.max(f.amount), 999).max(f.amount)
                        }
                        LocalItem => {
                            f.key = shift(
                                std::iter::once(0)
                                    .chain(
                                        r.items
                                            .iter()
                                            .filter(|(_, i)| {
                                                i.goods.local
                                                    && i.goods.station == f.station
                                                    && !i.goods.recipe.is_empty()
                                            })
                                            .map(|(&id, _)| id),
                                    )
                                    .collect(),
                                f.key,
                            )
                        }
                        KeyItem => f.key = shift(items, f.key),
                        Artwork => f.art = art_value.unwrap(),
                        Value => f.amount = amount(f.amount, 999),
                        TargetX | TargetZ => {
                            let j = usize::from(k == TargetZ);
                            f.target[j] = title
                                .parse()
                                .unwrap_or(f.target[j].saturating_add(d))
                                .clamp(-100000, 100000);
                        }
                        Book => {
                            if f.text == 0 {
                                f.text = new_id(r.catalogs.books.keys().next_back())
                            }
                            r.catalogs.books.insert(f.text, title.into());
                        }
                        _ => (),
                    }
                }
            }
        }
        self.commit()
    }
}

impl Fixture {
    pub fn empty(&self) -> bool {
        self == &Self::default()
    }
}
