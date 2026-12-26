use super::{view::*, *};
mod adventure;
mod avatar;
pub(super) use avatar::creator_stage;
fn brand(ui: &mut Panel<'_>, menu_height: f32) {
    ui.c.glow(38., menu_height + 34., 58., [0.94, 0.36, 0.06, 0.24]);
    ui.c.ornament(
        rect(14., menu_height + 5., 48., 58.),
        rect(0., 64., 20., 24.),
        WHITE,
    );
    ui.c.text(
        "Eldiron",
        rect(72., menu_height + 4., 154., 35.),
        30.,
        Face::Title,
        TEXT,
        false,
    );
    ui.c.text(
        "F I R S T   L I G H T",
        rect(74., menu_height + 37., 150., 22.),
        14.,
        Face::Body,
        GOLD,
        false,
    );
}

mod ceiling_panel;
mod floors;
mod graph;
pub(super) use graph::wrapped as dialogue_lines;
mod library;
mod map_panel;
mod options;
mod playtest;
mod rules;
mod settings;
mod style_panel;
mod terrain_panel;
mod text_edit;

impl Group {
    fn grid(
        &self,
        lib: &Library,
        query: &str,
        outdoors: bool,
        width: f32,
    ) -> (Vec<BrushId>, usize, f32, f32) {
        let ids = if !query.is_empty() {
            self.all
                .iter()
                .copied()
                .filter(|&id| {
                    let b = lib.brush(id);
                    b.name.to_lowercase().contains(query)
                        || b.id.to_lowercase().contains(query)
                        || query == format!("#{id}")
                })
                .collect::<Vec<_>>()
        } else if self.all_visible {
            self.all.clone()
        } else if self.name == "Surfaces" && outdoors {
            [49, 67, 43, 110]
                .into_iter()
                .chain(self.pinned.iter().copied())
                .collect()
        } else {
            self.pinned.clone()
        };
        let cols = if self.name == "Characters" || self.name == "Monsters" {
            5
        } else {
            4
        };
        let step = (width - 10.) / cols as f32;
        let height = if self.name == "Doors" {
            step * 1.32
        } else if cols == 5 {
            step * 1.43
        } else {
            step
        };
        (ids, cols, step, height)
    }
}
struct Panel<'a> {
    c: &'a mut Canvas,
    hits: &'a mut Vec<Hit>,
    mouse: [f32; 2],
}
impl Panel<'_> {
    fn time_slider(&mut self, r: Rect, minute: u16) {
        let rail = travel::clock_track(r);
        self.c.fill(r, INK);
        self.c
            .edge(r, 1., if r.has(self.mouse) { GOLD } else { EDGE });
        self.c.text(
            "Time",
            rect(rail.x, r.y + 1., rail.w - 52., 21.),
            15.,
            Face::Body,
            MUTED,
            false,
        );
        self.c.label(
            &format!("{:02}:{:02}", minute / 60, minute % 60),
            rect(rail.right() - 44., r.y + 1., 46., 21.),
            16.,
            TEXT,
        );
        // URPG's hour bands mirror the dawn and dusk windows used outdoors.
        self.c.fill(rail.inset(-1.), rgb(0x030608));
        for hour in 0..24 {
            let ink = match hour {
                5 | 18 => 0x854b56,
                6 | 17 => 0xc27750,
                7..=16 => 0xd6ac55,
                _ => 0x30395f,
            };
            let x = rail.x + rail.w * hour as f32 / 24.;
            self.c
                .fill(rect(x, rail.y, rail.w / 24. + 0.1, rail.h), rgb(ink));
        }
        for i in 0..=4 {
            let x = rail.x + rail.w * i as f32 / 4.;
            self.c.fill(rect(x, rail.bottom() + 1., 1., 3.), MUTED);
        }
        let fraction = (f32::from(minute) / f32::from(travel::LAST_MINUTE)).min(1.);
        self.c.jewel(rail.x + rail.w * fraction, rail.cy(), 18.);
        self.hit(
            r,
            Action::MapSettings(MapAction::Time),
            "Drag to set the world start time",
        );
    }
    fn touch_controls(&mut self, r: Rect) {
        let y = r.bottom() - 75.;
        let x = r.right() - 337.;
        // Use pixel arrows so movement controls don't depend on font coverage.
        for (i, (shape, action)) in [
            (LEFT, Action::Walk(0., -1.)),
            (UP, Action::Walk(1., 0.)),
            (DOWN, Action::Walk(-1., 0.)),
            (RIGHT, Action::Walk(0., 1.)),
        ]
        .into_iter()
        .enumerate()
        {
            self.icon(
                rect(x + i as f32 * 63., y, 59., 56.),
                action,
                shape,
                "",
                false,
                false,
            );
        }
        self.button(rect(x + 252., y, 59., 56.), Action::Interact, "Use", false);
    }
    fn hit(&mut self, r: Rect, a: Action, label: &str) {
        let r = r.intersect(self.c.clip);
        if r.w > 0. && r.h > 0. {
            self.hits.push(Hit {
                rect: r,
                action: a,
                hint: label.into(),
            });
        }
    }
    fn button(&mut self, r: Rect, a: Action, label: &str, on: bool) {
        self.c.button(r, on, r.has(self.mouse));
        self.c.text(
            label,
            r.inset(3.),
            17.,
            Face::Body,
            if on { INK } else { TEXT },
            true,
        );
        self.hit(r, a, "");
    }
    fn icon(&mut self, r: Rect, a: Action, shape: &[u16], hint: &str, on: bool, flat: bool) {
        let hover = r.has(self.mouse);
        if !flat {
            self.c.button(r, on, hover);
        }
        let color = if flat && (hover || on || a == Action::Play) {
            GOLD
        } else if on {
            INK
        } else {
            TEXT
        };
        let s = (r.h / 19.).max(1.);
        for (y, row) in shape.iter().enumerate() {
            for x in 0..12 {
                if row & (1 << (11 - x)) != 0 {
                    self.c.fill(
                        rect(
                            r.cx() + s * (x as f32 - 6.),
                            r.cy() + s * (y as f32 - shape.len() as f32 / 2.),
                            s + 0.05,
                            s + 0.05,
                        ),
                        color,
                    );
                }
            }
        }
        self.hit(r, a, hint);
    }
    fn section(&mut self, r: Rect, name: &str, open: bool, a: Action) {
        let hover = r.has(self.mouse);
        if hover || open {
            self.c.slate(
                r,
                if hover { 1.66 } else { 1.32 },
                if hover { 1.25 } else { 1.05 },
            );
        }
        self.c.fill(rect(r.x, r.bottom() - 1., r.w, 1.), INK);
        let (x, y) = (r.x + 17., r.cy());
        let arrow = if open {
            [[x - 5., y - 2.], [x + 5., y - 2.], [x, y + 4.]]
        } else {
            [[x - 2., y - 5.], [x - 2., y + 5.], [x + 4., y]]
        };
        if self.c.clip.inset(5.).has([x, y]) {
            self.c.tri(arrow, GOLD);
        }
        self.c.text(
            name,
            rect(r.x + 31., r.y, r.w - 43., r.h),
            17.,
            Face::Body,
            TEXT,
            false,
        );
        self.hit(r, a, "");
    }
    fn numeric_value(
        &mut self,
        r: Rect,
        field: Number,
        value: &str,
        input: &Option<(Number, String)>,
    ) {
        let active = input
            .as_ref()
            .filter(|(k, _)| *k == field)
            .map(|(_, s)| format!("{s}|"));
        let hover = r.has(self.mouse) || active.is_some();
        if hover {
            self.c.fill(r, INK);
        }
        self.c.label(
            active.as_deref().unwrap_or(value),
            r,
            16.,
            if hover { GOLD } else { TEXT },
        );
        self.hit(r, Action::Number(field), value);
    }
    fn number(&mut self, r: Rect, field: Number, label: &str, input: &Option<(Number, String)>) {
        let text = input
            .as_ref()
            .filter(|(k, _)| *k == field)
            .map(|(_, s)| format!("{s}|"));
        self.c.button(r, text.is_some(), r.has(self.mouse));
        self.c.label(
            text.as_deref().unwrap_or(label),
            r.inset(3.),
            17.,
            if text.is_some() { INK } else { TEXT },
        );
        self.hit(
            r,
            Action::Number(field),
            label
                .split_whitespace()
                .last()
                .unwrap_or_default()
                .trim_start_matches('#'),
        );
    }
    fn panel(&mut self, r: Rect) {
        self.c.slate(r, 1., 0.68);
        self.c.edge(r, 1., INK);
        self.c.fill(rect(r.x + 1., r.y + 1., r.w - 2., 1.), EDGE);
    }
    fn artwork(&mut self, r: Rect, uv: Rect, on: bool, a: Action, name: &str) {
        self.c.fill(r, INK);
        self.c.fill(rect(r.x, r.bottom() - 1., r.w, 1.), EDGE);
        let image = r.inset(3.).fit(uv.w, uv.h);
        if matches!(a, Action::Brush(_)) {
            self.c.world_sprite(image, uv, WHITE);
        } else {
            self.c.sprite(image, uv, WHITE);
        }
        if on || r.has(self.mouse) {
            self.c.edge(
                r.inset(-1.),
                if on { 2. } else { 1.5 },
                if on { GOLD } else { MUTED },
            );
        }
        self.hit(r, a, name);
    }
}

