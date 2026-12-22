use super::super::adventure::{Cmd as A, Dialogue, LINES};
use super::*;
use crate::rpg_rules::encounter::{Binding, ItemKind, Rules, Trigger};
impl Panel<'_> {
    fn actor_portrait(
        &mut self,
        lib: &Library,
        rules: &Rules,
        p: &crate::rpg_rules::encounter::Player,
        id: u32,
        r: Rect,
    ) {
        let live = super::super::adventure::live_gear(p, id);
        if let Some(kit) = lib.costume(rules, id, live) {
            self.bust(lib, kit, r)
        } else {
            self.glyph(lib, rules.actors[&id].icon, r)
        }
    }

    fn portrait_frame(&mut self, s: &Session, rules: &Rules, lib: &Library, id: u32, r: Rect) {
        self.c.fill(r, INK);
        self.c.edge(r, 1., EDGE);
        self.c.edge(r.inset(3.), 1., rgb(0x855e36));
        self.actor_portrait(lib, rules, &s.player, id, r.inset(6.));
    }

    pub(super) fn play_notice(
        &mut self,
        s: &Session,
        rules: &Rules,
        lib: &Library,
        notice: &Dialogue,
    ) {
        let screen = self.c.screen;
        let Some(id) = notice.speaker else {
            let width = (screen.w - 408.).clamp(300., 560.);
            let band = rect(screen.cx() - width * 0.5, 72., width, 36.);
            self.c.fill(band, INK);
            self.c.label(&notice.text, band, 16., TEXT);
            return;
        };
        let lines = dialogue_lines(&notice.text, 46, usize::MAX);
        let band = rect(screen.cx() - 302., 73., 604., 94.);
        self.panel(band);
        self.c.frame(band);
        self.portrait_frame(s, rules, lib, id, rect(band.x + 12., band.y + 9., 76., 76.));
        self.c.text(
            &rules.actors[&id].name,
            rect(band.x + 104., band.y + 8., 480., 30.),
            19.,
            Face::Title,
            GOLD,
            false,
        );
        for (j, text) in lines.iter().enumerate() {
            self.c.text(
                text,
                rect(band.x + 104., band.y + 39. + j as f32 * 22., 480., 23.),
                17.,
                Face::Body,
                TEXT,
                false,
            );
        }
    }

    // A single layout for paged speech, branching choices and single-item
    // offers. Leave the full text width available for unowned world events.
    fn conversation(
        &mut self,
        s: &Session,
        rules: &Rules,
        lib: &Library,
        text: &str,
        question: bool,
    ) {
        let a = &s.adventure;
        let speaker = a.speaker(rules);
        let sale = question && !a.stock.is_empty();
        let lines = if question {
            dialogue_lines(text, if speaker.is_some() { 48 } else { 58 }, usize::MAX)
        } else {
            text.split('\n').map(str::to_owned).collect()
        };
        let screen = self.c.screen;
        let name_h = if speaker.is_some() || sale { 40. } else { 0. };
        let content = (lines.len() as f32 * 26. + name_h).max(if speaker.is_some() {
            140.
        } else if sale {
            110.
        } else {
            72.
        });
        let height = content + 104.;
        let panel = rect(
            screen.cx() - 375.,
            screen.bottom() - height - 28.,
            750.,
            height,
        );
        self.panel(panel);
        self.c.frame(panel);
        let top = panel.y + 20.;
        let mut left = panel.x + 26.;
        if let Some(id) = speaker {
            self.portrait_frame(s, rules, lib, id, rect(left, top, 140., 140.));
            left += 162.;
            self.c.text(
                &rules.actors[&id].name,
                rect(left, top, if sale { 330. } else { 520. }, 32.),
                23.,
                Face::Title,
                GOLD,
                false,
            );
        }
        let right = panel.right() - 26.;
        if sale {
            self.c.label(
                &format!("{} gold", s.player.gold),
                rect(right - 125., top, 125., 32.),
                18.,
                GOLD,
            );
        }
        if name_h > 0. {
            self.c.fill(rect(left, top + 36., right - left, 1.), EDGE);
        }
        if sale && let Some(item) = rules.items.get(&a.stock[0]) {
            self.glyph(
                lib,
                item.icon,
                rect(
                    left,
                    top + name_h + (content - name_h - 60.) * 0.5,
                    60.,
                    60.,
                ),
            );
            left += 74.;
        }
        let y = top + name_h + (content - name_h - lines.len() as f32 * 26.) * 0.5;
        for (i, part) in lines.iter().enumerate() {
            self.c.text(
                part,
                rect(left, y + i as f32 * 26., right - left, 26.),
                20.,
                Face::Body,
                TEXT,
                false,
            );
        }
        let buttons = panel.bottom() - 65.;
        if sale {
            self.button(
                rect(right - 354., buttons, 172., 45.),
                Action::Game(A::Answer(true)),
                "Buy",
                true,
            );
            self.button(
                rect(right - 172., buttons, 172., 45.),
                Action::Game(A::Close),
                "Leave",
                false,
            );
        } else if question {
            let reply = |i: usize, default: &'static str| {
                a.replies
                    .as_ref()
                    .map(|v| v[i].as_str())
                    .filter(|v| !v.is_empty())
                    .unwrap_or(default)
            };
            for (j, (cmd, label)) in [
                (A::Answer(true), reply(0, "Yes")),
                (A::Answer(false), reply(1, "No")),
                (A::Close, "Cancel"),
            ]
            .into_iter()
            .enumerate()
            {
                self.button(
                    rect(
                        (if speaker.is_some() {
                            panel.x + 188.
                        } else {
                            panel.cx() - 268.
                        }) + j as f32 * 182.,
                        buttons,
                        172.,
                        45.,
                    ),
                    Action::Game(cmd),
                    label,
                    j == 0,
                );
            }
        } else {
            self.button(
                rect(right - 172., buttons, 172., 45.),
                Action::Game(A::Continue),
                if a.lines.len() > 1 { "Next" } else { "Done" },
                true,
            );
        }
    }

    fn shop(&mut self, s: &Session, rules: &Rules, lib: &Library) {
        let a = &s.adventure;
        let screen = self.c.screen;
        let pages = a.stock.len().div_ceil(LINES);
        let page = a.page.min(pages - 1);
        let height = 218. + 62. * a.stock.len().min(LINES) as f32;
        let panel = rect(screen.cx() - 359., screen.cy() - height / 2., 718., height);
        self.panel(panel);
        self.c.frame(panel);
        let x = panel.x + 26.;
        let top = panel.y + 19.;
        let mut left = x;
        let mut title = "Shop";
        if let Some(id) = a.speaker(rules) {
            self.portrait_frame(s, rules, lib, id, rect(x, top, 108., 108.));
            left += 128.;
            title = &rules.actors[&id].name;
        }
        self.c.text(
            title,
            rect(left, top + 9., 340., 40.),
            25.,
            Face::Title,
            GOLD,
            false,
        );
        self.c.text(
            "Choose an item",
            rect(left, top + 50., 325., 37.),
            18.,
            Face::Body,
            TEXT,
            false,
        );
        self.c.label(
            &format!("{} gold", s.player.gold),
            rect(panel.right() - 185., top + 15., 160., 38.),
            20.,
            GOLD,
        );
        self.c.fill(rect(x, top + 119., 666., 1.), EDGE);
        for (j, &id) in a.stock.iter().skip(page * LINES).take(LINES).enumerate() {
            let item = &rules.items[&id];
            let b = rect(x, top + 130. + j as f32 * 62., 666., 56.);
            self.c.fill(b, INK);
            self.glyph(lib, item.icon, rect(b.x + 6., b.y + 4., 48., 48.));
            self.c.text(
                &item.name,
                rect(b.x + 72., b.y, 378., 56.),
                19.,
                Face::Body,
                TEXT,
                false,
            );
            self.button(
                rect(b.right() - 194., b.y + 5., 188., 46.),
                Action::Game(A::Buy(id)),
                &format!("Buy · {} gold", item.price),
                false,
            );
        }
        let y = panel.bottom() - 61.;
        self.button(
            rect(panel.cx() - 94., y, 188., 44.),
            Action::Game(A::Close),
            "Leave",
            false,
        );
        if page > 0 {
            self.button(rect(x, y, 80., 44.), Action::Game(A::Page(-1)), "‹", false);
        }
        if page + 1 < pages {
            self.button(
                rect(panel.right() - 106., y, 80., 44.),
                Action::Game(A::Page(1)),
                "›",
                false,
            );
        }
    }

    pub(super) fn play_hud(
        &mut self,
        s: &Session,
        rules: &Rules,
        lib: &Library,
        target: Option<Binding>,
        area: Rect,
    ) {
        let p = &s.player;
        let r = self.c.screen;
        let mut x = 504.;
        for (cmd, icon, label) in [
            (A::Bag, art::ITEMS + 33, "Bag"),
            (A::Spells, art::SPELLS + 6, "Spells"),
            (A::Journal, 686, "Journal"),
        ] {
            let b = rect(x, 16., 119., 42.);
            self.c.button(b, false, b.has(self.mouse));
            self.glyph(lib, icon, rect(x + 8., 21., 32., 32.));
            self.c.label(label, rect(x + 42., 16., 70., 42.), 16., TEXT);
            self.hit(b, Action::Game(cmd), label);
            x += 126.;
        }
        if let Some(b) = target {
            let e = &rules.behaviors[&b.behavior];
            let mut y = area.y.max(6.) + 72.;
            for (t, label) in [
                (Trigger::Attack, "Attack"),
                (Trigger::Talk, "Talk"),
                (Trigger::Look, "Look"),
                (Trigger::Pick, "Pick"),
                (Trigger::Search, "Search"),
            ] {
                if !(e.events.contains_key(&t) || t == Trigger::Attack && e.speaker.is_some()) {
                    continue;
                }
                let cmd = if t == Trigger::Attack {
                    A::Attack
                } else {
                    A::Event(t)
                };
                self.button(
                    rect(area.right() - 146., y, 130., 41.),
                    Action::Game(cmd),
                    label,
                    false,
                );
                y += 48.;
            }
            let pages = e.events.len().div_ceil(5);
            if s.test.mode == PlayMode::Editor && s.test.selected.is_none() {
                y = 131.;
                let page = s.adventure.scripts.min(pages.saturating_sub(1));
                for &t in e.events.keys().skip(page * 5).take(5) {
                    self.button(
                        rect(r.right() - 188., y, 172., 36.),
                        Action::Game(A::Inspect(t)),
                        &match t {
                            Trigger::Watch(n) => format!("Edit On Change {}", n.saturating_add(1)),
                            _ => format!("Edit {}", t.label()),
                        },
                        false,
                    );
                    y += 40.;
                }
                if pages > 1 {
                    if page > 0 {
                        self.button(
                            rect(r.right() - 188., y, 81., 36.),
                            Action::Game(A::ScriptPage(-1)),
                            "Back",
                            false,
                        );
                    }
                    if page + 1 < pages {
                        self.button(
                            rect(r.right() - 100., y, 81., 36.),
                            Action::Game(A::ScriptPage(1)),
                            "More",
                            false,
                        );
                    }
                }
            }
        }
        if let Some((&id, &n)) = p.inventory.first_key_value() {
            let bag = if s.test.mode == PlayMode::Editor {
                rect(16., r.bottom() - 57., 232., 42.)
            } else {
                rect(16., 66., 232., 42.)
            };
            self.c.fill(bag, INK);
            self.glyph(
                lib,
                rules.items[&id].icon,
                rect(bag.x + 5., bag.y + 4., 34., 34.),
            );
            self.c.text(
                &format!("{} × {n}", rules.items[&id]),
                rect(bag.x + 48., bag.y, 178., bag.h),
                16.,
                Face::Body,
                GOLD,
                false,
            );
            self.hit(bag, Action::Game(A::Bag), "Open bag");
        }
    }
    pub(super) fn play_modal(
        &mut self,
        s: &Session,
        rules: &Rules,
        lib: &Library,
        local: u32,
        view: &View,
    ) {
        self.hits.clear();
        let r = self.c.screen;
        self.c.fill(r, [0.01, 0.02, 0.04, 0.55]);
        let x = r.cx() - 359.;
        let y = r.cy() - 330.;
        let a = &s.adventure;
        let p = &s.player;
        if let Some(line) = a.lines.front() {
            return self.conversation(s, rules, lib, &line.text, false);
        }
        if let Some((q, _)) = &a.question {
            if a.stock.len() > 1 {
                return self.shop(s, rules, lib);
            }
            return self.conversation(s, rules, lib, q, true);
        }
        if p.hp == 0 || p.won {
            self.panel(rect(x, r.cy() - 103., 718., 206.));
            self.c.label(
                if p.won {
                    "Adventure complete"
                } else {
                    "You have fallen"
                },
                rect(x, r.cy() - 83., 718., 72.),
                28.,
                GOLD,
            );
            self.button(
                rect(r.cx() + 8., r.cy() + 12., 162., 48.),
                Action::Play,
                "Stop",
                false,
            );
            if !p.won {
                self.button(
                    rect(r.cx() - 170., r.cy() + 12., 162., 48.),
                    Action::Game(A::Revive),
                    "Revive",
                    true,
                );
                if let Some(&id) = p.spells.iter().find(|id| {
                    s.original
                        .script(scripts::Owner::Cast(**id))
                        .actions
                        .values()
                        .any(|a| {
                            matches!(
                                a,
                                scripts::Action::Magic(
                                    crate::rpg_rules::magic::SpellEffect::Member(
                                        crate::rpg_rules::magic::MemberSpell::Revive
                                    )
                                )
                            )
                        })
                }) {
                    self.button(
                        rect(r.cx() - 346., r.cy() + 12., 162., 48.),
                        Action::Game(A::Spell(id)),
                        "Cast revival",
                        false,
                    );
                }
            }
            return;
        }
        if s.asleep() {
            self.panel(rect(x, r.cy() - 90., 718., 180.));
            self.c.label(
                "A spell has put you to sleep",
                rect(x, r.cy() - 76., 718., 50.),
                23.,
                TEXT,
            );
            self.button(
                rect(r.cx() - 165., r.cy() + 8., 154., 44.),
                Action::Game(A::Wake),
                "Wait · Enter",
                false,
            );
            if let Some(&id) = p.spells.iter().find(|id| {
                s.original
                    .script(scripts::Owner::Cast(**id))
                    .actions
                    .values()
                    .any(|a| {
                        matches!(
                            a,
                            scripts::Action::Magic(crate::rpg_rules::magic::SpellEffect::Member(
                                crate::rpg_rules::magic::MemberSpell::Wake
                            ))
                        )
                    })
            }) {
                self.button(
                    rect(r.cx() + 11., r.cy() + 8., 154., 44.),
                    Action::Game(A::Spell(id)),
                    "Cast awaken",
                    false,
                );
            }
            return;
        }
        self.panel(rect(x, y, 718., 660.));
        for (j, (cmd, label)) in [
            (A::Bag, "Inventory"),
            (A::Crafting, "Craft"),
            (A::Spells, "Spells"),
            (A::Journal, "Journal"),
            (A::Live, "Scripts"),
            (A::Close, "Close"),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                rect(x + 20. + j as f32 * 114., y + 20., 109., 44.),
                Action::Game(cmd),
                label,
                a.panel == Some(cmd),
            );
        }
        let actor = &rules.actors[&p.actor];
        self.actor_portrait(lib, rules, p, p.actor, rect(x + 30., y + 75., 50., 50.));
        self.c.label(&format!("{}    ·    Level {}    ·    {} XP    ·    {} gold    ·    {} shield    ·    {} light",actor.name,crate::rpg_rules::actor::level(p.xp),p.xp,p.gold,p.shield,p.light),rect(x+82.,y+76.,608.,50.),17.,GOLD);
        if a.panel == Some(A::Spells) && !p.companions.is_empty() {
            self.c.fill(rect(x + 76., y + 75., 616., 52.), INK);
            for (index, (cmd, title, id)) in [
                (A::Caster, "Caster", a.caster),
                (A::Recipient, "Aid", a.recipient),
            ]
            .into_iter()
            .enumerate()
            {
                let name = rules.actors.get(&id).unwrap_or(actor);
                let (hp, mp) = p.companions.get(&id).map_or((p.hp, p.mp), |c| (c.hp, c.mp));
                self.button(
                    rect(x + 82. + index as f32 * 303., y + 78., 297., 43.),
                    Action::Game(cmd),
                    &format!("{title} · {}  {hp} HP  {mp} MP", name.name),
                    false,
                );
            }
        }
        let mut entries = Vec::new();
        match a.panel {
            Some(A::Live) => {
                for (&point, cell) in view.map.layer(view.camera.level) {
                    let Some(binding) = cell.binding else {
                        continue;
                    };
                    let e = &rules.behaviors[&binding.behavior];
                    for &t in e.events.keys() {
                        let title = e
                            .speaker
                            .map_or_else(|| e.prompt.clone(), |id| rules.actors[&id].name.clone());
                        let event = if let Trigger::Watch(n) = t {
                            format!("On Change {}", n + 1)
                        } else {
                            t.label().into()
                        };
                        entries.push((
                            cell.object.unwrap_or(307),
                            title,
                            format!("{event} · {}, {}", point[0], point[1]),
                            Some((A::InspectAt(point, t), "Edit")),
                        ));
                    }
                }
            }
            Some(A::Crafting) => {
                for (&id, i) in &rules.items {
                    if i.goods.recipe.is_empty() || (i.goods.local && local != id) {
                        continue;
                    }
                    let info = i
                        .goods
                        .recipe
                        .iter()
                        .map(|(k, n)| format!("{} × {n}", rules.items[k].name))
                        .collect::<Vec<_>>()
                        .join(", ");
                    entries.push((
                        i.icon,
                        format!("{} × {}", i.name, i.goods.yield_count.max(1)),
                        format!("{} · {info}", i.goods.station.label()),
                        Some((A::Craft(id), "Craft")),
                    ));
                }
            }
            Some(A::Bag) => {
                for (&id, &n) in &p.inventory {
                    let i = &rules.items[&id];
                    let action = if s.original.scripts.items.contains_key(&id) {
                        "Use"
                    } else if p.torch == Some(id) {
                        "Put out"
                    } else if i.kind == ItemKind::Torch {
                        "Light"
                    } else if p.equipped.contains(id) {
                        "Remove"
                    } else if matches!(
                        i.kind,
                        ItemKind::Weapon | ItemKind::Ranged | ItemKind::Armor
                    ) {
                        "Equip"
                    } else {
                        "Use"
                    };
                    entries.push((
                        if p.torch == Some(id) && i.goods.lit != 0 {
                            i.goods.lit
                        } else {
                            i.icon
                        },
                        format!("{} × {n}", i.name),
                        format!(
                            "{}   ·   {}",
                            i.gear().map_or(i.kind.label(), |g| g.slot().label()),
                            i.power
                        ),
                        Some((A::Use(id), action)),
                    ));
                }
            }
            Some(A::Spells) => {
                for &id in p.companions.get(&a.caster).map_or(&p.spells, |c| &c.spells) {
                    let spell = &rules.spells[&id];
                    let info = format!(
                        "{}   ·   {} MP   ·   Lv {}",
                        s.original.aim(id).label(),
                        spell.mana,
                        spell.level
                    );
                    entries.push((
                        spell.icon,
                        spell.name.clone(),
                        info,
                        Some((
                            if s.original.aimed(id) {
                                A::Aim(id)
                            } else {
                                A::Spell(id)
                            },
                            if s.original.aimed(id) { "Aim" } else { "Cast" },
                        )),
                    ));
                }
            }
            _ => {
                for (name, rank) in &p.skills {
                    entries.push((399, name.clone(), format!("Skill · {rank}"), None));
                }
                for id in &p.party {
                    if let Some(npc) = rules.actors.get(id) {
                        entries.push((
                            npc.icon,
                            npc.name.clone(),
                            p.companions.get(id).map_or_else(
                                || "Companion".into(),
                                |c| format!("{} HP · {} MP · {} XP", c.hp, c.mp, c.xp),
                            ),
                            p.companions
                                .get(id)
                                .map(|c| (A::OrderAlly(*id), c.order.label())),
                        ));
                    }
                }
                for (condition, steps) in &p.conditions {
                    entries.push((
                        425,
                        condition.label().into(),
                        format!("{steps} steps"),
                        None,
                    ));
                }
                for (name, stage) in &p.quests {
                    entries.push((
                        307,
                        name.clone(),
                        p.objectives
                            .get(name)
                            .cloned()
                            .unwrap_or_else(|| format!("Stage {stage}")),
                        None,
                    ));
                }
                for name in &p.completed {
                    entries.push((
                        349,
                        name.clone(),
                        p.objectives
                            .get(name)
                            .cloned()
                            .unwrap_or_else(|| "Completed".into()),
                        None,
                    ));
                }
            }
        }
        let pages = entries.len().div_ceil(LINES);
        let page = a.page.min(pages.saturating_sub(1));
        if entries.is_empty() {
            self.c
                .label("Nothing here yet", rect(x, y + 250., 718., 80.), 19., MUTED)
        }
        for (j, (icon, name, info, cmd)) in
            entries.iter().skip(page * LINES).take(LINES).enumerate()
        {
            let row = rect(x + 24., y + 137. + j as f32 * 57., 670., 53.);
            self.c.fill(row, INK);
            if let Some((A::OrderAlly(id), _)) = cmd {
                self.actor_portrait(lib, rules, p, *id, rect(row.x + 8., row.y + 4., 45., 45.));
            } else {
                self.spell_glyph(
                    lib,
                    match cmd {
                        Some((A::Aim(id) | A::Spell(id), _)) => *id,
                        _ => 0,
                    },
                    *icon,
                    rect(row.x + 8., row.y + 4., 45., 45.),
                );
            }
            self.c.text(
                name,
                rect(row.x + 64., row.y, 216., row.h),
                18.,
                Face::Body,
                TEXT,
                false,
            );
            self.c.text(
                info,
                rect(
                    row.x + 280.,
                    row.y,
                    if matches!(cmd, Some((A::Use(_) | A::Aim(_) | A::Spell(_), _))) {
                        194.
                    } else {
                        272.
                    },
                    row.h,
                ),
                16.,
                Face::Body,
                MUTED,
                false,
            );
            if let Some((cmd, label)) = cmd {
                if let A::Use(id) = cmd {
                    self.button(
                        rect(row.right() - 186., row.y + 6., 76., 41.),
                        Action::Game(A::Drop(*id)),
                        "Drop",
                        false,
                    );
                }
                if let A::Aim(id) | A::Spell(id) = cmd
                    && a.caster == 0
                {
                    let name = p
                        .favorites
                        .iter()
                        .position(|v| v == id)
                        .map_or_else(|| "Pin".to_string(), |i| format!("#{}", i + 1));
                    self.button(
                        rect(row.right() - 186., row.y + 6., 76., 41.),
                        Action::Game(A::Favorite(*id)),
                        &name,
                        p.favorites.contains(id),
                    );
                }
                self.button(
                    rect(row.right() - 105., row.y + 6., 99., 41.),
                    Action::Game(*cmd),
                    label,
                    false,
                )
            }
        }
        if page > 0 {
            self.button(
                rect(x + 24., y + 605., 80., 38.),
                Action::Game(A::Page(-1)),
                "‹",
                false,
            )
        }
        if page + 1 < pages {
            self.button(
                rect(x + 614., y + 605., 80., 38.),
                Action::Game(A::Page(1)),
                "›",
                false,
            )
        }
        #[cfg(feature = "desktop")]
        if a.panel == Some(A::Journal) {
            #[cfg(feature = "desktop")]
            for (i, title) in ["Save · K", "Restore · U"].into_iter().enumerate() {
                self.button(
                    rect(x + 235. + 128. * i as f32, y + 604., 119., 40.),
                    Action::Game(A::Checkpoint(i == 0)),
                    title,
                    false,
                );
            }
            return;
        }
        if a.panel == Some(A::Bag) && p.points() > 0 {
            for (j, name) in ["+ STR", "+ DEX", "+ INT"].into_iter().enumerate() {
                self.button(
                    rect(x + 165. + j as f32 * 130., y + 605., 118., 40.),
                    Action::Game(A::Stat(j)),
                    name,
                    false,
                );
            }
            return;
        }
        self.c.label(
            &format!(
                "HP {} / {}    ·    MP {} / {}",
                p.hp,
                crate::rpg_rules::actor::max_hp(p.xp),
                p.mp,
                p.stats(actor)[2]
            ),
            rect(x + 120., y + 600., 478., 46.),
            18.,
            TEXT,
        );
    }
}

