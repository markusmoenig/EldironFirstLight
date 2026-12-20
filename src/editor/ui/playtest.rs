use super::super::adventure::Cmd as A;
use super::super::playtest::{Edit as E, PAGE};
use super::*;
use crate::rpg_rules::encounter::Binding;

impl Editor {
    pub(super) fn draw_launch(&mut self, choice: Launch) {
        self.hits.clear();
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        let r = ui.c.screen;
        ui.c.fill(r, [0.01, 0.02, 0.04, 0.60]);
        ui.hit(r, Action::Launch(None), "");
        let panel = rect(r.cx() - 273., r.cy() - 160., 546., 320.);
        ui.panel(panel);
        ui.c.frame(panel);
        let x = panel.x + 26.;
        let y = panel.y + 21.;
        let row = |dy, h| rect(x, y + dy, 494., h);
        let new = choice == Launch::Project;
        ui.c.text(
            if new { "New project" } else { "Start Play" },
            row(0., 42.),
            25.,
            Face::Title,
            GOLD,
            false,
        );
        ui.button(
            rect(panel.right() - 126., y, 99., 38.),
            Action::Launch(None),
            "Cancel",
            false,
        );
        if new {
            for (dy, cmd, title, desc) in [
                (
                    61.,
                    Command::New,
                    "Starter World",
                    "Explore Overland, the tavern and the Crypt.",
                ),
                (
                    171.,
                    Command::Blank,
                    "Blank Project",
                    "Draw your first room with the built-in libraries.",
                ),
            ] {
                let b = row(dy, 94.);
                ui.c.button(b, false, b.has(ui.mouse));
                ui.glyph(
                    &self.lib,
                    if cmd == Command::New {
                        art::OAK_DOOR
                    } else {
                        712
                    },
                    rect(x + 14., b.y + 12., 62., 70.),
                );
                ui.c.text(
                    title,
                    rect(x + 90., b.y + 11., 380., 36.),
                    20.,
                    Face::Title,
                    TEXT,
                    false,
                );
                ui.c.text(
                    desc,
                    rect(x + 90., b.y + 49., 383., 30.),
                    16.,
                    Face::Body,
                    MUTED,
                    false,
                );
                ui.hit(b, Action::Host(cmd), desc);
            }
        } else {
            for (dy, origin, name) in [
                (
                    59.,
                    Origin::Start,
                    format!("From Start   ·   {}", self.state.project.maps[0].name),
                ),
                (
                    170.,
                    Origin::Here,
                    format!(
                        "From Here   ·   {}   ({}, {})",
                        self.state.project.maps[self.state.map].name,
                        self.camera.point()[0],
                        self.camera.point()[1]
                    ),
                ),
            ] {
                ui.c.text(&name, row(dy, 32.), 18., Face::Body, TEXT, false);
                for (i, mode, label) in [
                    (0., PlayMode::Editor, "Play in Editor"),
                    (1., PlayMode::Full, "Full Screen Play"),
                ] {
                    ui.button(
                        rect(x + i * 252., y + dy + 36., 242., 50.),
                        Action::Start(mode, origin),
                        label,
                        origin == Origin::Start && i == 0.,
                    );
                }
            }
        }
    }
}

