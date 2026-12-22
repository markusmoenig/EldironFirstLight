use super::super::{
    encounter::Field,
    library::{ART, Book, Cmd as B, Prop, SPELLS, Section as S, Tab},
};
use super::*;
use crate::rpg_rules::encounter::{ItemKind, Rules, Slot};
impl Panel<'_> {
    pub(super) fn glyph(&mut self, lib: &Library, id: BrushId, r: Rect) {
        let uv = lib.symbol(id, lib.uv(id, 0));
        self.c.sprite(r.fit(uv.w, uv.h), uv, WHITE);
    }
    pub(super) fn spell_glyph(&mut self, lib: &Library, id: u32, brush: u32, r: Rect) {
        if let Some(&uv) = lib.spell_icons.get(&id) {
            self.c.sprite(r.fit(uv.w, uv.h), uv, WHITE);
        } else {
            self.glyph(lib, brush, r)
        }
    }
    fn library_glyph(
        &mut self,
        lib: &Library,
        r: &Rules,
        tab: Tab,
        id: u32,
        icon: u32,
        area: Rect,
    ) {
        if tab == Tab::Actors
            && let Some(kit) = lib.costume(r, id, None)
        {
            self.bust(lib, kit, area);
        } else {
            self.spell_glyph(lib, if tab == Tab::Spells { id } else { 0 }, icon, area);
        }
    }
    fn bc(&mut self, r: Rect, cmd: B, text: &str, on: bool) {
        self.button(r, Action::Book(cmd), text, on)
    }
    pub(super) fn library_tabs(&mut self, lib: &Library, active: Option<Tab>, panel: Rect) {
        let width = (panel.w - 25.) / 4.;
        for (i, (tab, label, icon)) in [
            (None, "Tiles", WALL),
            (Some(Tab::Actors), "Actors", 739),
            (Some(Tab::Items), "Items", art::ITEMS + 33),
            (Some(Tab::Spells), "Spells", art::SPELLS + 6),
        ]
        .into_iter()
        .enumerate()
        {
            let b = rect(
                panel.x + 8. + i as f32 * (width + 3.),
                panel.y + 9.,
                width,
                59.,
            );
            let on = tab == active;
            self.c.button(b, on, b.has(self.mouse));
            self.glyph(lib, icon, rect(b.cx() - 14., b.y + 5., 28., 28.));
            self.c.label(
                label,
                rect(b.x, b.y + 32., width, 24.),
                15.,
                if on { INK } else { TEXT },
            );
            self.hit(b, Action::Book(tab.map_or(B::Close, B::Tab)), label);
        }
    }
    fn pager(&mut self, r: Rect, num: usize, pages: usize, cmd: fn(i32) -> B) {
        if pages < 2 {
            return;
        }
        self.bc(rect(r.x, r.y, r.h, r.h), cmd(-1), "‹", false);
        self.bc(rect(r.right() - r.h, r.y, r.h, r.h), cmd(1), "›", false);
        self.c
            .label(&format!("{} / {pages}", num + 1), r, 16., MUTED);
    }
    fn prop(
        &mut self,
        editing: &Option<(Field, String)>,
        r: Rect,
        prop: Prop,
        title: &str,
        value: impl ToString,
    ) {
        let text = value.to_string();
        let numeric = text.parse::<i32>().ok();
        let width = if numeric.is_some() { r.w * 0.46 } else { r.w };
        let y = if numeric.is_some() { r.y } else { r.y + 24. };
        self.c.text(
            title,
            rect(
                r.x,
                r.y,
                if numeric.is_some() {
                    r.w - width - 5.
                } else {
                    r.w
                },
                if numeric.is_some() { r.h } else { 24. },
            ),
            16.,
            Face::Body,
            MUTED,
            false,
        );
        let x = r.right() - width;
        let step = if numeric.is_some() { 31. } else { 36. };
        self.bc(
            rect(x, y, step, r.h),
            B::Adjust(prop, -1),
            if numeric.is_some() { "−" } else { "‹" },
            false,
        );
        self.bc(
            rect(r.right() - step, y, step, r.h),
            B::Adjust(prop, 1),
            if numeric.is_some() { "+" } else { "›" },
            false,
        );
        let target = rect(x + step, y, width - 2. * step, r.h);
        if let Some(n) = numeric {
            self.graph_field(target, Field::Amount(prop, n), &text, editing)
        } else {
            self.c.fill(target, INK);
            self.c.label(&text, target, 16., TEXT)
        }
    }
    fn linked(
        &mut self,
        editing: &Option<(Field, String)>,
        r: Rect,
        book: Book,
        rules: &Rules,
        lib: &Library,
        n: usize,
    ) {
        let Some(item) = rules.items.get(&book.link) else {
            self.c.label("Create an item first", r, 16., MUTED);
            return;
        };
        self.glyph(lib, item.icon, rect(r.x, r.y, 36., 36.));
        self.bc(
            rect(r.x + 42., r.y, r.w - 42., 36.),
            B::Link(1),
            &item.name,
            false,
        );
        self.prop(
            editing,
            rect(r.x, r.y + 41., r.w, 35.),
            Prop::Count,
            "Quantity",
            n,
        );
    }
    fn title(&mut self, r: Rect, text: &str) {
        self.c.text(text, r, 18., Face::Title, GOLD, false);
    }
}
impl Editor {
    pub(super) fn definition_list(&mut self, p: Rect) {
        let rules = &self.state.project.rules;
        let book = self.book.as_mut().unwrap();
        let tab = book.tab;
        let mut ids = tab.ids(rules);
        if tab == Tab::Actors && self.setup.local {
            let local: BTreeSet<_> = self.state.project.maps[self.state.map]
                .layers()
                .flat_map(|(_, cells)| cells.values())
                .filter_map(|c| rules.behaviors.get(&c.binding?.behavior)?.speaker)
                .collect();
            ids.retain(|id| local.contains(id));
        }
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        let title = match tab {
            Tab::Actors => "Actors",
            Tab::Items => "Items",
            Tab::Spells => "Spells",
        };
        ui.c.text(
            title,
            rect(15., p.y, p.w - 125., 45.),
            21.,
            Face::Title,
            TEXT,
            false,
        );
        ui.bc(
            rect(p.right() - 104., p.y + 3., 92., 38.),
            B::New,
            "+ New",
            false,
        );
        let extra = if tab == Tab::Actors {
            ui.button(
                rect(9., p.y + 50., p.w - 18., 32.),
                Action::Setup(setup::Edit::Filter, 0),
                if self.setup.local {
                    "This map"
                } else {
                    "All maps"
                },
                self.setup.local,
            );
            36.
        } else if tab == Tab::Items && !ids.is_empty() {
            for (i, d, title) in [(0, -1, "Move up"), (1, 1, "Move down")] {
                let w = (p.w - 22.) * 0.5;
                ui.bc(
                    rect(9. + i as f32 * (w + 4.), p.y + 50., w, 32.),
                    B::Reorder(d),
                    title,
                    false,
                );
            }
            36.
        } else {
            0.
        };
        let area = rect(9., p.y + 53. + extra, p.w - 18., p.h - 118. - extra);
        self.palette = area;
        self.limit = (ids.len() as f32 * 54. - area.h).max(0.);
        book.scroll = book.scroll.clamp(0., self.limit);
        ui.c.clip = area;
        let width = area.w - if self.limit > 0. { 7. } else { 0. };
        for (j, &i) in ids.iter().enumerate() {
            let b = rect(area.x, area.y + j as f32 * 54. - book.scroll, width, 50.);
            if b.bottom() < area.y {
                continue;
            }
            if b.y > area.bottom() {
                break;
            }
            let (name, icon) = tab.entry(rules, i);
            let detail = match tab {
                Tab::Actors if i == rules.player => "Player character".to_owned(),
                Tab::Actors => {
                    let a = &rules.actors[&i];
                    format!("{}  ·  {}", a.reaction.label(), a.routine.label())
                }
                Tab::Items => if rules.items[&i].goods.reagent {
                    "Spell ingredient"
                } else {
                    rules.items[&i].kind.label()
                }
                .to_owned(),
                Tab::Spells => {
                    let s = &rules.spells[&i];
                    format!("Level {}  ·  {} MP", s.level, s.mana)
                }
            };
            let on = book.id == i;
            ui.c.fill(b, if on { rgb(0x443426) } else { INK });
            ui.c.edge(b, 1., if on || b.has(self.mouse) { GOLD } else { EDGE });
            ui.library_glyph(
                &self.lib,
                rules,
                tab,
                i,
                icon,
                rect(b.x + 5., b.y + 4., 42., 42.),
            );
            ui.c.text(
                name,
                rect(b.x + 55., b.y + 2., b.w - 61., 25.),
                17.,
                Face::Body,
                if on { GOLD } else { TEXT },
                false,
            );
            ui.c.text(
                &detail,
                rect(b.x + 55., b.y + 25., b.w - 61., 21.),
                14.,
                Face::Body,
                MUTED,
                false,
            );
            ui.hit(
                b,
                Action::Book(B::Select(i)),
                if tab == Tab::Spells {
                    name
                } else {
                    "Place on an empty floor. Select it on the map for local events."
                },
            );
        }
        if self.limit > 0. {
            let h = (area.h * area.h / (self.limit + area.h)).max(24.);
            ui.c.fill(
                rect(
                    area.right() - 3.,
                    area.y + book.scroll / self.limit * (area.h - h),
                    3.,
                    h,
                ),
                EDGE,
            );
        }
        ui.c.clip = ui.c.screen;
        if !ids.is_empty() {
            let w = (area.w - 7.) * 0.5;
            ui.bc(
                rect(area.x, p.bottom() - 52., w, 38.),
                B::Copy,
                "Duplicate",
                false,
            );
            ui.bc(
                rect(area.x + w + 7., p.bottom() - 52., w, 38.),
                B::Delete,
                "Delete",
                false,
            );
        }
    }
    pub(super) fn definition_inspector(&mut self, p: Rect) {
        let target = self.event_target();
        let rules = &self.state.project.rules;
        let book = self.book.unwrap();
        let (id, tab) = (book.id, book.tab);
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(p);
        if id == 0 {
            ui.c.label("Choose New to get started", p, 17., MUTED);
            return;
        }
        let lib = &self.lib;
        let (name, icon) = tab.entry(rules, id);
        let field = match tab {
            Tab::Actors => Field::Actor(id),
            Tab::Items => Field::Item(id),
            Tab::Spells => Field::Spell(id),
        };
        let x = p.x + 12.;
        let w = p.w - 24.;
        let picture = rect(x, p.y + 14., 54., 54.);
        ui.c.fill(picture, INK);
        ui.c.frame(picture);
        ui.library_glyph(lib, rules, tab, id, icon, picture.inset(3.));
        ui.hit(picture, Action::Book(B::Section(S::Art)), "Choose artwork");
        ui.graph_field(
            rect(x + 63., p.y + 21., w - 63., 40.),
            field,
            name,
            &self.rule_text,
        );
        let sections: &[(S, &str)] = match tab {
            Tab::Actors => &[
                (S::Details, "Stats"),
                (S::Gear, "Gear"),
                (S::Rig, "Rig"),
                (S::Art, "Art"),
            ],
            _ => &[(S::Details, "Details"), (S::Art, "Artwork")],
        };
        let width = (w + 4.) / sections.len() as f32;
        for (j, &(s, text)) in sections.iter().enumerate() {
            ui.bc(
                rect(x + j as f32 * width, p.y + 82., width - 4., 36.),
                B::Section(s),
                text,
                book.section == s,
            );
        }
        let y = p.y + 134.;
        let row = |dy| rect(x, y + dy, w, 35.);
        let edit = &self.rule_text;
        if tab != Tab::Spells {
            if book.section == S::Events {
                ui.events(
                    rect(x, y, w, p.bottom() - y - 12.),
                    &mut self.events,
                    &self.state.project,
                    target,
                    edit,
                );
                return;
            }
            ui.bc(
                rect(x, p.bottom() - 56., w, 41.),
                B::Section(S::Events),
                "Shared events",
                false,
            );
        }
        if book.section == S::Rig && tab == Tab::Actors {
            ui.rig_panel(
                rect(x, y, w, p.bottom() - y - 64.),
                book,
                rules,
                lib,
                self.start.elapsed().as_secs_f32(),
            );
            return;
        }
        if book.section == S::Art {
            let icons = tab.art(lib);
            if tab == Tab::Spells && lib.spell_icons.contains_key(&id) {
                ui.bc(row(0.), B::Icon(icon), "Restore tile icon", false);
            } else {
                ui.title(row(0.), &lib.brush(icon).name);
            }
            let turns = tab == Tab::Actors && direction::actor(lib.brush(icon));
            let size = (w / 4.).min((p.h - if turns { 338. } else { 300. }) / 5.);
            if turns {
                ui.button(
                    row(86. + size * 5.),
                    Action::Direction(direction::Edit::Open(icon)),
                    "Directions & frames",
                    false,
                );
            }
            let left = p.cx() - size * 2.;
            for (j, &a) in icons.iter().skip(book.art * ART).take(ART).enumerate() {
                let b = rect(
                    left + (j % 4) as f32 * size,
                    y + 40. + (j / 4) as f32 * size,
                    size,
                    size,
                );
                ui.artwork(
                    b.inset(2.),
                    lib.symbol(a, lib.uv(a, 0)),
                    icon == a,
                    Action::Book(B::Icon(a)),
                    &lib.brush(a).name,
                );
            }
            ui.pager(
                row(46. + size * 5.),
                book.art,
                icons.len().div_ceil(ART),
                B::ArtPage,
            );
            return;
        }
        use Prop::*;
        match tab {
            Tab::Actors if book.section == S::Gear => {
                let a = &rules.actors[&id];
                ui.title(row(0.), "Starting inventory");
                ui.linked(
                    edit,
                    row(42.),
                    book,
                    rules,
                    lib,
                    a.inventory.get(&book.link).copied().unwrap_or(0),
                );
                ui.title(row(137.), "Known spells");
                for (j, (&i, s)) in rules
                    .spells
                    .iter()
                    .skip(book.spells * SPELLS)
                    .take(SPELLS)
                    .enumerate()
                {
                    let b = row(177. + j as f32 * 43.);
                    let on = a.spells.contains(&i);
                    ui.c.button(b, on, b.has(ui.mouse));
                    ui.spell_glyph(lib, i, s.icon, rect(x + 6., b.y + 3., 29., 29.));
                    ui.c.text(
                        &s.name,
                        rect(x + 43., b.y, b.w - 48., b.h),
                        16.,
                        Face::Body,
                        if on { INK } else { TEXT },
                        false,
                    );
                    ui.hit(b, Action::Book(B::Toggle(i)), &s.name);
                }
                ui.pager(
                    row(352.),
                    book.spells,
                    rules.spells.len().div_ceil(SPELLS),
                    B::SpellPage,
                );
            }
            Tab::Actors => {
                let a = &rules.actors[&id];
                ui.bc(
                    row(0.),
                    B::Player,
                    if id == rules.player {
                        "Player character"
                    } else {
                        "Make player"
                    },
                    id == rules.player,
                );
                for (j, label) in ["Strength", "Dexterity", "Intelligence"]
                    .into_iter()
                    .enumerate()
                {
                    ui.prop(
                        edit,
                        row(49. + j as f32 * 41.),
                        Stat(j),
                        label,
                        a.attributes[j],
                    );
                }
                ui.prop(edit, row(172.), Gold, "Starting gold", a.gold);
                ui.prop(edit, row(213.), Reward, "XP on defeat", a.reward);
                ui.prop(edit, row(259.), Reaction, "Reaction", a.reaction.label());
                ui.prop(edit, row(327.), Routine, "Movement", a.routine.label());
            }
            Tab::Items => {
                let item = &rules.items[&id];
                ui.prop(edit, row(0.), Kind, "Type", item.kind.label());
                ui.prop(edit, row(74.), Price, "Price in gold", item.price);
                let label = match item.kind {
                    ItemKind::Weapon | ItemKind::Ranged => "Base damage",
                    ItemKind::Armor => "Protection",
                    ItemKind::Food | ItemKind::Potion => "Restore HP",
                    ItemKind::Torch => "Steps of light",
                    ItemKind::Mana => "Restore MP",
                    _ => "",
                };
                if !label.is_empty() {
                    ui.prop(edit, row(116.), Power, label, item.power);
                }
                let offset = if let Some(model) = item.gear() {
                    ui.prop(edit, row(163.), Model, model.slot().label(), model.label());
                    68.
                } else {
                    0.
                };
                ui.button(
                    row(171. + offset),
                    Action::Graph(super::super::graph::Command::Activation),
                    "On Use   ·   Graph",
                    true,
                );
                let offset = offset + 49.;
                ui.title(row(171. + offset), "Used by");
                let uses = rules
                    .actors
                    .values()
                    .filter(|a| a.inventory.contains_key(&id))
                    .map(|a| a.name.as_str())
                    .chain(
                        rules
                            .spells
                            .values()
                            .filter(|s| s.reagents.contains_key(&id))
                            .map(|s| s.name.as_str()),
                    )
                    .chain(
                        rules
                            .behaviors
                            .values()
                            .filter(|e| e.steps().any(|s| s.item_id() == Some(id)))
                            .map(|e| e.prompt.as_str()),
                    );
                let mut count = 0;
                for (i, name) in uses
                    .take(((p.h - 413. - offset) / 30.) as usize)
                    .enumerate()
                {
                    ui.c.text(
                        name,
                        row(207. + offset + i as f32 * 30.),
                        16.,
                        Face::Body,
                        TEXT,
                        false,
                    );
                    count += 1;
                }
                if count == 0 {
                    ui.c.label("No references yet", row(214. + offset), 16., MUTED)
                }
            }
            Tab::Spells => {
                let s = &rules.spells[&id];
                ui.button(
                    row(0.),
                    Action::Graph(super::super::graph::Command::Activation),
                    "On Cast   ·   Graph",
                    true,
                );
                ui.c.label(
                    &format!("Target  ·  {}", self.state.project.aim(id).label()),
                    row(36.),
                    15.,
                    MUTED,
                );
                ui.prop(edit, row(74.), Mana, "Mana cost", s.mana);
                ui.prop(edit, row(116.), Level, "Min. level", s.level);
                let project = &self.state.project;
                if project.aimed(id) {
                    ui.prop(
                        edit,
                        row(158.),
                        Range,
                        "Range",
                        if s.range == 0 { 2 } else { s.range },
                    );
                } else {
                    let script = project.script(scripts::Owner::Cast(id));
                    if let Some(a) = script.actions.values().next() {
                        ui.c.label(
                            &format!("{}  {}", a.label(), a.summary()),
                            row(158.),
                            15.,
                            TEXT,
                        );
                    }
                }
                ui.title(row(215.), "Reagents");
                ui.linked(
                    edit,
                    row(255.),
                    book,
                    rules,
                    lib,
                    s.reagents.get(&book.link).copied().unwrap_or(0) as usize,
                );
                for (j, (i, n)) in s
                    .reagents
                    .iter()
                    .take(((p.h - 490.) / 31.) as usize)
                    .enumerate()
                {
                    ui.c.text(
                        &format!("{}  × {n}", rules.items[i]),
                        row(340. + j as f32 * 31.),
                        16.,
                        Face::Body,
                        TEXT,
                        false,
                    )
                }
            }
        }
    }
}

