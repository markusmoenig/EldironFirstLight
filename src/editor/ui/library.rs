use super::super::{
    encounter::Field,
    library::{ART, Book, Cmd as B, Prop, SPELLS, Section as S, Tab},
};
use super::*;
use crate::rpg_rules::encounter::{ItemKind, Magic, Rules};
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
            ui.spell_glyph(
                &self.lib,
                if tab == Tab::Spells { i } else { 0 },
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
        ui.spell_glyph(
            lib,
            if tab == Tab::Spells { id } else { 0 },
            icon,
            picture.inset(3.),
        );
        ui.hit(picture, Action::Book(B::Section(S::Art)), "Choose artwork");
        ui.graph_field(
            rect(x + 63., p.y + 21., w - 63., 40.),
            field,
            name,
            &self.rule_text,
        );
        let sections: &[(S, &str)] = match tab {
            Tab::Actors => &[(S::Details, "Stats"), (S::Gear, "Gear"), (S::Art, "Art")],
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
        if book.section == S::Art {
            let icons = tab.art(lib);
            if tab == Tab::Spells && lib.spell_icons.contains_key(&id) {
                ui.bc(row(0.), B::Icon(icon), "Restore tile icon", false);
            } else {
                ui.title(row(0.), &lib.brush(icon).name);
            }
            let size = (w / 4.).min((p.h - 300.) / 5.);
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
                ui.title(row(171.), "Used by");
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
                for (i, name) in uses.take(((p.h - 413.) / 30.) as usize).enumerate() {
                    ui.c.text(
                        name,
                        row(207. + i as f32 * 30.),
                        16.,
                        Face::Body,
                        TEXT,
                        false,
                    );
                    count += 1;
                }
                if count == 0 {
                    ui.c.label("No references yet", row(214.), 16., MUTED)
                }
            }
            Tab::Spells => {
                let s = &rules.spells[&id];
                ui.prop(edit, row(0.), Effect, "Effect", s.effect.label());
                ui.prop(edit, row(74.), Mana, "Mana cost", s.mana);
                ui.prop(edit, row(116.), Level, "Min. level", s.level);
                if !matches!(s.effect, Magic::Unlock | Magic::Recall) {
                    ui.prop(
                        edit,
                        row(158.),
                        Power,
                        if s.effect == Magic::Light {
                            "Steps of light"
                        } else {
                            "Power"
                        },
                        s.power,
                    );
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