const LEFT: &[u16] = &[0x080, 0x180, 0x380, 0x7fe, 0x7fe, 0x380, 0x180, 0x080];
const RIGHT: &[u16] = &[0x010, 0x018, 0x01c, 0x7fe, 0x7fe, 0x01c, 0x018, 0x010];
const UP: &[u16] = &[
    0x060, 0x0f0, 0x1f8, 0x3fc, 0x060, 0x060, 0x060, 0x060, 0x060, 0x060,
];
const DOWN: &[u16] = &[
    0x060, 0x060, 0x060, 0x060, 0x060, 0x060, 0x3fc, 0x1f8, 0x0f0, 0x060,
];
const NEW: &[u16] = &[
    0x7e0, 0x430, 0x418, 0x40c, 0x404, 0x404, 0x404, 0x404, 0x404, 0x404, 0x7fc,
];
const OPEN: &[u16] = &[
    0x780, 0x7fc, 0x400, 0x5ff, 0x5fe, 0x7fe, 0x7fc, 0x7fc, 0x7fc,
];
const SAVE: &[u16] = &[
    0x7fc, 0x63c, 0x63c, 0x63c, 0x7fc, 0x404, 0x404, 0x404, 0x404, 0x7fc,
];
const UNDO: &[u16] = &[
    0x100, 0x300, 0x7f8, 0xffc, 0x306, 0x102, 0x006, 0x00c, 0x1f8,
];
const REDO: &[u16] = &[
    0x008, 0x00c, 0x1fe, 0x3ff, 0x60c, 0x408, 0x600, 0x300, 0x1f8,
];
const CURSOR: &[u16] = &[
    0x400, 0x600, 0x700, 0x780, 0x7c0, 0x7e0, 0x7f0, 0x7f8, 0x660, 0x430, 0x030, 0x018,
];
const EYE: &[u16] = &[
    0x1f8, 0x30c, 0x666, 0xcf3, 0x8f1, 0xcf3, 0x666, 0x30c, 0x1f8,
];
const ABOVE: &[u16] = &[
    0xfff, 0x861, 0x861, 0x861, 0x861, 0xfff, 0xfff, 0x861, 0x861, 0x861, 0x861, 0xfff,
];
const CUBE: &[u16] = &[
    0x060, 0x198, 0x606, 0x801, 0xe07, 0x999, 0x861, 0x861, 0x861, 0x666, 0x1f8, 0x060,
];
const PAINT: &[u16] = &[
    0x003, 0x007, 0x00e, 0x01c, 0x038, 0x070, 0x060, 0x180, 0x3c0, 0x3c0, 0x780,
];
const ERASE: &[u16] = &[
    0x038, 0x07c, 0x0fe, 0x1ff, 0x3fe, 0x5fc, 0x8b8, 0xc70, 0x6e0, 0x3ff,
];
const PICK: &[u16] = &[
    0x003, 0x027, 0x01e, 0x01c, 0x02a, 0x044, 0x088, 0x110, 0x220, 0x240, 0x780, 0x800,
];
const PLAY: &[u16] = &[
    0x400, 0x700, 0x7c0, 0x7f0, 0x7fc, 0x7ff, 0x7fc, 0x7f0, 0x7c0, 0x700, 0x400,
];
const COPY: &[u16] = &[
    0x7f0, 0x410, 0x5fc, 0x504, 0x504, 0x504, 0x504, 0x704, 0x104, 0x104, 0x1fc,
];
const PASTE: &[u16] = &[
    0x0e0, 0x1f0, 0x7fc, 0x404, 0x404, 0x404, 0x404, 0x404, 0x404, 0x404, 0x7fc,
];

