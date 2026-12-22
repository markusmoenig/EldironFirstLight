use super::*;
use crate::rpg_rules::{
    behavior::{Output, OutputPort, Wire},
    encounter::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Actors,
    Items,
    Spells,
}
impl Tab {
    pub fn ids(self, r: &Rules) -> Vec<Id> {
        match self {
            Self::Actors => r.actors.keys().copied().collect(),
            Self::Items => {
                let mut ids = r.items.keys().copied().collect::<Vec<_>>();
                ids.sort_by_key(|id| {
                    let i = &r.items[id];
                    (
                        if i.goods.reagent {
                            usize::MAX
                        } else {
                            i.kind as usize
                        },
                        i.goods.order,
                        *id,
                    )
                });
                ids
            }
            Self::Spells => r.spells.keys().copied().collect(),
        }
    }
    pub fn entry(self, r: &Rules, id: Id) -> (&str, Id) {
        match self {
            Self::Actors => (&r.actors[&id].name, r.actors[&id].icon),
            Self::Items => (&r.items[&id].name, r.items[&id].icon),
            Self::Spells => (&r.spells[&id].name, r.spells[&id].icon),
        }
    }
    pub fn art(self, lib: &Library) -> Vec<Id> {
        lib.catalog
            .entries
            .iter()
            .filter(|b| match self {
                Self::Actors => matches!(b.group.as_str(), "Monsters" | "Characters" | "Animals"),
                Self::Items => matches!(
                    b.group.as_str(),
                    "Item icons" | "Items" | "Food" | "Props" | "Lights"
                ),
                Self::Spells => matches!(
                    b.group.as_str(),
                    "Spell icons" | "Effects" | "Lights" | "Items" | "Sky"
                ),
            })
            .map(|b| b.brush_index)
            .collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Tab(Tab),
    Close,
    Select(Id),
    Section(Section),
    ArtPage(i32),
    Icon(Id),
    New,
    Copy,
    Delete,
    Player,
    Humanoid(bool),
    SlotPicker(Option<Slot>),
    KitPage(i32),
    Wear(Slot, Option<Id>),
    Turn(i32),
    Pose(i32),
    Adjust(Prop, i32),
    Toggle(Id),
    Link(i32),
    Reorder(i32),
    SpellPage(i32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    Stat(usize),
    Gold,
    Reward,
    Reaction,
    Routine,
    Kind,
    Model,
    Price,
    Power,
    Range,
    Mana,
    Level,
    Count,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Details,
    Gear,
    Rig,
    Events,
    Art,
}
#[derive(Clone, Copy)]
pub struct Book {
    pub tab: Tab,
    pub id: Id,
    pub section: Section,
    pub scroll: f32,
    pub art: usize,
    pub link: Id,
    pub spells: usize,
    pub slot: Option<Slot>,
    pub kit_page: usize,
    pub direction: u8,
    pub pose: usize,
    pub pose_start: f32,
}
pub const ART: usize = 20;
pub const SPELLS: usize = 4;
pub fn page(current: usize, by: i32, total: usize, size: usize) -> usize {
    current
        .saturating_add_signed(by as isize)
        .min(total.saturating_sub(1) / size)
}
pub fn next<T: Copy + Eq>(list: &[T], value: T, delta: i32) -> T {
    let i = list.iter().position(|v| v == &value).unwrap_or(0);
    list[(i as i32 + delta).rem_euclid(list.len() as i32) as usize]
}
impl Book {
    fn select(&mut self, id: Id, r: &Rules, lib: &Library) {
        self.id = id;
        self.slot = None;
        self.link = match self.tab {
            Tab::Actors => r.actors[&id].inventory.keys().next(),
            Tab::Spells => r.spells[&id].reagents.keys().next(),
            Tab::Items => None,
        }
        .or_else(|| r.items.keys().next())
        .copied()
        .unwrap_or(0);
        self.art = self
            .tab
            .art(lib)
            .iter()
            .position(|a| *a == self.tab.entry(r, id).1)
            .unwrap_or(0)
            / ART;
        self.spells = 0;
    }
    pub fn sync(&mut self, r: &Rules) {
        let ids = self.tab.ids(r);
        if !ids.contains(&self.id) {
            self.id = ids.first().copied().unwrap_or(0)
        }
        self.spells = page(self.spells, 0, r.spells.len(), SPELLS);
        if !r.items.contains_key(&self.link) {
            self.link = r.items.keys().next().copied().unwrap_or(0)
        }
    }
    fn change(&self, r: &mut Rules, prop: Prop, d: i32) {
        use Prop::*;
        let adjust = |v: u32, min, max| v.saturating_add_signed(d).clamp(min, max);
        match self.tab {
            Tab::Actors => {
                let a = r.actors.get_mut(&self.id).unwrap();
                match prop {
                    Stat(i) => a.attributes[i] = adjust(a.attributes[i].into(), 0, 99) as u8,
                    Reaction => {
                        a.reaction = next(crate::rpg_rules::encounter::Reaction::ALL, a.reaction, d)
                    }
                    Routine => {
                        a.routine = next(crate::rpg_rules::encounter::Routine::ALL, a.routine, d)
                    }
                    Gold => a.gold = adjust(a.gold, 0, 99999),
                    Reward => a.reward = adjust(a.reward, 0, 99999),
                    Count => {
                        let n = adjust(
                            a.inventory.get(&self.link).copied().unwrap_or(0) as u32,
                            0,
                            999,
                        );
                        if n == 0 {
                            a.inventory.remove(&self.link);
                            if let Some(kit) = &mut a.profile.loadout {
                                kit.clear(self.link);
                            }
                        } else {
                            a.inventory.insert(self.link, n as usize);
                        }
                    }
                    _ => (),
                }
            }
            Tab::Items => {
                let i = r.items.get_mut(&self.id).unwrap();
                match prop {
                    Kind | Model => {
                        let old = i.gear().map(|g| g.slot());
                        if prop == Kind {
                            i.kind = next(ItemKind::ALL, i.kind, d);
                            i.goods.gear = None;
                        } else if let Some(g) = i.gear() {
                            i.goods.gear = Some(next(i.kind.models(), g, d));
                        }
                        if old != i.gear().map(|g| g.slot()) {
                            for a in r.actors.values_mut() {
                                if let Some(kit) = &mut a.profile.loadout {
                                    kit.clear(self.id);
                                }
                            }
                        }
                    }
                    Price => i.price = adjust(i.price, 0, 99999),
                    Power => i.power = adjust(i.power, 1, 999),
                    _ => (),
                }
            }
            Tab::Spells => {
                let s = r.spells.get_mut(&self.id).unwrap();
                match prop {
                    Range => s.range = adjust(if s.range == 0 { 2 } else { s.range }, 1, 32),
                    Power => s.power = adjust(s.power, 1, 999),
                    Mana => s.mana = adjust(s.mana, 0, 999),
                    Level => s.level = adjust(s.level, 1, 5),
                    Count => {
                        let n = adjust(s.reagents.get(&self.link).copied().unwrap_or(0), 0, 999);
                        if n == 0 {
                            s.reagents.remove(&self.link);
                        } else {
                            s.reagents.insert(self.link, n);
                        }
                    }
                    _ => (),
                }
            }
        }
    }
}
impl Editor {
    pub(super) fn inspect_tile(&mut self, p: Point) {
        self.select(p);
        let Some(book) = self.book else { return };
        let Some(binding) = self.cells().get(&p).and_then(|c| c.binding) else {
            self.show_tiles();
            return;
        };
        let rules = &self.state.project.rules;
        let event = &rules.behaviors[&binding.behavior];
        let id = match (&event.owner, book.tab) {
            (Some(Owner::Actor(id)), Tab::Actors) | (Some(Owner::Item(id)), Tab::Items) => *id,
            (None, Tab::Actors) if event.speaker.is_some() => event.speaker.unwrap(),
            _ => {
                self.show_tiles();
                return;
            }
        };
        let row = book
            .tab
            .ids(rules)
            .iter()
            .position(|&index| index == id)
            .unwrap();
        let book = self.book.as_mut().unwrap();
        book.select(id, rules, &self.lib);
        book.section = self::Section::Events;
        let top = row as f32 * 54.;
        book.scroll = book.scroll.min(top).max(top + 54. - self.palette.h);
    }

    pub(super) fn show_tiles(&mut self) {
        if let Some(b) = self.book.take() {
            self.library_tabs[b.tab as usize] = Some(b);
            self.tool = Tool::Select;
        }
    }
    pub(super) fn book_cmd(&mut self, cmd: Cmd) {
        use Cmd::*;
        if self.playing.is_some() {
            return;
        }
        if matches!(cmd, Tab(_) | Select(_) | New | Copy | Delete) {
            self.selected = None;
            self.events.layer = events::Layer::Object;
            self.events.reset();
        }
        self.notice = None;
        self.clear_keys();
        if cmd == Close {
            self.show_tiles();
            return;
        }
        if self.draft.is_some() {
            self.message("Apply or cancel the style first");
            return;
        }
        self.close_floors();
        self.map_panel = false;
        if let Tab(tab) = cmd {
            self.show_tiles();
            self.tool = Tool::Select;
            let r = &self.state.project.rules;
            let mut book = self.library_tabs[tab as usize].unwrap_or(Book {
                tab,
                id: 0,
                section: self::Section::Details,
                scroll: 0.,
                art: 0,
                link: 0,
                spells: 0,
                slot: None,
                kit_page: 0,
                direction: 1,
                pose: 0,
                pose_start: 0.,
            });
            let old = book.id;
            book.sync(r);
            if book.id != old && book.id != 0 {
                book.select(book.id, r, &self.lib);
            }
            self.book = Some(book);
            return;
        }
        let Some(mut book) = self.book else { return };
        book.sync(&self.state.project.rules);
        let id = book.id;
        let tab = book.tab;
        let r = &self.state.project.rules;
        let ids = tab.ids(r);
        match cmd {
            Tab(_) | Close => unreachable!(),
            Select(i) => {
                if !ids.contains(&i) {
                    return;
                }
                book.select(i, r, &self.lib);
                if book.section == self::Section::Events {
                    book.section = self::Section::Details;
                }
                self.tool = if tab == self::Tab::Spells {
                    Tool::Select
                } else {
                    Tool::Paint
                };
            }
            Section(section) => {
                book.section = section;
                book.slot = None;
                if section == self::Section::Events {
                    self.events.reset();
                }
            }
            ArtPage(d) => book.art = page(book.art, d, tab.art(&self.lib).len(), ART),
            SlotPicker(slot) => {
                book.slot = slot;
                book.kit_page = 0;
            }
            KitPage(d) => {
                if let Some(slot) = book.slot {
                    book.kit_page =
                        page(book.kit_page, d, compatible_items(r, slot).len(), KIT_PAGE);
                }
            }
            Turn(d) => book.direction = (book.direction as i32 + d).rem_euclid(8) as u8,
            Pose(d) => {
                book.pose = (book.pose as i32 + d).rem_euclid(6) as usize;
                book.pose_start = self.start.elapsed().as_secs_f32();
            }
            SpellPage(d) => book.spells = page(book.spells, d, r.spells.len(), SPELLS),
            Link(d) => {
                let mut entries = r.items.keys().copied().collect::<Vec<_>>();
                if tab == self::Tab::Spells {
                    entries.sort_by_key(|i| !r.items[i].goods.reagent);
                }
                if !entries.is_empty() {
                    book.link = next(&entries, book.link, d)
                }
            }
            _ => {
                self.begin();
                let r = &mut self.state.project.rules;
                use self::Tab::*;
                match cmd {
                    Reorder(d) if tab == Items => {
                        if let Some(i) = ids.iter().position(|v| *v == id) {
                            let j = i.saturating_add_signed(d as isize).min(ids.len() - 1);
                            let group = |id: &Id| {
                                let i = &r.items[id];
                                if i.goods.reagent { None } else { Some(i.kind) }
                            };
                            if group(&ids[i]) == group(&ids[j]) {
                                let mut order = ids.clone();
                                order.swap(i, j);
                                for (n, key) in order.iter().enumerate() {
                                    r.items.get_mut(key).unwrap().goods.order = n as u32 + 1;
                                }
                                book.scroll = (book.scroll + d as f32 * 54.).max(0.);
                            }
                        }
                    }
                    Humanoid(on) if tab == Actors => {
                        let kit = r.actors[&id].loadout(r);
                        let profile = &mut r.actors.get_mut(&id).unwrap().profile;
                        if on {
                            profile.loadout = Some(kit);
                        }
                        profile.humanoid = on;
                        book.slot = None;
                    }
                    Wear(slot, choice) if tab == Actors => {
                        if choice.is_none_or(|k| {
                            r.items
                                .get(&k)
                                .and_then(Item::gear)
                                .is_some_and(|g| g.slot() == slot)
                        }) {
                            let actor = r.actors.get_mut(&id).unwrap();
                            if let Some(kit) = &mut actor.profile.loadout {
                                *kit.slot_mut(slot) = choice;
                                if let Some(i) = choice {
                                    actor.inventory.entry(i).or_insert(1);
                                }
                            }
                        }
                        book.slot = None;
                    }
                    Adjust(prop, d) => {
                        if tab == Items
                            && prop == Prop::Kind
                            && self.state.project.scripts.items.get(&id).is_some_and(|s| {
                                s.actions.values().any(|a| *a == scripts::Action::BuiltIn)
                            })
                            && matches!(
                                next(ItemKind::ALL, r.items[&id].kind, d),
                                ItemKind::Key | ItemKind::Misc
                            )
                        {
                            self.message(
                                "Remove Built-in effect from On Use before changing the item type",
                            );
                        } else {
                            book.change(r, prop, d)
                        }
                    }
                    Toggle(spell) => {
                        let a = r.actors.get_mut(&id).unwrap();
                        if !a.spells.remove(&spell) {
                            a.spells.insert(spell);
                        }
                    }
                    Player => r.player = id,
                    Icon(icon) => {
                        // Explicitly painted alternatives keep their own art.
                        let old = tab.entry(r, id).1;
                        match tab {
                            Actors => r.actors.get_mut(&id).unwrap().icon = icon,
                            Items => r.items.get_mut(&id).unwrap().icon = icon,
                            Spells => {
                                r.catalogs.icons.remove(&id);
                                r.spells.get_mut(&id).unwrap().icon = icon;
                            }
                        }
                        if tab != Spells {
                            for map in &mut self.state.project.maps {
                                for cells in std::iter::once(&mut map.cells)
                                    .chain(map.storeys.values_mut().map(|s| &mut s.cells))
                                {
                                    for cell in cells.values_mut().filter(|c| c.object == Some(old))
                                    {
                                        let Some(b) = cell.binding else { continue };
                                        let e = &r.behaviors[&b.behavior];
                                        let linked = e.owner == book.owner()
                                            || (tab == Actors && e.speaker == Some(id));
                                        if linked {
                                            cell.object = Some(icon);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Delete => {
                        if tab == Items
                            && self.state.project.maps.iter().any(|m| {
                                m.layers().any(|(_, cells)| {
                                    cells
                                        .values()
                                        .any(|c| c.fixture.key == id || c.fixture.seed == id)
                                })
                            })
                        {
                            self.commit();
                            self.message("Used by a fixture");
                            return;
                        }
                        let mut draft = r.clone();
                        if let Some(owner) = book.owner() {
                            draft.behaviors.retain(|&key, e| {
                                e.owner.as_ref() != Some(&owner)
                                    || self.state.project.maps.iter().any(|m| {
                                        m.layers().any(|(_, cells)| {
                                            cells.values().any(|c| {
                                                [c.binding, c.tile, c.ground]
                                                    .into_iter()
                                                    .flatten()
                                                    .any(|b| b.behavior == key)
                                            })
                                        })
                                    })
                            });
                        }
                        match tab {
                            Actors => {
                                draft.actors.remove(&id);
                                draft.catalogs.summon.retain(|_, v| *v != id);
                            }
                            Items => {
                                draft.items.remove(&id);
                            }
                            Spells => {
                                draft.catalogs.summon.remove(&id);
                                draft.catalogs.icons.remove(&id);
                                draft.spells.remove(&id);
                            }
                        }
                        let mut scripts = self.state.project.scripts.clone();
                        if let Some(owner) = scripts::Owner::from_book(book) {
                            scripts.map(owner).remove(&id);
                        }
                        if draft.valid() && scripts.valid(&draft) {
                            self.state.project.scripts = scripts;
                            *r = draft;
                            book.id = 0;
                            book.scroll = 0.;
                            self.tool = Tool::Select;
                        } else {
                            self.message(
                                "In use. Remove its references or choose another player first.",
                            )
                        }
                    }
                    New | Copy => {
                        let Some(new) = ids.iter().max().copied().unwrap_or(0).checked_add(1)
                        else {
                            self.commit();
                            return;
                        };
                        let copy = cmd == Copy;
                        let name = if copy {
                            format!(
                                "{} copy",
                                tab.entry(r, id).0.chars().take(15).collect::<String>()
                            )
                        } else {
                            format!(
                                "New {} {new}",
                                match tab {
                                    Actors => "actor",
                                    Items => "item",
                                    Spells => "spell",
                                }
                            )
                        };
                        match tab {
                            Actors => {
                                let a = if copy {
                                    r.actors[&id].clone()
                                } else {
                                    Actor {
                                        profile: Default::default(),
                                        name: String::new(),
                                        icon: 739,
                                        attributes: [10; 3],
                                        spells: Default::default(),
                                        inventory: Default::default(),
                                        gold: 0,
                                        reward: 10,
                                        reaction: Reaction::Neutral,
                                        routine: Routine::Stationary,
                                    }
                                };
                                r.actors.insert(new, Actor { name, ..a });
                            }
                            Items => {
                                let i = if copy {
                                    r.items[&id].clone()
                                } else {
                                    Item {
                                        goods: Default::default(),
                                        name: String::new(),
                                        icon: 443,
                                        kind: ItemKind::Misc,
                                        price: 1,
                                        power: 1,
                                    }
                                };
                                r.items.insert(new, Item { name, ..i });
                            }
                            Spells => {
                                let s = if copy {
                                    r.spells[&id].clone()
                                } else {
                                    Spell {
                                        range: 0,
                                        radius: 0,
                                        duration: 0,
                                        destination: 0,
                                        name: String::new(),
                                        icon: 778,
                                        effect: Magic::Heal,
                                        level: 1,
                                        mana: 1,
                                        power: 4,
                                        reagents: Default::default(),
                                    }
                                };
                                if copy
                                    && r.catalogs.icons.len() < 512
                                    && let Some(bytes) = r.catalogs.icons.get(&id).cloned()
                                {
                                    r.catalogs.icons.insert(new, bytes);
                                }
                                if copy && let Some(&actor) = r.catalogs.summon.get(&id) {
                                    r.catalogs.summon.insert(new, actor);
                                }
                                r.spells.insert(new, Spell { name, ..s });
                            }
                        }
                        if copy
                            && let Some(owner) = book.owner()
                            && let Some(mut event) = r
                                .behaviors
                                .values()
                                .find(|e| e.owner.as_ref() == Some(&owner))
                                .cloned()
                            && let Some(key) = r
                                .behaviors
                                .keys()
                                .next_back()
                                .and_then(|i| i.checked_add(1))
                        {
                            event.owner = Book { id: new, ..book }.owner();
                            if tab == Actors && event.speaker == Some(id) {
                                event.speaker = Some(new)
                            }
                            if tab == Items {
                                for node in
                                    event.events.values_mut().flat_map(|g| g.nodes.values_mut())
                                {
                                    match node {
                                        Step::GiveItem { item, .. }
                                        | Step::TakeItem { item }
                                        | Step::HasItem { item }
                                            if *item == id =>
                                        {
                                            *item = new
                                        }
                                        Step::Op(op)
                                            if matches!(
                                                op.kind,
                                                Kind::Used | Kind::Shop | Kind::Missing
                                            ) && op.value as Id == id =>
                                        {
                                            op.value = new as i32
                                        }
                                        _ => (),
                                    }
                                }
                            }
                            r.behaviors.insert(key, event);
                        }
                        if let Some(owner) = scripts::Owner::from_book(book) {
                            if copy {
                                self.state.project.scripts.duplicate(owner, new);
                            } else if tab == Spells {
                                self.state
                                    .project
                                    .scripts
                                    .spells
                                    .insert(new, Default::default());
                            }
                        }
                        book.select(new, r, &self.lib);
                        book.ensure_event(r);
                        book.scroll =
                            tab.ids(r).iter().position(|v| *v == new).unwrap_or(0) as f32 * 54.;
                        book.section = self::Section::Details;
                        self.tool = if tab == Spells {
                            Tool::Select
                        } else {
                            Tool::Paint
                        };
                    }
                    _ => unreachable!(),
                }
                self.commit();
            }
        }
        if tab == self::Tab::Spells && matches!(cmd, Icon(_) | Copy | Delete) {
            self.lib.apply(&self.state.project, &mut self.canvas);
        }
        book.sync(&self.state.project.rules);
        self.book = Some(book);
    }
    pub(super) fn place_definition(&mut self, p: Point, mut book: Book) {
        book.sync(&self.state.project.rules);
        if book.id == 0 || book.tab == Tab::Spells {
            self.message("Choose an actor or item to place");
            return;
        }
        if !self.cells().get(&p).is_some_and(|c| {
            c.wall.is_none()
                && c.gate.is_none()
                && c.object.is_none()
                && c.wing.is_none()
                && !c.facade.entrance.frame()
        }) {
            self.message("Choose an empty floor tile");
            return;
        }
        let project = &self.state.project;
        let icon = book.tab.entry(&project.rules, book.id).1;
        let placement = project.next_placement;
        let Some(next) = placement.checked_add(1) else {
            return;
        };
        self.begin();
        let Some(behavior) = book.ensure_event(&mut self.state.project.rules) else {
            self.commit();
            return;
        };
        self.state.project.next_placement = next;
        let c = self.cells_mut().get_mut(&p).unwrap();
        c.object = Some(icon);
        c.binding = Some(Binding {
            placement,
            behavior,
        });
        self.commit();
        self.selected = None;
    }
}

impl Book {
    pub(super) fn owner(self) -> Option<Owner> {
        match self.tab {
            Tab::Actors => Some(Owner::Actor(self.id)),
            Tab::Items => Some(Owner::Item(self.id)),
            Tab::Spells => None,
        }
    }
    pub(super) fn ensure_event(self, r: &mut Rules) -> Option<Id> {
        let book = self;
        let owner = self.owner()?;
        if let Some((&id, _)) = r
            .behaviors
            .iter()
            .find(|(_, e)| e.owner.as_ref() == Some(&owner))
        {
            return Some(id);
        }
        let key = r
            .behaviors
            .keys()
            .next_back()
            .copied()
            .unwrap_or(0)
            .checked_add(1)?;
        let (name, _) = book.tab.entry(r, book.id);
        let actor = book.tab == Tab::Actors;
        let step = if actor {
            Step::Say("Greetings.".into())
        } else {
            Step::GiveItem {
                item: book.id,
                count: 1,
            }
        };
        let mut graph = EventGraph {
            nodes: BTreeMap::from([(1, step)]),
            wires: vec![Wire {
                from: OutputPort {
                    node: 0,
                    output: Output::Next,
                },
                to: 1,
            }],
            settings: Default::default(),
            positions: Default::default(),
        };
        if !actor {
            graph.nodes.insert(
                2,
                Step::Op(Operation {
                    kind: Kind::Hide,
                    key: String::new(),
                    value: 0,
                    extra: 0,
                }),
            );
            graph.wires.push(Wire {
                from: OutputPort {
                    node: 1,
                    output: Output::Next,
                },
                to: 2,
            });
        }

        r.behaviors.insert(
            key,
            Behavior {
                owner: Some(owner),
                prompt: format!("{} {name}", if actor { "Talk to" } else { "Take" }),
                speaker: actor.then_some(book.id),
                events: BTreeMap::from([(Trigger::Interact, graph)]),
            },
        );
        Some(key)
    }
}

impl Editor {
    // Fork the definition and its scripts together, retaining the placement identity.
    pub(super) fn placement_variant(&mut self) {
        let Some(p) = self.selected else { return };
        let Some(b) = self.cells().get(&p).and_then(|c| c.binding) else {
            return;
        };
        let r = &self.state.project.rules;
        let mut behavior = r.behaviors[&b.behavior].clone();
        let Some(key) = r.behaviors.keys().next_back().unwrap().checked_add(1) else {
            return;
        };
        let (tab, source) = if let Some(actor) = behavior.speaker {
            (Tab::Actors, actor)
        } else if let Some(Owner::Item(id)) = behavior.owner {
            (Tab::Items, id)
        } else {
            return;
        };
        let Some(id) = tab
            .ids(r)
            .into_iter()
            .max()
            .unwrap_or_default()
            .checked_add(1)
        else {
            return;
        };
        self.begin();
        let r = &mut self.state.project.rules;
        if tab == Tab::Actors {
            let mut a = r.actors[&source].clone();
            a.name = format!("{} variant", a.name);
            r.actors.insert(id, a);
            behavior.speaker = Some(id);
            behavior.owner = Some(Owner::Actor(id));
        } else {
            let mut a = r.items[&source].clone();
            a.name = format!("{} variant", a.name);
            r.items.insert(id, a);
            behavior.owner = Some(Owner::Item(id));
            self.state
                .project
                .scripts
                .duplicate(scripts::Owner::Use(source), id);
            for step in behavior
                .events
                .values_mut()
                .flat_map(|g| g.nodes.values_mut())
            {
                if let Step::GiveItem { item, .. } = step
                    && *item == source
                {
                    *item = id
                }
            }
        }
        r.behaviors.insert(key, behavior);
        self.cells_mut().get_mut(&p).unwrap().binding = Some(Binding { behavior: key, ..b });
        self.commit();
        self.setup.open = false;
        self.book_cmd(Cmd::Tab(tab));
        self.book_cmd(Cmd::Select(id));
        let index = tab
            .ids(&self.state.project.rules)
            .iter()
            .position(|&v| v == id)
            .unwrap_or_default();
        if let Some(book) = &mut self.book {
            book.scroll = index as f32 * 54.;
        }
        self.tool = Tool::Select;
    }
}

pub const KIT_PAGE: usize = 6;
pub fn compatible_items(r: &Rules, slot: Slot) -> Vec<Id> {
    r.items
        .iter()
        .filter(|(_, i)| i.gear().is_some_and(|g| g.slot() == slot))
        .map(|(&id, _)| id)
        .collect()
}