fn project(view: &View<'_>, r: Rect, p: Point, height: f32) -> Option<[f32; 2]> {
    let camera = view.camera;
    let map = view.map;
    let cell = map.layer(camera.level).get(&p)?;
    let base = map.floor_at(camera.level, p, *cell, 0., 0.);
    // Target the upright cutout, while area markers and doors follow the geometry.
    let sprite = height >= 0. && cell.object.is_some_and(|id| !view.lib.is_door(id));
    view.projection(r).screen_at(
        [p[0] as f32, base + height, p[1] as f32],
        sprite.then_some(base - 1.),
    )
}
impl Panel<'_> {
    pub(super) fn aim(
        &mut self,
        view: &View<'_>,
        r: Rect,
        id: u32,
        at: Point,
        targets: &[Point],
        (radius, wall): (u32, bool),
    ) {
        self.hits.clear();
        let spell = &view.rules.spells[&id];
        let here = view.camera.point();
        for &p in targets {
            let height = if view.map.layer(view.camera.level)[&p].object.is_some() {
                0.12
            } else {
                -0.78
            };
            let Some([x, y]) = project(view, r, p, height) else {
                continue;
            };
            let marker = rect(x - 16., y - 16., 32., 32.);
            let tint = if p == at { GOLD } else { MUTED };
            for d in [-1., 1.] {
                for e in [-1., 1.] {
                    let left = x + 16. * d;
                    let top = y + 16. * e;
                    let h = rect(left - if d > 0. { 10. } else { 0. }, top, 11., 2.);
                    let v = rect(left, top - if e > 0. { 10. } else { 0. }, 2., 11.);
                    for b in [h, v] {
                        self.c.fill(b.inset(-1.), INK);
                        self.c.fill(b, tint);
                    }
                }
            }
            if p == at {
                self.c.fill(rect(x - 3., y - 3., 6., 6.), INK);
                self.c.fill(rect(x - 2., y - 2., 4., 4.), GOLD);
            }
            self.hit(marker, Action::Game(A::Choose(p)), "Select target");
        }
        let radius = radius.min(32) as i32;
        if radius > 0 {
            let [dx, dz] = view.camera.forward();
            for x in -radius..=radius {
                for z in -radius..=radius {
                    if (wall && (if dx.abs() > dz.abs() { x != 0 } else { z != 0 }))
                        || x.abs() + z.abs() > radius
                    {
                        continue;
                    }
                    let q = [at[0] + x, at[1] + z];
                    let Some(cell) = view.map.layer(view.camera.level).get(&q) else {
                        continue;
                    };
                    if cell.wall.is_none()
                        && let Some([u, v]) = project(view, r, q, -0.93)
                    {
                        self.c.fill(rect(u - 5., v - 3., 10., 6.), GOLD);
                    }
                }
            }
        }
        let many = targets.len() > 1;
        let w = if many { 490. } else { 392. };
        let x = r.cx() - w * 0.5;
        let y = r.bottom() - 134.;
        self.panel(rect(x, y, w, 116.));
        let name = view.map.layer(view.camera.level)[&at]
            .binding
            .and_then(|b| view.rules.behaviors[&b.behavior].speaker)
            .map(|i| view.rules.actors[&i].name.as_str())
            .unwrap_or("Floor");
        self.spell_glyph(view.lib, id, spell.icon, rect(x + 16., y + 11., 39., 39.));
        self.c.text(
            &spell.name,
            rect(x + 66., y + 7., w - 174., 27.),
            18.,
            Face::Title,
            GOLD,
            false,
        );
        self.c.text(
            &format!(
                "{name}  ·  {} steps  ·  radius {}",
                super::super::party::distance(at, here),
                radius
            ),
            rect(x + 66., y + 32., w - 80., 22.),
            15.,
            Face::Body,
            TEXT,
            false,
        );
        self.c.label(
            &format!("{} MP", spell.mana),
            rect(x + w - 84., y + 10., 74., 24.),
            16.,
            TEXT,
        );
        let choices = [
            (A::Cycle(-1), "Previous"),
            (A::Cycle(1), "Next"),
            (A::Close, "Cancel"),
            (A::Confirm, "Cast"),
        ];
        let span = (w - 22.) / if many { 4. } else { 2. };
        for (i, (cmd, label)) in choices
            .into_iter()
            .skip(if many { 0 } else { 2 })
            .enumerate()
        {
            self.button(
                rect(x + 14. + span * i as f32, y + 62., span - 6., 41.),
                Action::Game(cmd),
                label,
                cmd == A::Confirm,
            );
        }
    }
    pub(super) fn magic_hud(&mut self, v: &View<'_>, r: Rect, s: &Session) {
        use crate::rpg_rules::encounter::{Condition, Owner};
        if let Some((p, id, at)) = s.adventure.bolt
            && let Some([x, y]) = project(v, r, p, 0.)
        {
            let t = at.elapsed().as_secs_f32() / 0.32;
            if t < 1. {
                let size = 48. - t * 26.;
                self.spell_glyph(
                    v.lib,
                    id,
                    v.rules.spells[&id].icon,
                    rect(
                        r.cx() + (x - r.cx()) * t - size / 2.,
                        r.bottom() * 0.82 + (y - r.bottom() * 0.82) * t - size / 2.,
                        size,
                        size,
                    ),
                );
            }
        }
        let sight = s.player.conditions.contains_key(&Condition::Sight);
        let survey = s.player.conditions.contains_key(&Condition::Survey);
        if !sight && !survey {
            return;
        }
        let anchor = [96., 214.];
        let here = v.camera.point();
        self.panel(rect(16., 134., 160., 160.));
        let scale = if survey { 5. } else { 9. };
        for (&p, c) in v.map.layer(v.camera.level) {
            let dx = (p[0] - here[0]) as f32 * scale;
            let dz = (p[1] - here[1]) as f32 * scale;
            if dx.abs().max(dz.abs()) > 72. {
                continue;
            }
            let found = matches!(c.fixture.kind, setup::Type::Secret | setup::Type::Trap)
                && !c.fixture.active
                || c.loose.is_some()
                || c.binding.is_some_and(|b| {
                    matches!(v.rules.behaviors[&b.behavior].owner, Some(Owner::Item(_)))
                });
            let color = if here == p {
                TEXT
            } else if sight && found {
                GOLD
            } else if c.wall.is_some() {
                EDGE
            } else {
                rgb(0x41545c)
            };
            self.c.fill(
                rect(anchor[0] + dx, anchor[1] + dz, scale - 1., scale - 1.),
                color,
            );
        }
    }
}