impl Editor {
    pub(super) fn compose(&mut self, size: [u32; 2], dpi: f32, movement: [f32; 3]) {
        self.draw_workspace(size, dpi, movement);
        if self.searching() {
            self.draw_input();
        }
    }
    fn draw_workspace(&mut self, size: [u32; 2], dpi: f32, movement: [f32; 3]) {
        if self.creator.is_none()
            && self.graph.is_none()
            && self.launch.is_none()
            && !self.renaming()
        {
            self.advance(if let Some(Drag::Walk(f, s)) = self.drag {
                [f, s, movement[2]]
            } else {
                movement
            });
        }
        let scale = (dpi * 0.85)
            .min(size[0] as f32 / 1200.)
            .min(size[1] as f32 / 810.)
            .max(0.05);
        if let Some(d) = &mut self.draft
            && let Some(s) = &mut d.lospec
        {
            s.poll();
        }
        self.sync_art();
        self.canvas.begin(size, scale);
        if self.creator.is_some() {
            self.draw_creator();
            return;
        }
        if self.graph.is_some() {
            self.draw_graph();
            return;
        }
        let r = self.canvas.screen;
        let w = r.w;
        let h = r.h;
        let side = (w * 0.199).clamp(242., 328.);
        let menu_height = if self.desktop_bar { 32. } else { 0. };
        let top = menu_height + 68.;
        let bottom = (h * 0.135).clamp(108., 145.);
        let world = rect(side, top, w - side * 2., h - top - bottom);
        let time = self.start.elapsed().as_secs_f32();
        let now = self.now_ms();
        self.canvas.minute = self
            .playing
            .as_ref()
            .map_or(f32::from(self.state.project.clock.minute), |s| {
                s.clock.minute_at(now)
            });
        let embedded = self
            .playing
            .as_ref()
            .is_some_and(|s| s.test.mode == PlayMode::Editor);
        let area = if embedded {
            rect(side, 72., w - 2. * side, h - 144.)
        } else if self.playing.is_some() {
            r
        } else {
            world
        };
        self.prepare_entry(size, scale, area, now);
        self.sync_colors();
        let asset = self.state.project.styles.display(
            self.preview,
            self.draft.as_ref().filter(|_| self.previewing_draft()),
            self.drag,
        );
        let local = if self.playing.is_some() {
            self.local_recipe()
        } else {
            0
        };
        let prompt = self.focus_hint();
        let target = self
            .playing
            .as_ref()
            .and_then(|_| self.target())
            .map(|(_, b)| b);
        if let Some(b) = &mut self.book {
            b.sync(&self.state.project.rules);
        }
        if self.book.is_none() && self.playing.is_none() && self.art_panel && self.draft.is_none() {
            self.frame = self.preview_frame(time);
        }
        self.canvas.visitors.clear();
        if let Some(s) = &self.playing {
            use crate::rpg_rules::encounter::Condition;
            let map = &self.state.project.maps[self.state.map];
            for (&id, c) in &s.player.companions {
                if (c.hp != 0
                    || s.adventure
                        .companion_motion
                        .get(&id)
                        .is_some_and(|m| m.action == direction::Act::Fall && m.live()))
                    && let Some((m, l, p)) = c.position
                    && m == map.id
                    && l == self.camera.level
                    && p != self.camera.point()
                    && map
                        .layer(l)
                        .get(&p)
                        .is_some_and(|cell| cell.object.is_none())
                {
                    self.canvas.visitors.insert(
                        p,
                        draw::Visitor {
                            icon: self.state.project.rules.actors[&id].icon,
                            heading: s.adventure.headings.get(&id).copied().unwrap_or(4),
                            motion: s.adventure.companion_motion.get(&id).copied(),
                            costume: self.lib.costume(
                                &self.state.project.rules,
                                id,
                                Some(c.equipped),
                            ),
                        },
                    );
                }
            }
            for (&p, cell) in map.layer(self.camera.level) {
                if let Some(b) = cell.binding
                    && s.fixtures
                        .conditions
                        .get(&b.placement)
                        .is_some_and(|v| v.contains_key(&Condition::Rat))
                {
                    self.canvas.visitors.insert(
                        p,
                        draw::Visitor {
                            icon: 813,
                            heading: cell.heading,
                            motion: None,
                            costume: None,
                        },
                    );
                }
            }
        }
        self.hits.clear();
        let aim = self
            .playing
            .as_ref()
            .and_then(|s| s.adventure.aim)
            .map(|(id, p)| (id, p, self.spell_targets(id)));
        if let Some(s) = &self.playing {
            self.canvas.poses.worn = self.lib.costume(
                &self.state.project.rules,
                s.player.actor,
                Some(s.player.equipped),
            );
            self.canvas.poses.hero = s.adventure.motion.filter(|m| {
                if m.action == direction::Act::Fall {
                    s.player.hp == 0
                } else {
                    m.live()
                }
            });
        } else if self.art_panel
            && self.book.is_none()
            && self.draft.is_none()
            && direction::actor(self.lib.brush(self.brush))
            && self.turn.preview
        {
            self.canvas.poses.preview = self.selected.map(|p| (p, self.brush, self.view_row()));
        }
        let angle = self.view_angle();
        let terrain_settings = self.terrain_settings();
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        let map = &self.state.project.maps[self.state.map];
        let map = self
            .water
            .as_ref()
            .filter(|_| self.tool == Tool::Sculpt(Shape::Water) && self.playing.is_none())
            .and_then(|d| d.preview.as_ref().ok())
            .unwrap_or(map);
        let mut camera = self.camera;
        if self.playing.as_ref().is_some_and(|s| s.adventure.seated) {
            camera.pitch -= 0.14;
        }
        if let Some(at) = self.playing.as_ref().and_then(|s| s.adventure.quake) {
            let config = self
                .playing
                .as_ref()
                .and_then(|s| s.adventure.shake.as_ref());
            let t = at.elapsed().as_secs_f32() / config.map_or(1., |s| s.duration.max(1) as f32);
            let power = config
                .filter(|s| s.strength > 0)
                .map_or(1., |s| s.strength as f32 / 100.);
            if t < 1. {
                camera.pitch += 0.037 * power * (t * 64.).sin() * (1. - t);
                camera.yaw += 0.027 * power * (t * 44.).sin() * (1. - t)
            }
        }
        let view = View {
            angle,
            zoom: self
                .playing
                .as_ref()
                .map_or(self.view_zoom, |session| session.view_zoom),
            lib: &self.lib,
            rules: &self.state.project.rules,
            map,
            camera,
            time,
            opened: &self.opened,
            preview: self
                .selected
                .filter(|_| {
                    self.playing.is_none()
                        && self.book.is_none()
                        && self.art_panel
                        && self.draft.is_none()
                        && (direction::actor(self.lib.brush(self.brush)) || self.brush == TORCH)
                })
                .map(|p| (p, self.brush, self.frame)),
        };
        self.plan = Plan::default();
        if let Some(session) = &self.playing {
            view.scene(ui.c, area, None, asset);
            let [rain, fog, storm] = session.player.weather;
            if fog != 0 {
                ui.c.fill(r, [0.54, 0.62, 0.66, f32::from(fog) * 0.005]);
            }
            if map.visual.outdoors {
                if storm != 0 {
                    ui.c.fill(r, [0.07, 0.09, 0.15, f32::from(storm) * 0.004]);
                }
                for n in 0..u32::from(rain) * 2 {
                    let x = (n as f32 * 183.3 - time * (90. + f32::from(storm))).rem_euclid(w);
                    let y = (n as f32 * 339.7 + time * 640.).rem_euclid(h);
                    ui.c.fill(rect(x, y, 1., 10.), [0.68, 0.83, 1., 0.38]);
                }
            }
            if session.player.light > 0
                && let Some(lighting) = &mut ui.c.lighting
            {
                lighting.lantern(
                    session
                        .player
                        .torch
                        .and_then(|id| self.state.project.rules.items.get(&id))
                        .map(|v| v.goods.reach)
                        .filter(|n| *n > 0)
                        .unwrap_or(6) as f32,
                );
            }
            overlay(ui.c, area, self.entry.as_ref(), now);
            if embedded {
                ui.play_frame(area);
            }
            let minute = ui.c.minute as u16;
            let stamp = rect(w - 248., 16., 232., 42.);
            ui.c.fill(stamp, [0.01, 0.04, 0.08, 0.76]);
            ui.c.label(
                &format!("{}   ·   {:02}:{:02}", map.name, minute / 60, minute % 60),
                stamp,
                17.,
                TEXT,
            );
            ui.hit(area, Action::Look, "");
            let player = &session.player;
            let rules = &self.state.project.rules;
            let status = rect(166., 16., 186., 42.);
            ui.c.fill(status, [0.01, 0.04, 0.08, 0.76]);
            ui.c.label(
                &format!(
                    "HP {} / {}    MP {}",
                    player.hp,
                    crate::rpg_rules::actor::max_hp(player.xp),
                    player.mp
                ),
                status,
                16.,
                TEXT,
            );
            if let Some(spell) = player.spells.first().and_then(|id| rules.spells.get(id)) {
                let key = if cfg!(target_os = "ios") { "" } else { "H   " };
                ui.button(
                    rect(360., 16., 136., 42.),
                    Action::Cast,
                    &format!("{key}{}  ·  {}", spell.name, spell.mana),
                    false,
                );
            }
            if let Some((id, p, targets)) = aim {
                let area_info = self
                    .state
                    .project
                    .script(scripts::Owner::Cast(id))
                    .area(&rules.spells[&id]);
                ui.aim(&view, area, id, p, &targets, area_info);
                return;
            }
            ui.magic_hud(&view, area, session);
            if session.modal() {
                ui.play_modal(session, rules, &self.lib, local, &view);
                return;
            }
            if embedded {
                self.plan = ui.play_tools(area, &view, session, target);
            }
            ui.play_hud(session, rules, &self.lib, target, area);
            if let Some(prompt) = prompt {
                let hint = rect(w / 2. - 144., h - 115., 288., 42.);
                let action = if cfg!(target_os = "ios") { "Use" } else { "F" };
                ui.button(
                    hint,
                    Action::Interact,
                    &format!("{action}    {prompt}"),
                    false,
                );
            }
            let stop = rect(16., 16., 142., 42.);
            ui.button(stop, Action::Play, "Stop   Esc", false);
            if let Some((at, text)) = &self.notice
                && at.elapsed().as_secs_f32() < 2.8
            {
                ui.play_notice(session, rules, &self.lib, text);
            }
            if cfg!(target_os = "ios") {
                ui.touch_controls(r);
                return;
            }
            ui.c.label(
                if view.angle.orthographic() {
                    "W / S   Walk     •     A / D   Turn     •     Q / E   Strafe     •     Scroll   Zoom     •     F   Use"
                } else {
                    "W / S   Walk     •     A / D   Turn     •     Q / E   Strafe     •     Drag   Look     •     F   Use"
                },
                rect(area.x, h - 55., area.w, 40.),
                18.,
                TEXT,
            );
            return;
        }
        let inset = self.mode == Mode::Mixed;
        let plan_area = if inset {
            // Keep the lower left fixed. Leave the tool row and iPad movement buttons accessible.
            let right = if cfg!(target_os = "ios") { 352. } else { 64. };
            let [width, height] = self.inset_size.unwrap_or([world.w * 0.5, world.h * 0.46]);
            let width = width.clamp(210., (world.w - right).max(210.));
            let height = height.clamp(158., (world.h - 76.).max(158.));
            rect(world.x, world.bottom() - height, width, height)
        } else {
            world
        };
        let plan = plan_for(self.extent, plan_area, self.center, self.zoom);
        let end = plan.at(self.mouse);
        let placement = match (self.drag, self.tool) {
            (Some(Drag::Build(t, p)), _) if matches!(t, Build::Site(_)) || t.flight() => {
                Some((t, p))
            }
            (_, Tool::Build(t))
                if t.flight()
                    || matches!(
                        t,
                        Build::Site(
                            construction::Kind::MoveFlight
                                | construction::Kind::Door
                                | construction::Kind::MoveDoor
                        )
                    ) =>
            {
                Some((t, end))
            }
            _ => None,
        }
        .filter(|_| plan_area.has(self.mouse) && self.mode != Mode::Three)
        .map(|(tool, start)| construction::Placement {
            tool,
            start,
            end,
            level: self.camera.level,
            dir: self.direction,
            selected: self.selected,
            options: self.site,
        })
        .or_else(|| match self.drag {
            Some(Drag::Structure(grab)) if self.mode != Mode::Three => {
                grab.placement(map, plan, self.mouse)
            }
            _ => None,
        });
        if let Some(place) = placement {
            if self.site_preview.as_ref().is_none_or(|cached| {
                cached.place != place || cached.revision != self.state.revision
            }) {
                let result = Self::build_draft(&self.state, &self.lib, place);
                self.site_preview = Some(construction::Preview {
                    place,
                    revision: self.state.revision,
                    result,
                });
            }
        } else {
            self.site_preview = None;
        }
        let view = View {
            map: self
                .site_preview
                .as_ref()
                .and_then(|p| p.result.as_ref().ok())
                .map_or(map, |(m, _)| m),
            ..view
        };
        if self.mode != Mode::Plan {
            view.scene_with_inset(
                ui.c,
                world,
                self.selected,
                asset,
                inset.then_some(plan_area),
            );
            overlay(ui.c, world, self.entry.as_ref(), now);
            ui.hit(world, Action::Look, "");
            if cfg!(target_os = "ios") {
                ui.touch_controls(world);
            } else {
                let left = if inset {
                    plan_area.right().max(world.x + 250.)
                } else {
                    world.x + 202.
                };
                let width = (world.right() - left - 24.).min(441.);
                let band = rect(
                    world.right() - width - 12.,
                    world.bottom() - 45.,
                    width,
                    34.,
                );
                if width >= 330. {
                    ui.c.fill(band, [0.01, 0.04, 0.08, 0.8]);
                    ui.c.label(
                        if view.angle.orthographic() {
                            "W/S Walk   A/D Turn   F Use   Scroll Zoom"
                        } else if width < 420. {
                            "W/S Walk   A/D Turn   Q/E Strafe   F Use"
                        } else {
                            "W/S  Walk    A/D  Turn    Q/E  Strafe    Drag  Look    F  Use"
                        },
                        band,
                        16.,
                        TEXT,
                    );
                }
            }
        }
        if self.mode != Mode::Three {
            let area = plan_area;
            let g = plan;
            self.plan = g;
            let sculpt = matches!(self.tool, Tool::Sculpt(_));
            view.plan(ui.c, g, self.selected, (!sculpt).then_some(self.mouse));
            ui.c.clip = area;
            if self.floor_panel && self.floor_page == building::FloorPage::Ceilings {
                ui.ceiling_overlay(&view, g);
            }
            for (&p, c) in map.layer(self.camera.level) {
                if c.tile.is_some() || c.ground.is_some() {
                    let [cx, cy] = g.xy(p[0] as f32, p[1] as f32);
                    let size = (g.tile * 0.30).clamp(3., 13.);
                    ui.c.fill(
                        rect(cx - g.tile * 0.46, cy - g.tile * 0.46, size, size),
                        if c.tile.is_some() {
                            rgb(0x47efdc)
                        } else {
                            GOLD
                        },
                    );
                }
            }
            ui.c.clip = r;
            if sculpt {
                ui.terrain_overlay(view.map, g, terrain_settings, self.tool, self.corner);
            }
            let end = g.at(self.mouse);
            let site_mode = self.floor_panel && self.floor_page == building::FloorPage::Houses;
            if site_mode && self.camera.level == 0 {
                ui.c.clip = area;
                let selected = self.selected.and_then(|p| map.section(p));
                let edit = placement.filter(|p| {
                    matches!(
                        p.tool,
                        Build::Site(construction::Kind::Resize | construction::Kind::MoveHouse)
                    )
                });
                let invalid = self
                    .site_preview
                    .as_ref()
                    .is_some_and(|preview| preview.result.is_err());
                let mut grips = None;
                for (i, s) in view.map.sections.iter().enumerate() {
                    let original = map.sections.get(i);
                    let active = selected.is_some() && selected == original;
                    let moving = edit
                        .is_some_and(|p| p.tool == Build::Site(construction::Kind::MoveHouse))
                        && selected
                            .is_some_and(|part| map.main_section(part) && part.group == s.group);
                    let mut bounds = s.plan_bounds(g);
                    if let (Some(place), Some(part)) = (edit, selected)
                        && invalid
                        && moving
                    {
                        bounds.x += (place.start[0] - part.min[0]) as f32 * g.tile;
                        bounds.y += (place.start[1] - part.min[1]) as f32 * g.tile;
                    }
                    let color = if (active || moving) && edit.is_some() {
                        if invalid {
                            rgb(0xff634d)
                        } else {
                            rgb(0x64f395)
                        }
                    } else if active {
                        GOLD
                    } else {
                        rgb(0x64dacf)
                    };
                    if active && edit.is_none() {
                        ui.c.fill(bounds, [1., 0.55, 0.05, 0.16]);
                    }
                    if !(invalid && edit.is_some() && active) {
                        ui.c.edge(bounds.inset(1.), if active { 2.5 } else { 1.5 }, color);
                    }
                    if active && self.tool == Tool::Select && !invalid {
                        grips = Some((s, color));
                    }
                }
                if let Some((s, color)) = grips {
                    let hover = s.grip_at(g, self.mouse);
                    for (edge, handle) in s.handles(g) {
                        ui.c.fill(handle.inset(-1.), INK);
                        ui.c.fill(
                            handle,
                            if hover == Some(edge) && edit.is_none() {
                                WHITE
                            } else {
                                color
                            },
                        );
                        if !edge.contains(&0) && handle.w > 8. {
                            ui.c.fill(handle.inset(4.), INK);
                        }
                    }
                }
                ui.c.clip = r;
            }
            if self.floor_panel
                && self.floor_page == building::FloorPage::Bridges
                && placement.is_none()
            {
                ui.c.clip = area;
                for b in &map.bridges {
                    let (lo, hi) = b.bounds();
                    let [x, z] = g.xy(lo[0] as f32 - 0.5, lo[1] as f32 - 0.5);
                    let span = rect(
                        x,
                        z,
                        (hi[0] - lo[0] + 1) as f32 * g.tile,
                        (hi[1] - lo[1] + 1) as f32 * g.tile,
                    );
                    let active = self.selected.is_some_and(|p| b.contains(p));
                    if active {
                        ui.c.fill(span, [1., 0.55, 0.05, 0.16]);
                    }
                    ui.c.edge(
                        span.inset(1.),
                        2.,
                        if active { GOLD } else { rgb(0x64dacf) },
                    );
                    if active {
                        let hover = b.handle_at(g, self.mouse);
                        for (handle, grip) in b.handles(g) {
                            ui.c.fill(grip.inset(-1.), INK);
                            ui.c.fill(grip, if hover == Some(handle) { WHITE } else { GOLD });
                            if matches!(handle, bridge::Handle::Start | bridge::Handle::End)
                                && grip.w > 8.
                            {
                                ui.c.fill(grip.inset(4.), INK);
                            }
                        }
                    }
                }
                ui.c.clip = r;
            }
            let region = match (self.drag, self.tool) {
                (Some(Drag::Room(p)), _) => Some((p, end)),
                _ if placement.is_some() => placement.map(|p| p.bounds()),
                (Some(Drag::Build(_, p)), _) => Some((p, end)),
                _ => None,
            };
            if let Some(([x, y], [u, v])) = region
                && area.has(self.mouse)
            {
                let [a, b] = g.xy(x.min(u) as f32 - 0.5, y.min(v) as f32 - 0.5);
                let selection = rect(
                    a,
                    b,
                    ((x - u).abs() + 1) as f32 * g.tile,
                    ((y - v).abs() + 1) as f32 * g.tile,
                );
                ui.c.clip = area;
                let invalid = self
                    .site_preview
                    .as_ref()
                    .is_some_and(|p| p.result.is_err());
                let border = if invalid {
                    rgb(0xff634d)
                } else if matches!(self.drag, Some(Drag::Structure(_))) {
                    rgb(0x64f395)
                } else {
                    GOLD
                };
                ui.c.fill(
                    selection,
                    if invalid {
                        [1., 0.14, 0.06, 0.32]
                    } else {
                        [0.2, 0.8, 0.9, 0.24]
                    },
                );
                ui.c.edge(selection, 2., border);
                if let Some(construction::Preview { place, result, .. }) = &self.site_preview {
                    if matches!(
                        place.tool,
                        Build::Site(construction::Kind::Bridge | construction::Kind::ResizeBridge)
                    ) && let Ok((draft, _)) = result
                    {
                        if place.tool == Build::Site(construction::Kind::ResizeBridge)
                            && let Some(b) = draft.bridge_at(place.start)
                        {
                            for (_, grip) in b.handles(g) {
                                ui.c.fill(grip.inset(-1.), INK);
                                ui.c.fill(grip, border);
                            }
                        }
                        // The banks stay on Ground. Mark only the cells that
                        // this placement would actually cut under the deck.
                        let axis = usize::from(place.start[0] == place.end[0]);
                        for i in x..=u {
                            for j in y..=v {
                                let p = [i, j];
                                let [cx, cy] = g.xy(i as f32, j as f32);
                                let tile = rect(cx - g.tile / 2., cy - g.tile / 2., g.tile, g.tile);
                                if p[axis] == place.start[axis] || p[axis] == place.end[axis] {
                                    ui.c.fill(tile, [0.25, 1., 0.4, 0.5]);
                                } else if map.cells.contains_key(&p)
                                    && !draft.cells.contains_key(&p)
                                {
                                    ui.c.edge(tile.inset(2.), 2., rgb(0xff9155));
                                }
                            }
                        }
                    } else if place.tool.flight()
                        || place.tool == Build::Site(construction::Kind::MoveFlight)
                    {
                        let [dx, dz] = DIRECTIONS[place.dir as usize];
                        for n in 0..=STEPS as i32 {
                            let q = [place.start[0] + dx * n, place.start[1] + dz * n];
                            let [x, z] = g.xy(q[0] as f32, q[1] as f32);
                            let tile = rect(x - g.tile / 2., z - g.tile / 2., g.tile, g.tile);
                            if n == STEPS as i32 {
                                ui.c.fill(tile, [0.25, 1., 0.4, 0.5]);
                            } else if map.layer(place.level + 1).contains_key(&q) {
                                ui.c.edge(tile.inset(2.), 2., rgb(0xff9155));
                            }
                        }
                    } else if matches!(
                        place.tool,
                        Build::Site(
                            construction::Kind::Pad
                                | construction::Kind::House
                                | construction::Kind::Wing
                        )
                    ) {
                        ui.c.edge(
                            selection.inset(-g.tile * place.options.blend as f32),
                            1.,
                            border,
                        );
                    }
                    let label = match result {
                        Ok((_, s)) | Err(s) => s,
                    };
                    let band = rect(
                        area.x + 5.,
                        area.y + if inset { 5. } else { 59. },
                        area.w - 10.,
                        29.,
                    );
                    ui.c.fill(band, [0.02, 0.03, 0.04, 0.95]);
                    ui.c.label(label, band, 15., border);
                }
                if matches!(self.tool, Tool::Build(Build::Edge(_))) {
                    let s = selection;
                    ui.c.fill(
                        [
                            rect(s.x, s.y, s.w, 4.),
                            rect(s.right() - 4., s.y, 4., s.h),
                            rect(s.x, s.bottom() - 4., s.w, 4.),
                            rect(s.x, s.y, 4., s.h),
                        ][self.direction as usize],
                        WHITE,
                    );
                }
                ui.c.clip = ui.c.screen;
            }
            if let Some(book) = self
                .book
                .filter(|b| b.id != 0 && b.tab != super::library::Tab::Spells)
                && self.tool == Tool::Paint
                && area.has(self.mouse)
                && matches!(self.drag, None | Some(Drag::Definition))
            {
                let [cx, cy] = g.xy(end[0] as f32, end[1] as f32);
                let tile = rect(cx - g.tile * 0.5, cy - g.tile * 0.5, g.tile, g.tile);
                let free = map.layer(self.camera.level).get(&end).is_some_and(|cell| {
                    cell.wall.is_none() && cell.gate.is_none() && cell.object.is_none()
                });
                ui.c.clip = area;
                if free {
                    let uv = self
                        .lib
                        .uv(book.tab.entry(&self.state.project.rules, book.id).1, 0);
                    ui.c.sprite(tile.fit(uv.w, uv.h), uv, [1., 1., 1., 0.8]);
                }
                ui.c.edge(tile, 1.5, if free { GOLD } else { rgb(0xdf7965) });
                ui.c.clip = r;
            }
            ui.hit(area, Action::Plan, "");
            ui.c.frame(area);
            if inset {
                let size = if cfg!(target_os = "ios") { 52. } else { 36. };
                ui.icon(
                    rect(area.right() - size + 8., area.y - 8., size, size),
                    Action::ResizePlan,
                    &[
                        0x03f, 0x007, 0x00f, 0x01b, 0x031, 0x061, 0x860, 0x8c0, 0xd80, 0xf00,
                        0xe00, 0xfc0,
                    ],
                    "Drag to resize the plan",
                    matches!(self.drag, Some(Drag::ResizePlan { .. })),
                    false,
                );
            }
        }
        if self.mode != Mode::Plan {
            ui.c.frame(world);
        }
        {
            let tools_y = world.bottom() - 57.;
            let tools_x = world.x + 15.;
            if self.mode != Mode::Plan {
                for (i, (choice, icon, hint)) in [
                    (Perspective::FirstPerson, EYE, "Preview first person"),
                    (Perspective::TopDown, ABOVE, "Preview 2.5D top down"),
                    (Perspective::Isometric, CUBE, "Preview isometric"),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.icon(
                        rect(tools_x + i as f32 * 46., top + 14., 42., 42.),
                        Action::PreviewView(choice),
                        icon,
                        hint,
                        choice == angle,
                        false,
                    );
                }
            }
            for (i, (t, shape, label)) in [
                (
                    Tool::Paint,
                    PAINT,
                    if self.book.is_some() {
                        "Place on an empty floor   B"
                    } else {
                        "Place   B"
                    },
                ),
                (
                    Tool::Erase,
                    ERASE,
                    if self.mode == Mode::Plan {
                        "Erase   E"
                    } else {
                        "Erase"
                    },
                ),
                (Tool::Pick, PICK, "Pick   I"),
            ]
            .into_iter()
            .enumerate()
            {
                ui.icon(
                    rect(tools_x + i as f32 * 48., tools_y, 43., 42.),
                    Action::Tool(t),
                    shape,
                    label,
                    self.tool == t,
                    false,
                );
            }
            if self.mode != Mode::Three {
                ui.icon(
                    rect(tools_x + 144., tools_y, 43., 42.),
                    Action::Tool(Tool::Room),
                    &[
                        0xfff, 0x801, 0x801, 0x801, 0x801, 0x801, 0x801, 0x801, 0xf0f,
                    ],
                    "Drag a room   R",
                    self.tool == Tool::Room,
                    false,
                );
            }
            let select_x = if self.mode == Mode::Three { 144. } else { 192. };
            ui.icon(
                rect(tools_x + select_x, tools_y, 43., 42.),
                Action::Tool(Tool::Select),
                CURSOR,
                "Select   V",
                self.tool == Tool::Select,
                false,
            );
            if self.mode == Mode::Plan {
                let x = world.right() - 169.;
                let tools_y = if x < world.x + 255. {
                    tools_y - 48.
                } else {
                    tools_y
                };
                let y = tools_y + 2.;
                ui.button(rect(x, y, 38., 38.), Action::Zoom(0.8), "−", false);
                ui.button(rect(x + 43., y, 38., 38.), Action::Zoom(1.25), "+", false);
                ui.button(rect(x + 86., y, 65., 38.), Action::Fit, "Fit", false);
            }
        }
        ui.build_toolbar(
            world,
            map,
            self.camera.level,
            self.floor_panel,
            matches!(self.tool, Tool::Sculpt(_)),
        );
        ui.panel(rect(0., menu_height, w, 68.));
        brand(&mut ui, menu_height);
        let unit = (w * 0.035).min(52.);
        for (i, (cmd, shape, name)) in [
            (Command::New, NEW, "New project"),
            (Command::Open, OPEN, "Open project"),
            (Command::Save, SAVE, "Save project"),
            (Command::Undo, UNDO, "Undo"),
            (Command::Redo, REDO, "Redo"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 236. + unit * i as f32 + if i > 2 { 17. } else { 0. };
            if i == 0 || i == 3 {
                ui.c.fill(rect(x - 9., menu_height + 18., 1.5, 32.), EDGE);
            }
            ui.icon(
                rect(x, menu_height + 14., unit - 3., 40.),
                if cmd == Command::New {
                    Action::Launch(Some(Launch::Project))
                } else {
                    Action::Host(cmd)
                },
                shape,
                name,
                false,
                true,
            );
        }
        let modes = [
            (Mode::Plan, "Plan", 68., "Edit the overhead map"),
            (Mode::Three, "3D", 54., "Walk through the scene"),
            (
                Mode::Mixed,
                "Plan + 3D",
                101.,
                "Edit the map over the live 3D view",
            ),
        ];
        let total = modes.iter().map(|m| m.2).sum::<f32>() + 6.;
        let mut x = ((w - total) * 0.5).max(276. + unit * 5.);
        let y = menu_height + 15.;
        ui.c.fill(rect(x - 3., y - 3., total + 6., 44.), INK);
        for (mode, name, width, hint) in modes {
            let tab = rect(x, y, width, 38.);
            let active = mode == self.mode;
            if active {
                ui.c.button(tab, true, false);
            } else {
                ui.c.slate(tab, 0.9, 1.1);
            }
            let color = if active {
                INK
            } else if tab.has(self.mouse) {
                GOLD
            } else {
                TEXT
            };
            ui.c.label(name, tab, 17., color);
            ui.hit(tab, Action::Mode(mode), hint);
            x += width + 3.;
        }
        let play = rect(w - 147., menu_height + 14., 127., 40.);
        let clock_width = (play.x - x - 34.).min(254.);
        ui.time_slider(
            rect(
                play.x - clock_width - 17.,
                menu_height + 11.,
                clock_width,
                46.,
            ),
            self.state.project.clock.minute,
        );
        ui.c.button(play, false, play.has(self.mouse));
        ui.icon(
            rect(play.x + 13., play.y, 37., play.h),
            Action::Play,
            PLAY,
            "Play",
            false,
            true,
        );
        ui.c.text(
            "Play",
            rect(play.x + 38., play.y, 55., play.h),
            18.,
            Face::Body,
            TEXT,
            true,
        );
        ui.hit(play, Action::Play, "Play in Editor from the start   Enter");
        let arrow = rect(play.right() - 32., play.y, 32., play.h);
        ui.c.fill(rect(arrow.x, arrow.y + 5., 1., arrow.h - 10.), EDGE);
        ui.icon(
            arrow,
            Action::Launch(Some(Launch::Play)),
            DOWN,
            "Play modes and starting point",
            false,
            true,
        );
        let bar = rect(side, world.bottom(), world.w, bottom);
        ui.panel(bar);
        let paging = self.state.project.maps.len() > 3;
        let start = bar.x + if paging { 51. } else { 14. };
        let step = ((bar.w - if paging { 270. } else { 205. }) / 3.).min(187.);
        for (i, m) in self
            .state
            .project
            .maps
            .iter()
            .enumerate()
            .skip(self.first_map)
            .take(3)
        {
            let x = start + (i - self.first_map) as f32 * step;
            let card = rect(x, bar.y + 10., step - 7., bottom - 20.);
            let active = i == self.state.map;
            if active || card.has(self.mouse) {
                ui.c.slate(card, 1.7, 1.03);
            }
            let art = rect(x + 7., card.y + 7., card.w - 14., card.h - 35.);
            ui.c.fill(art, INK);
            thumbnail(ui.c, m, art.inset(2.), &self.lib);
            ui.c.edge(art, 1., if active { GOLD } else { EDGE });
            if active {
                ui.c.jewel(art.cx(), art.y, 13.);
            }
            ui.c.label(
                &m.name,
                rect(x, art.bottom(), card.w, 24.),
                16.,
                if active { GOLD } else { TEXT },
            );
            ui.hit(
                card,
                Action::Map(i),
                if active { "Map settings" } else { &m.name },
            );
        }
        let mut x = start + step * 3.;
        if paging {
            ui.button(
                rect(bar.x + 10., bar.cy() - 19., 33., 38.),
                Action::Maps(-1),
                "‹",
                false,
            );
            ui.button(
                rect(x, bar.cy() - 19., 33., 38.),
                Action::Maps(1),
                "›",
                false,
            );
            x += 39.;
        }
        // The skyline fades in behind the add button, past the last thumbnail.
        let width = (bar.right() - x).min(4. * bottom);
        let skyline = rect(
            bar.right() - width,
            bar.bottom() - width / 4.,
            width,
            width / 4.,
        );
        ui.c.ornament(skyline, rect(0., 0., 256., 64.), WHITE);
        let add = rect(x, bar.cy() - 34., 55., 68.);
        ui.c.button(add, false, add.has(self.mouse));
        ui.c.label("+", rect(x, add.cy() - 29., 55., 32.), 26., TEXT);
        ui.c.label("Map", rect(x, add.cy() + 2., 55., 24.), 15., TEXT);
        ui.hit(add, Action::Add, "Add map");
        let info = rect(world.right(), bar.y, side, bottom);
        ui.panel(info);
        let tool = match self.tool {
            Tool::Select => "Select",
            Tool::Paint => "Place",
            Tool::Erase => "Erase",
            Tool::Pick => "Pick",
            Tool::Room => "Room",
            Tool::Build(b) => b.name(),
            Tool::Sculpt(b) => b.label(),
        };
        let [cx, cy] = self.camera.point();
        let x = info.x + 18.;
        let settings = rect(info.right() - 73., info.cy() - 44., 60., 31.);
        ui.button(
            settings,
            Action::MapSettings(MapAction::Toggle),
            "Map",
            self.map_panel,
        );
        if self.draft.is_none() {
            ui.button(
                rect(settings.x - 16., settings.y + 38., 76., 33.),
                Action::Setup(setup::Edit::Toggle, 0),
                "Rules",
                self.setup.open,
            );
        }
        let mut line = |n: f32, label: &str, color| {
            ui.c.text(
                label,
                rect(
                    x,
                    info.cy() - 40. + n * 27.,
                    info.w - if n < 2. { 110. } else { 36. },
                    26.,
                ),
                16.,
                Face::Body,
                color,
                false,
            )
        };
        line(0., &format!("{}  ·  {}", map.name, tool), TEXT);
        if self.plan.area.has(self.mouse) {
            let point = self.plan.at(self.mouse);
            let name = map.layer(self.camera.level).get(&point).map_or_else(
                || "Empty".to_owned(),
                |&cell| {
                    if self.floor_panel
                        && self.floor_page == building::FloorPage::Ceilings
                        && cell.wall.is_none()
                    {
                        let roof = map.ceiling_at(cell);
                        if roof.finish.open {
                            if map.cap(self.camera.level, point, cell).is_finite() {
                                "Floor above".into()
                            } else {
                                "Open sky".into()
                            }
                        } else {
                            format!("#{} · {:.2}", roof.finish.tile, roof.height as f32 * 0.25)
                        }
                    } else {
                        self.lib.brush(cell.top()).name.clone()
                    }
                },
            );
            line(
                1.,
                &format!("{}, {}  ·  {}", point[0], point[1], name),
                MUTED,
            );
        } else {
            line(1., &format!("Camera   {cx}, {cy}"), MUTED);
        }
        line(
            2.,
            if let Some(book) = self.book.filter(|b| b.id != 0) {
                book.tab.entry(&self.state.project.rules, book.id).0
            } else if self.saved != self.state.revision {
                "Unsaved changes"
            } else {
                self.lib.brush(self.brush).name.as_str()
            },
            GOLD,
        );
        self.palette_ui(rect(0., top, side, h - top), time);
        let inspector = rect(w - side, top, side, world.h);
        self.events.area = Rect::default();
        if self.draft.is_some() {
            self.style_panel(inspector);
        } else if self.setup.open {
            self.settings_ui(inspector);
        } else if self.book.is_some() {
            self.definition_inspector(inspector);
        } else if self.map_panel {
            self.map_inspector(inspector);
        } else if self.floor_panel {
            self.floor_inspector(inspector);
        } else if let Tool::Sculpt(b) = self.tool {
            self.terrain_inspector(inspector, b);
        } else {
            self.inspector(inspector, time);
        }
        let tip = if let Some((at, text)) = &self.notice
            && at.elapsed().as_secs_f32() < 2.8
        {
            Some(text.text.clone())
        } else if self.hover.elapsed().as_secs_f32() > 0.48 && self.drag.is_none() {
            self.hit()
                .filter(|hit| !hit.hint.is_empty())
                .map(|hit| hit.hint.clone())
        } else {
            None
        };
        if let Some(msg) = tip {
            let width = (msg.chars().count() as f32 * 10. + 28.).min(560.);
            let box_r = rect(
                (self.mouse[0] + 15.).clamp(5., w - width - 6.),
                (self.mouse[1] + 22.).clamp(5., h - 42.),
                width,
                36.,
            );
            self.canvas.fill(box_r, INK);
            self.canvas.edge(box_r, 1., EDGE);
            self.canvas.label(&msg, box_r.inset(5.), 17., TEXT);
        }
        if let Some(menu) = self.launch {
            self.draw_launch(menu);
        }
        #[cfg(feature = "desktop")]
        self.menu_overlay();
    }

    pub(super) fn reveal_brush(&mut self) {
        let outdoors = self.map().visual.outdoors;
        let mut y = 0.;
        for i in 0..self.lib.groups.len() {
            let group = &mut self.lib.groups[i];
            if group.all.contains(&self.brush) {
                group.open = true;
                group.all_visible |= !group.pinned.contains(&self.brush);
            }
            let group = &self.lib.groups[i];
            let (ids, cols, _, height) = group.grid(&self.lib, "", outdoors, self.palette.w);
            if ids.is_empty() {
                continue;
            }
            y += 36.;
            if group.open {
                if let Some(index) = ids.iter().position(|&id| id == self.brush) {
                    let top = y + 6. + (index / cols) as f32 * height;
                    self.scroll = self.scroll.min(top).max(top + height - self.palette.h);
                    return;
                }
                y += ids.len().div_ceil(cols) as f32 * height + 14.;
            }
        }
    }
    fn palette_ui(&mut self, panel: Rect, time: f32) {
        let palette_brush = self.current_material().unwrap_or(self.brush);
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(panel);
        ui.library_tabs(&self.lib, self.book.map(|b| b.tab), panel);
        let panel = rect(panel.x, panel.y + 76., panel.w, panel.h - 76.);
        if self.book.is_some() {
            self.definition_list(panel);
            return;
        }
        let head = rect(18., panel.y, panel.w - 36., 45.);
        let search = self.search || !self.query.is_empty();
        if search {
            let head = rect(head.x, head.y, head.w - 82., head.h);
            ui.hit(head, Action::Search, "Search brushes   /");
            ui.c.fill(head, INK);
            ui.c.edge(head, 1., GOLD);
            let query = if self.query.is_empty() {
                "Search brushes…"
            } else {
                &self.query
            };
            ui.c.text(
                query,
                rect(head.x + 8., head.y, head.w - 40., head.h),
                18.,
                Face::Body,
                TEXT,
                false,
            );
            ui.c.label(
                "×",
                rect(head.right() - 32., head.y, 32., head.h),
                22.,
                TEXT,
            );
        } else {
            ui.c.text("Brushes", head, 21., Face::Title, TEXT, false);
            ui.hit(
                rect(head.x, head.y, head.w - 116., head.h),
                Action::Search,
                "Search brushes   /",
            );
            ui.icon(
                rect(head.right() - 36., head.y + 5., 36., 35.),
                Action::Search,
                &[
                    0x3c0, 0x660, 0x420, 0x420, 0x660, 0x3e0, 0x030, 0x018, 0x00c,
                ],
                "Search   /",
                false,
                true,
            );
        }
        let offset = if search { 76. } else { 116. };
        ui.button(
            rect(head.right() - offset, head.y + 5., 76., 35.),
            Action::Inspect(StyleAction::Open),
            "Style",
            self.draft.is_some(),
        );
        ui.c.fill(rect(5., head.bottom() + 1., panel.w - 10., 1.5), EDGE);
        let area = rect(
            7.,
            head.bottom() + 4.,
            panel.w - 14.,
            panel.bottom() - head.bottom() - 12.,
        );
        self.palette = area;
        ui.c.clip = area;
        let mut y = area.y - self.scroll;
        let query = self.query.to_lowercase();
        for (i, g) in self.lib.groups.iter().enumerate() {
            let (ids, cols, step, height) = g.grid(
                &self.lib,
                &query,
                self.state.project.maps[self.state.map].visual.outdoors,
                area.w,
            );
            if ids.is_empty() {
                continue;
            }
            let open = g.open || !query.is_empty();
            let bar = rect(area.x + 2., y, area.w - 4., 36.);
            if bar.bottom() > area.y && bar.y < area.bottom() {
                ui.section(bar, &g.name, open, Action::Group(i));
                if !g.pinned.is_empty() && query.is_empty() {
                    let more = rect(bar.right() - 68., bar.y + 1., 65., 34.);
                    ui.c.label(
                        if g.all_visible { "Less" } else { "More ›" },
                        more,
                        15.,
                        if more.has(self.mouse) { GOLD } else { MUTED },
                    );
                    ui.hit(more, Action::More(i), "Toggle full collection");
                }
            }
            y += 36.;
            if !open {
                continue;
            }
            y += 6.;
            let count = ids.len();
            for (j, id) in ids.into_iter().enumerate() {
                let a = rect(
                    area.x + 7. + (j % cols) as f32 * step,
                    y + (j / cols) as f32 * height,
                    step - 5.,
                    height - 5.,
                );
                if a.bottom() > area.y && a.y < area.bottom() {
                    let uv = self.lib.symbol(id, self.lib.animated(id, time));
                    ui.artwork(
                        a,
                        uv,
                        id == palette_brush,
                        Action::Brush(id),
                        &self.lib.brush(id).name,
                    );
                }
            }
            y += count.div_ceil(cols) as f32 * height + 8.;
        }
        if y == area.y - self.scroll {
            ui.c.label(
                "No matching brushes",
                rect(12., area.y + 12., area.w - 10., 38.),
                18.,
                MUTED,
            );
        }
        self.limit = (y + self.scroll - area.bottom()).max(0.);
        self.scroll = self.scroll.min(self.limit);
        if self.limit > 0. {
            let h = (area.h * area.h / (self.limit + area.h)).max(24.);
            ui.c.fill(
                rect(
                    area.right() - 3.,
                    area.y + self.scroll / self.limit * (area.h - h),
                    3.,
                    h,
                ),
                EDGE,
            );
        }
        ui.c.clip = ui.c.screen;
    }

    fn inspector(&mut self, p: Rect, time: f32) {
        let view_row = self.view_row();
        let target = self.event_target();
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(p);
        let b = self.lib.brush(self.brush);
        let x = p.x + 18.;
        let w = p.w - 36.;
        let uv = self
            .lib
            .symbol(self.brush, self.lib.animated(self.brush, time));
        ui.c.sprite(rect(x, p.y + 9., 36., 36.).fit(uv.w, uv.h), uv, WHITE);
        ui.c.text(
            target
                .and_then(|(id, _)| {
                    use crate::rpg_rules::encounter::Owner;
                    let rules = &self.state.project.rules;
                    let behavior = &rules.behaviors[&id];
                    match behavior.owner {
                        Some(Owner::Actor(id)) => Some(rules.actors[&id].name.as_str()),
                        Some(Owner::Item(id)) => Some(rules.items[&id].name.as_str()),
                        None => behavior.speaker.map(|id| rules.actors[&id].name.as_str()),
                    }
                })
                .filter(|_| !self.art_panel)
                .unwrap_or(&b.name),
            rect(x + 43., p.y + 4., w - 43., 47.),
            21.,
            Face::Title,
            TEXT,
            false,
        );
        ui.c.fill(rect(p.x + 6., p.y + 52., p.w - 12., 1.6), EDGE);
        let mut y = p.y + 55.;
        if self.selected.is_none() {
            let row = rect(x, y + 4., w, 34.);
            if self.lib.is_wall(self.brush) {
                ui.c.label("Wall · Always blocking", row, 16., MUTED);
            } else if self.lib.is_door(self.brush) {
                ui.c.label("Blocks when closed", row, 16., MUTED);
            } else {
                let blocking = self.lib.blocks(&self.state.project, self.brush);
                ui.c.label("All maps", rect(x, y + 4., w * 0.36, 34.), 16., MUTED);
                ui.button(
                    rect(x + w * 0.36, y + 4., w * 0.64, 34.),
                    Action::ToggleBlocking,
                    if blocking { "Blocking" } else { "Non-blocking" },
                    blocking,
                );
            }
            y += 42.;
        }
        if self.lib.rotatable_prop(self.brush)
            && let Some(cell) = self.selected.and_then(|p| {
                self.state.project.maps[self.state.map]
                    .layer(self.camera.level)
                    .get(&p)
            })
            && cell.object == Some(self.brush)
        {
            let r = rect(x, y + 3., w, 36.);
            let button = 54.;
            for (left, d, label, hint) in [
                (x, -2, "‹ 90°", "Rotate this prop 90° counterclockwise"),
                (x + w - button, 2, "90° ›", "Rotate this prop 90° clockwise"),
            ] {
                let area = rect(left, r.y, button, r.h);
                ui.c.button(area, false, area.has(ui.mouse));
                ui.c.label(label, area, 17., TEXT);
                ui.hit(area, Action::Direction(direction::Edit::Face(d)), hint);
            }
            ui.c.label(
                direction::COMPASS[cell.heading as usize],
                rect(x + button, r.y, w - 2. * button, r.h),
                17.,
                GOLD,
            );
            y += 45.;
        }
        if self.lib.is_light(self.brush) && target.is_none() {
            ui.section(
                rect(p.x + 7., y, p.w - 14., 43.),
                "Light",
                self.light_panel,
                Action::LightPanel,
            );
            y += 51.;
            if self.light_panel {
                for (name, action, t, value) in [
                    (
                        "Radius",
                        Action::Radius,
                        (self.light.radius - 1.) / 9.,
                        format!("{:.1}", self.light.radius),
                    ),
                    (
                        "Intensity",
                        Action::Intensity,
                        self.light.intensity / 2.,
                        format!("{:.2}", self.light.intensity),
                    ),
                ] {
                    let slider = rect(x + 83., y, w - 139., 38.);
                    ui.c.text(name, rect(x, y, 79., 38.), 18., Face::Body, TEXT, false);
                    let rail = rect(slider.x, y + 17., slider.w, 4.);
                    ui.c.fill(rail.inset(-2.), INK);
                    ui.c.fill(rail, EDGE);
                    ui.c.fill(rect(rail.x, rail.y, rail.w * t, rail.h), rgb(0xda8346));
                    ui.c.jewel(
                        slider.x + slider.w * t,
                        slider.cy(),
                        if slider.has(self.mouse) { 23. } else { 19. },
                    );
                    let number = rect(x + w - 48., y + 3., 48., 31.);
                    ui.numeric_value(
                        number,
                        if action == Action::Radius {
                            Number::LightRadius
                        } else {
                            Number::LightIntensity
                        },
                        &value,
                        &self.number,
                    );
                    ui.hit(slider, action, name);
                    y += 41.;
                }
                let [r, g, b] = TINTS[self.light.tint];
                let swatch = rect(x + 3., y + 5., 37., 32.);
                ui.c.fill(swatch, [r, g, b, 1.]);
                ui.c.edge(swatch, 2., INK);
                ui.hit(swatch, Action::Tint, "Change light color");
                let check = rect(x + 65., y + 9., 24., 24.);
                ui.c.fill(check, INK);
                ui.c.edge(check, 1., EDGE);
                if self.light.flicker {
                    for i in 0..14 {
                        let d = if i < 5 { i } else { 10 - i };
                        ui.c.fill(
                            rect(check.x + 4. + i as f32, check.y + 10. + d as f32, 3., 3.),
                            GOLD,
                        );
                    }
                }
                ui.c.text(
                    "Flicker",
                    rect(check.right() + 12., y, w - 110., 42.),
                    20.,
                    Face::Body,
                    TEXT,
                    false,
                );
                ui.hit(
                    rect(check.x, y, 135., 42.),
                    Action::Flicker,
                    "Toggle flicker",
                );
                y += 57.;
            }
        } else if let Some(cell) = self.selected.and_then(|point| {
            self.state.project.maps[self.state.map]
                .layer(self.camera.level)
                .get(&point)
        }) && cell.gate.is_none()
        {
            ui.section(
                rect(p.x + 7., y, p.w - 14., 32.),
                "Behavior",
                !self.art_panel,
                Action::ArtPanel,
            );
            y += 37.;
            if !self.art_panel {
                use super::events::{Command as E, Layer};
                for (i, (layer, name)) in [
                    (Layer::Object, "Object"),
                    (Layer::Tile, "Tile"),
                    (Layer::Ground, "Ground"),
                ]
                .into_iter()
                .enumerate()
                {
                    if layer == Layer::Object && cell.object.is_none() {
                        continue;
                    }
                    let r = rect(x + i as f32 * w / 3., y, w / 3. - 2., 32.);
                    let active = self.events.layer == layer;
                    ui.c.button(r, active, r.has(ui.mouse));
                    ui.c.label(name, r, 14., if active { INK } else { TEXT });
                    ui.hit(
                        r,
                        Action::Event(E::Layer(layer)),
                        match layer {
                            Layer::Object => "Object events move with this actor, item or prop",
                            Layer::Tile => "Tile events stay at this square when its object moves",
                            Layer::Ground => "Ground events belong to the painted floor",
                        },
                    );
                }
                y += 36.;
                if self.events.layer == Layer::Object {
                    let prompt = cell
                        .binding
                        .and_then(|b| self.state.project.rules.behaviors.get(&b.behavior))
                        .map_or("None", |event| event.prompt.as_str());
                    ui.button(rect(x, y, 36., 39.), Action::Behavior(-1), "‹", false);
                    ui.c.label(prompt, rect(x + 38., y, w - 76., 39.), 16., TEXT);
                    ui.button(
                        rect(x + w - 36., y, 36., 39.),
                        Action::Behavior(1),
                        "›",
                        false,
                    );
                    y += 46.;
                }
                let bottom = p.bottom() - 62.;
                ui.events(
                    rect(x, y, w, bottom - y),
                    &mut self.events,
                    &self.state.project,
                    target,
                    &self.rule_text,
                );
                y = bottom;
            }
        } else {
            ui.c.text(&b.group, rect(x, y, w, 39.), 19., Face::Body, MUTED, false);
            y += 40.;
            ui.c.text(
                &format!("#{}   {}", self.brush, b.id),
                rect(x, y, w, 28.),
                16.,
                Face::Body,
                TEXT,
                false,
            );
            y += 42.;
        }
        ui.c.fill(rect(x, y, w, 1.5), EDGE);
        y += 9.;
        ui.section(
            rect(p.x + 7., y, p.w - 14., 42.),
            "Artwork",
            self.art_panel,
            Action::ArtPanel,
        );
        if !self.art_panel {
            return;
        }
        y += 49.;
        let directional = direction::actor(b);
        let views = self.lib.views(self.brush);
        if directional {
            use direction::Edit::*;
            let width = (w + 3.) / 3.;
            for (i, (count, name)) in [(1, "Single"), (4, "4 views"), (8, "8 views")]
                .into_iter()
                .enumerate()
            {
                let a = rect(x + i as f32 * width, y, width - 3., 31.);
                ui.c.button(a, count == views, a.has(ui.mouse));
                ui.c.label(name, a, 14., if count == views { INK } else { TEXT });
                ui.hit(
                    a,
                    Action::Direction(Views(count)),
                    "Directions for this brush on all maps",
                )
            }
            y += 36.;
            if views > 1 {
                let mut arrows = |label: &str, cmd: fn(i8) -> direction::Edit| {
                    ui.button(rect(x, y, 32., 30.), Action::Direction(cmd(-1)), "‹", false);
                    ui.c.label(label, rect(x + 33., y, w - 66., 30.), 16., TEXT);
                    ui.button(
                        rect(x + w - 32., y, 32., 30.),
                        Action::Direction(cmd(1)),
                        "›",
                        false,
                    );
                    y += 34.;
                };
                if let Some(c) = self
                    .selected
                    .and_then(|p| {
                        self.state.project.maps[self.state.map]
                            .layer(self.camera.level)
                            .get(&p)
                    })
                    .filter(|c| c.object == Some(self.brush))
                {
                    arrows(
                        &format!("Faces {}", direction::COMPASS[c.heading as usize]),
                        Face,
                    );
                }
                arrows(direction::ROWS[view_row as usize], Turn);
            }
        }
        let clips = self.lib.clips(self.brush);
        let clip = clips.get(self.clip).copied();
        if clip.is_some() {
            let cw = w / clips.len() as f32;
            for (i, choice) in clips.iter().enumerate() {
                let a = rect(x + i as f32 * cw, y, cw - 2., 32.);
                ui.c.button(a, i == self.clip, a.has(self.mouse));
                ui.c.label(
                    choice.name,
                    a,
                    if cw < 50. { 13. } else { 15. },
                    if i == self.clip { INK } else { TEXT },
                );
                ui.hit(
                    a,
                    Action::Clip(i),
                    &format!("Preview {} · {} ms per frame", choice.name, choice.ms),
                );
            }
            y += 42.;
        }
        let n = clip.map_or(b.frames.len(), |c| c.frames.len());
        let preview_h = (p.bottom() - y - if directional { 226. } else { 198. })
            .min(w)
            .max(50.);
        let preview = rect(x + 6., y, w - 12., preview_h);
        ui.c.clip = preview;
        for i in 0..(preview.w / 12.).ceil() as i32 {
            for j in 0..(preview.h / 12.).ceil() as i32 {
                ui.c.fill(
                    rect(preview.x + i as f32 * 12., y + j as f32 * 12., 12., 12.),
                    if (i + j) % 2 == 0 {
                        rgb(0x111820)
                    } else {
                        rgb(0x1b252f)
                    },
                );
            }
        }
        let fitting = self
            .turn
            .hand
            .and(self.turn.fitting)
            .and_then(|id| self.lib.costume(&self.state.project.rules, id, None));
        let uv = ui.c.poses.actor_uv(
            &self.lib,
            ui.c.mapping.as_ref(),
            self.brush,
            self.frame,
            view_row,
            fitting,
        );
        ui.c.sprite(preview.inset(9.).fit(uv.w, uv.h), uv, WHITE);
        ui.c.edge(preview, 1., EDGE);
        ui.c.clip = ui.c.screen;
        if directional && let Some(hand) = self.turn.hand {
            let area = preview.inset(9.).fit(uv.w, uv.h);
            let grips = self.lib.grips(self.brush, self.frame, view_row);
            for i in [1 - hand, hand] {
                let grip = grips[i];
                let px = area.x + (grip.pixel.0 as f32 + 0.5) * area.w / 32.;
                let py = area.y + (grip.pixel.1 as f32 + 0.5) * area.h / 64.;
                let color = if i == hand { GOLD } else { rgb(0x7ec4c1) };
                let (s, c) = (grip.degrees as f32).to_radians().sin_cos();
                for j in 4..15 {
                    ui.c.fill(
                        rect(px + s * j as f32 - 1., py - c * j as f32 - 1., 2., 2.),
                        color,
                    );
                }
                ui.c.edge(rect(px - 4., py - 4., 8., 8.), 2., color);
            }
            ui.hit(
                area,
                Action::Direction(direction::Edit::Position),
                "Click to set the selected hand’s grip",
            );
        } else if b.frame_ms.is_some() || clip.is_some() {
            ui.hit(preview, Action::Cycle, "Toggle animation preview");
        }
        y += preview_h + 15.;
        let offset = if clip.is_some() {
            0
        } else {
            self.frame / 4 * 4
        };
        let count = (n - offset).min(4);
        let step = if n > 4 { (w - 54.) / 4. } else { w / 4. };
        if n > 4 {
            ui.button(
                rect(x, y + 7., 24., step - 8.),
                Action::Frames(-1),
                "‹",
                false,
            );
            ui.button(
                rect(x + w - 24., y + 7., 24., step - 8.),
                Action::Frames((offset + 4 - self.frame) as i32),
                "›",
                false,
            );
        }
        let left = x + (w - step * count as f32) / 2.;
        for j in 0..count {
            let i = clip.map_or(offset + j, |c| c.frames[j]);
            let a = rect(left + j as f32 * step + 3., y, step - 6., step);
            let hint = if !self.lib.classic {
                format!("Frame {} · {} × {} px", i + 1, uv.w, uv.h)
            } else {
                let [col, row, _, _] = b.frames[i];
                format!("Frame {}   R{}C{}", i + 1, row + 1, col + 1)
            };
            let part = ui.c.poses.actor_uv(
                &self.lib,
                ui.c.mapping.as_ref(),
                self.brush,
                i,
                view_row,
                fitting,
            );
            ui.artwork(a, part, i == self.frame, Action::Frame(i), &hint);
        }
        y += step + 10.;
        if directional {
            use direction::Edit::*;
            let cw = (w + 3.) / 3.;
            for (i, (cmd, label, on)) in [
                (Frame, "Frame", !self.turn.sheet && self.turn.hand.is_none()),
                (Sheet, "Sheet", self.turn.sheet),
                (Hands, "Grips", self.turn.hand.is_some()),
            ]
            .into_iter()
            .enumerate()
            {
                ui.button(
                    rect(x + cw * i as f32, y, cw - 3., 31.),
                    Action::Direction(cmd),
                    label,
                    on,
                );
            }
            y += 36.;
            if let Some(hand) = self.turn.hand {
                let anchors = self.lib.grips(self.brush, self.frame, view_row);
                let grip = anchors[hand];
                for (i, (cmd, label, on)) in [
                    (Hand(0), "Main", hand == 0),
                    (Hand(1), "Off", hand == 1),
                    (Depth, if grip.behind { "Behind" } else { "Front" }, false),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.button(
                        rect(x + cw * i as f32, y, cw - 3., 31.),
                        Action::Direction(cmd),
                        label,
                        on,
                    )
                }
                y += 35.;
                ui.button(
                    rect(x, y, 30., 31.),
                    Action::Direction(Angle(-15)),
                    "‹",
                    false,
                );
                ui.c.label(
                    &format!("{}°", grip.degrees),
                    rect(x + 31., y, w - cw - 64., 31.),
                    15.,
                    TEXT,
                );
                ui.button(
                    rect(x + w - cw - 32., y, 30., 31.),
                    Action::Direction(Angle(15)),
                    "›",
                    false,
                );
                ui.button(
                    rect(x + w - cw + 3., y, cw - 3., 31.),
                    Action::Direction(Reset),
                    "Reset",
                    false,
                );
                return;
            }
        }
        for (i, (cmd, shape, name)) in [
            (Command::Copy, COPY, "Copy"),
            (Command::Paste, PASTE, "Paste"),
        ]
        .into_iter()
        .enumerate()
        {
            let a = rect(x + i as f32 * (w / 2. + 5.), y, w / 2. - 5., 44.);
            ui.c.button(a, false, a.has(self.mouse));
            ui.icon(
                rect(a.x + 5., a.y + 3., 34., 38.),
                Action::Host(cmd),
                shape,
                name,
                false,
                true,
            );
            ui.c.text(
                name,
                rect(a.x + 39., a.y, a.w - 44., a.h),
                16.,
                Face::Body,
                TEXT,
                true,
            );
            ui.hit(
                a,
                Action::Host(cmd),
                &if directional && self.turn.sheet {
                    format!("{name} all frames and directions")
                } else {
                    format!("{name} frame {}", self.frame + 1)
                },
            );
        }
        ui.c.label(
            &if directional && self.turn.sheet {
                format!(
                    "{} × {} px · {} rows",
                    uv.w * b.frames.len() as f32,
                    uv.h * views as f32,
                    views
                )
            } else {
                format!("{} × {} px", uv.w, uv.h)
            },
            rect(
                x,
                y + 47.,
                if directional && !self.turn.sheet {
                    w - 92.
                } else {
                    w
                },
                32.,
            ),
            16.,
            TEXT,
        );
        if directional && !self.turn.sheet {
            ui.button(
                rect(x + w - 91., y + 47., 91., 30.),
                Action::Direction(direction::Edit::Reset),
                "Reset pose",
                false,
            );
        }
    }
}

impl Editor {
    // Capture the outgoing 3D view once. HUD, inspector, minimap and inputs
    // stay live, even while the world is fading through a solid color.
    fn prepare_entry(&mut self, size: [u32; 2], scale: f32, area: Rect, now: u64) {
        let Some(entry) = &mut self.entry else { return };
        if entry.timeline.sample(now).finished {
            self.clear_entry();
            return;
        }
        if entry.captured {
            return;
        }
        let s = &entry.source;
        let asset = if let Some(d) = self.draft.as_ref()
            && self
                .playing
                .as_ref()
                .is_some_and(|session| session.editor.map == s.map)
        {
            d.book.current()
        } else {
            self.state.project.styles.get(s.style)
        };
        let mut source = Box::new(Canvas::new());
        source.begin(size, scale);
        source.minute = self.canvas.minute;
        self.lib.sync_palette(&mut source, &asset.colors);
        if source.mapped_pixels.is_some() {
            self.canvas.mapping = None;
        }
        let view = View {
            lib: &self.lib,
            rules: &self.state.project.rules,
            angle: self.state.project.perspective_for(s.map),
            zoom: self
                .playing
                .as_ref()
                .map_or(self.view_zoom, |session| session.view_zoom),
            map: &self.state.project.maps[s.map],
            camera: s.camera,
            time: now as f32 / 1000.,
            opened: &s.opened,
            preview: None,
        };
        view.scene(&mut source, area, None, asset);
        self.canvas.capture = Some(source);
        entry.captured = true;
    }
}
fn overlay(canvas: &mut Canvas, r: Rect, entry: Option<&Entry>, now: u64) {
    let Some(entry) = entry else { return };
    let sample = entry.timeline.sample(now);
    if sample.mix < 1. {
        let tint = [1., 1., 1., 1. - sample.mix];
        let screen = canvas.screen;
        let uv = rect(
            r.x / screen.w,
            r.y / screen.h,
            r.w / screen.w,
            r.h / screen.h,
        );
        canvas.quad(r, uv, tint, tint, 20);
    }
    if sample.cover > 0. {
        let mut tint = rgb(entry.timeline.transition.color);
        tint[3] = sample.cover;
        canvas.fill(r, tint);
    }
}