impl Panel<'_> {
    fn rig_panel(&mut self, p: Rect, b: Book, rules: &Rules, lib: &Library, time: f32) {
        use super::super::library::{KIT_PAGE, compatible_items};
        let a = &rules.actors[&b.id];
        let w = (p.w - 5.) / 2.;
        let active = a.profile.humanoid;
        for (j, label) in ["Sprite", "Humanoid"].iter().enumerate() {
            self.bc(
                rect(p.x + j as f32 * (w + 5.), p.y, w, 34.),
                B::Humanoid(j == 1),
                label,
                active == (j == 1),
            );
        }
        let Some(kit) = lib.costume(rules, b.id, None) else {
            let image = rect(p.x, p.y + 48., p.w, (p.h - 145.).min(210.));
            self.c.fill(image, INK);
            let uv = lib.uv(a.icon, 0);
            self.c.sprite(image.inset(6.).fit(uv.w, uv.h), uv, WHITE);
            for (j, line) in (if active {
                [
                    "Classic uses the sprite.",
                    "Switch to First Light",
                    "in Style → Artwork.",
                ]
            } else {
                [
                    "Uses the Art sprite.",
                    "Choose Humanoid to",
                    "show equipped items.",
                ]
            })
            .iter()
            .enumerate()
            {
                self.c.label(
                    line,
                    rect(p.x, image.bottom() + 8. + j as f32 * 23., p.w, 23.),
                    15.,
                    TEXT,
                );
            }
            return;
        };
        let equipment = a.profile.loadout.unwrap();
        if let Some(slot) = b.slot {
            let list = compatible_items(rules, slot);
            let pages = list.len().div_ceil(KIT_PAGE);
            let page = b.kit_page.min(pages.saturating_sub(1));
            self.title(rect(p.x, p.y + 40., p.w - 86., 32.), slot.label());
            self.bc(
                rect(p.right() - 74., p.y + 40., 74., 32.),
                B::SlotPicker(None),
                "Back",
                false,
            );
            let step = ((p.h - 118.) / (KIT_PAGE + 1) as f32).min(45.);
            self.bc(
                rect(p.x, p.y + 78., p.w, step - 3.),
                B::Wear(slot, None),
                "Empty",
                equipment.get(slot).is_none(),
            );
            for (i, &id) in list.iter().skip(page * KIT_PAGE).take(KIT_PAGE).enumerate() {
                let item = &rules.items[&id];
                let row = rect(p.x, p.y + 78. + step * (i + 1) as f32, p.w, step - 3.);
                let on = equipment.get(slot) == Some(id);
                self.c.button(row, on, row.has(self.mouse));
                self.glyph(
                    lib,
                    item.icon,
                    rect(row.x + 4., row.y + 2., row.h - 4., row.h - 4.),
                );
                self.c.text(
                    &item.name,
                    rect(row.x + row.h + 5., row.y, row.w - row.h - 10., row.h),
                    16.,
                    Face::Body,
                    if on { INK } else { TEXT },
                    false,
                );
                self.hit(
                    row,
                    Action::Book(B::Wear(slot, Some(id))),
                    if a.inventory.contains_key(&id) {
                        "Equip from inventory"
                    } else {
                        "Add to starting inventory and equip"
                    },
                );
            }
            if list.is_empty() {
                self.c.label(
                    "Create an item first",
                    rect(p.x, p.y + 130., p.w, 32.),
                    16.,
                    MUTED,
                )
            }
            self.pager(
                rect(p.x, p.bottom() - 34., p.w, 32.),
                page,
                pages,
                B::KitPage,
            );
            return;
        }
        let clip = lib.clips(direction::HUMAN)[b.pose];
        let f = clip.at(time - b.pose_start);
        let uv = self.c.poses.actor_uv(
            lib,
            self.c.mapping.as_ref(),
            a.icon,
            f,
            b.direction,
            Some(kit),
        );
        let h = (p.h - 290.).clamp(54., 242.);
        let stage = rect(p.x, p.y + 41., p.w, h);
        self.c.fill(stage, INK);
        self.c.edge(stage, 1., EDGE);
        self.c.sprite(stage.inset(5.).fit(32., 64.), uv, WHITE);
        for (i, cmd) in [B::Turn(-1), B::Turn(1)].into_iter().enumerate() {
            self.bc(
                rect(
                    if i == 0 { p.x + 6. } else { p.right() - 39. },
                    stage.cy() - 17.,
                    33.,
                    34.,
                ),
                cmd,
                if i == 0 { "‹" } else { "›" },
                false,
            );
        }
        if h >= 110. {
            let grip = rect(stage.x + 5., stage.bottom() - 33., 59., 28.);
            self.button(
                grip,
                Action::Direction(direction::Edit::FitHands),
                "Grips",
                false,
            );
        }
        self.button(
            rect(p.x, stage.bottom() + 4., p.w, 35.),
            Action::Create(creator::Edit::Open),
            "Character Creator",
            true,
        );
        let track = rect(p.x, stage.bottom() + 43., p.w, 31.);
        self.bc(rect(track.x, track.y, 32., 31.), B::Pose(-1), "‹", false);
        self.bc(
            rect(track.right() - 32., track.y, 32., 31.),
            B::Pose(1),
            "›",
            false,
        );
        let name = format!("{} · {}", clip.name, direction::ROWS[b.direction as usize]);
        let mid = rect(track.x + 33., track.y, p.w - 66., 31.);
        self.c.label(&name, mid, 14., TEXT);
        self.hit(mid, Action::Book(B::Pose(0)), "Restart animation");
        let step = ((p.bottom() - track.bottom() - 5.) / 4.).min(45.);
        for (j, &slot) in Slot::ALL.iter().enumerate() {
            let row = rect(p.x, track.bottom() + 5. + j as f32 * step, p.w, step - 4.);
            let item = equipment.get(slot).and_then(|id| rules.items.get(&id));
            self.c.button(row, false, row.has(self.mouse));
            self.c.text(
                slot.label(),
                rect(row.x + 8., row.y, 74., row.h),
                14.,
                Face::Body,
                GOLD,
                false,
            );
            if let Some(i) = item {
                self.glyph(lib, i.icon, rect(row.x + 80., row.cy() - 13., 26., 26.))
            }
            self.c.text(
                item.map_or("Empty", |i| i.name.as_str()),
                rect(row.x + 110., row.y, row.w - 116., row.h),
                15.,
                Face::Body,
                TEXT,
                false,
            );
            self.hit(
                row,
                Action::Book(B::SlotPicker(Some(slot))),
                "Choose starting equipment",
            );
        }
    }
}