impl Panel<'_> {
    pub(super) fn play_frame(&mut self, area: Rect) {
        let r = self.c.screen;
        self.panel(rect(0., 0., r.w, area.y));
        self.panel(rect(0., area.bottom(), r.w, r.bottom() - area.bottom()));
        self.panel(rect(0., area.y, area.x, area.h));
        self.panel(rect(area.right(), area.y, area.x, area.h));
        self.c.frame(area);
    }
    pub(super) fn play_tools(
        &mut self,
        area: Rect,
        view: &View<'_>,
        s: &Session,
        target: Option<Binding>,
    ) -> Plan {
        let t = &s.test;
        let width = area.x - 28.;
        let lx = 14.;
        let x = area.right() + 14.;
        let top = area.y + 14.;
        let base = area.bottom() - 14.;
        let action = |e| Action::Test(e);
        let player = view.camera.point();
        let level = view.camera.level;
        let label = format!("Floor {level}    ·    {}, {}", player[0], player[1]);
        self.c.text(
            &label,
            rect(lx, top, width, 30.),
            17.,
            Face::Title,
            GOLD,
            false,
        );
        let side = width.min(area.h - 374.);
        let square = rect(area.x / 2. - side / 2., top + 36., side, side);
        let plan = Plan {
            center: player.map(|n| n as f32),
            tile: side / 13.,
            area: square,
        };
        let selected = t.selected.filter(|(l, _)| *l == level).map(|(_, p)| p);
        view.plan(self.c, plan, selected, Some(self.mouse));
        self.c.clip = self.c.screen;
        self.c.frame(square);
        self.hit(
            square,
            action(E::Plan),
            "Select or paint a tile in the running map",
        );
        let y = square.bottom() + 10.;
        self.button(
            rect(lx, y, width, 36.),
            action(E::Inspect),
            if t.brush.is_some() {
                "Select instead"
            } else {
                "Select on plan"
            },
            t.brush.is_none(),
        );
        let g = &view.lib.groups[t.group];
        for (dy, prev, next, title) in [
            (y + 44., E::Group(-1), E::Group(1), g.name.clone()),
            (
                base - 38.,
                E::Page(-1),
                E::Page(1),
                format!("{} / {}", t.page + 1, g.all.len().div_ceil(PAGE)),
            ),
        ] {
            self.button(rect(lx, dy, 36., 36.), action(prev), "‹", false);
            self.c
                .label(&title, rect(lx + 39., dy, width - 78., 36.), 16., TEXT);
            self.button(
                rect(lx + width - 36., dy, 36., 36.),
                action(next),
                "›",
                false,
            );
        }
        let cell = (width / 4.).min((base - 42. - y - 86.) / 3.);
        for (i, &id) in g.all.iter().skip(t.page * PAGE).take(PAGE).enumerate() {
            let r = rect(
                area.x / 2. - 2. * cell + (i % 4) as f32 * cell,
                y + 86. + (i / 4) as f32 * cell,
                cell,
                cell,
            );
            self.artwork(
                r.inset(2.),
                view.lib.uv(id, 0),
                t.brush == Some(id),
                action(E::Brush(id)),
                &view.lib.brush(id).name,
            );
        }
        let cells = view.map.layer(level);
        let cell = selected.and_then(|p| cells.get(&p));
        let title = cell
            .map(|c| view.lib.brush(c.top()).name.as_str())
            .or_else(|| target.map(|b| view.rules.behaviors[&b.behavior].prompt.as_str()))
            .unwrap_or("Play in Editor");
        self.c.text(
            title,
            rect(x, top, width, 32.),
            19.,
            Face::Title,
            GOLD,
            false,
        );
        if let Some(p) = selected {
            self.button(
                rect(x, top + 41., width, 37.),
                action(E::Follow),
                "Follow player",
                false,
            );
            if let Some(light) = cell.and_then(|c| c.light) {
                let y = top + 92.;
                self.button(rect(x, y, 36., 36.), action(E::Light(-1)), "−", false);
                self.c.label(
                    &format!("Intensity {:.1}", light.intensity),
                    rect(x + 38., y, width - 76., 36.),
                    16.,
                    TEXT,
                );
                self.button(
                    rect(x + width - 36., y, 36., 36.),
                    action(E::Light(1)),
                    "+",
                    false,
                );
            }
            if let Some(b) = cell.and_then(|c| c.binding) {
                let events = &view.rules.behaviors[&b.behavior].events;
                let page = s
                    .adventure
                    .scripts
                    .min(events.len().div_ceil(4).saturating_sub(1));
                for (i, &trigger) in events.keys().skip(page * 4).take(4).enumerate() {
                    self.button(
                        rect(x, top + 140. + i as f32 * 40., width, 36.),
                        Action::Game(A::InspectAt(p, trigger)),
                        &format!("Edit {}", trigger.label()),
                        false,
                    );
                }
                if events.len() > 4 {
                    for (i, d, label) in [(0., -1, "Back"), (1., 1, "More")] {
                        self.button(
                            rect(x + i * width / 2., top + 302., width / 2. - 3., 34.),
                            Action::Game(A::ScriptPage(d)),
                            label,
                            false,
                        );
                    }
                }
            }
        } else if target.is_none() {
            for (i, line) in [
                "Pick a tile on the plan",
                "to inspect a light or event.",
                "Pick a brush to test it.",
            ]
            .iter()
            .enumerate()
            {
                self.c.text(
                    line,
                    rect(x, top + 50. + i as f32 * 24., width, 24.),
                    16.,
                    Face::Body,
                    MUTED,
                    false,
                );
            }
        }
        self.button(
            rect(x, base - 181., width, 38.),
            Action::Game(A::Live),
            "Map events",
            false,
        );
        self.button(
            rect(x, base - 132., width / 2. - 3., 38.),
            action(E::Hour(-1)),
            "−1 hour",
            false,
        );
        self.button(
            rect(x + width / 2. + 3., base - 132., width / 2. - 3., 38.),
            action(E::Hour(1)),
            "+1 hour",
            false,
        );
        self.button(
            rect(x, base - 83., width, 38.),
            action(E::Mode),
            "Full screen",
            false,
        );
        self.c.label(
            "Test edits reset on Stop",
            rect(x, base - 36., width, 32.),
            15.,
            MUTED,
        );
        plan
    }
}
