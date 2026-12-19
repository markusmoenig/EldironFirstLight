use super::*;
use crate::rpg_visual::TransitionKind::{Blend, Fade, Instant};
use MapAction::{
    Color, Duration, Edit, Kind, Link, Outdoors, ProjectStyle, Rate, Rename, Replay, Style, Toggle,
};

impl Panel<'_> {
    fn map_cycle(&mut self, r: Rect, label: &str, action: fn(i32) -> MapAction) {
        self.button(
            rect(r.x, r.y, 34., r.h),
            Action::MapSettings(action(-1)),
            "‹",
            false,
        );
        self.button(
            rect(r.right() - 34., r.y, 34., r.h),
            Action::MapSettings(action(1)),
            "›",
            false,
        );
        let mid = rect(r.x + 35., r.y, r.w - 70., r.h);
        self.c.label(label, mid, 16., TEXT);
        self.hit(mid, Action::MapSettings(action(1)), label);
    }
    fn map_slider(&mut self, r: Rect, action: MapAction, label: &str, t: f32) {
        let rail = rect(r.x + 6., r.cy() - 2., r.w - 71., 4.);
        self.c.fill(rail.inset(-2.), INK);
        self.c.fill(rail, EDGE);
        self.c
            .fill(rect(rail.x, rail.y, rail.w * t, 4.), rgb(0xda8346));
        self.c.jewel(rail.x + rail.w * t, rail.cy(), 18.);
        self.c
            .label(label, rect(r.right() - 58., r.y, 58., r.h), 16., TEXT);
        self.hit(
            rect(rail.x, r.y, rail.w, r.h),
            Action::MapSettings(action),
            "",
        );
    }
}

impl Editor {
    pub(super) fn map_inspector(&mut self, p: Rect) {
        let map = &self.state.project.maps[self.state.map];
        let visual = map.visual;
        let entry = visual.entry;
        let clock = self.state.project.clock;
        let book = &self.state.project.styles;
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(p);
        let x = p.x + 13.;
        let w = p.w - 26.;
        let row = |y, h| rect(x, p.y + y, w, h);
        let title = |ui: &mut Panel<'_>, y, name: &str| {
            ui.c.text(name, row(y, 27.), 16., Face::Body, GOLD, false)
        };
        ui.c.text("Map", row(3., 40.), 22., Face::Title, TEXT, false);
        ui.button(
            rect(x + w - 62., p.y + 7., 62., 32.),
            Action::MapSettings(Toggle),
            "Done",
            false,
        );
        let name = row(46., 34.);
        ui.c.fill(name, INK);
        ui.c.edge(
            name,
            1.,
            if self.map_name.is_some() || name.has(self.mouse) {
                GOLD
            } else {
                EDGE
            },
        );
        let name_text = self
            .map_name
            .as_ref()
            .map_or_else(|| map.name.clone(), |n| format!("{n}|"));
        ui.c.label(&name_text, name.inset(2.), 17., TEXT);
        ui.hit(name, Action::MapSettings(Rename), "Rename map");
        let half = (w - 4.) / 2.;
        for (i, label) in ["Interior", "Outdoors"].into_iter().enumerate() {
            ui.button(
                rect(x + i as f32 * (half + 4.), p.y + 86., half, 34.),
                Action::MapSettings(Outdoors(i == 1)),
                label,
                visual.outdoors == (i == 1),
            );
        }
        title(&mut ui, 126., "Map style");
        ui.button(
            rect(x + w - 66., p.y + 123., 66., 31.),
            Action::MapSettings(Edit),
            "Edit",
            false,
        );
        ui.map_cycle(
            row(158., 34.),
            visual
                .style
                .map_or("Inherit", |id| book.get(id).name.as_str()),
            Style,
        );
        title(&mut ui, 199., "On entry");
        let step = (w + 3.) / 3.;
        for (i, (kind, label)) in [(Instant, "Instant"), (Fade, "Fade"), (Blend, "Blend")]
            .into_iter()
            .enumerate()
        {
            ui.button(
                rect(x + i as f32 * step, p.y + 228., step - 3., 35.),
                Action::MapSettings(Kind(kind)),
                label,
                kind == entry.kind,
            );
        }
        if entry.kind != Instant {
            ui.map_slider(
                row(266., 33.),
                Duration,
                &format!("{:.1} s", entry.duration_ms as f32 / 1000.),
                (entry.duration_ms as f32 / 100. - 1.).clamp(0., 49.) / 49.,
            );
        }
        let mut replay = row(304., 34.);
        if entry.kind == Fade {
            let step = (w - 91.) / 5.;
            for (i, col) in [0, 0x06090e, 0x29160e, 0x405a70, 0xf9e1ac]
                .into_iter()
                .enumerate()
            {
                let swatch = rect(x + i as f32 * step, replay.y + 3., step - 4., 28.);
                ui.c.fill(swatch, rgb(col));
                ui.c.edge(
                    swatch,
                    if col == entry.color { 2. } else { 1. },
                    if col == entry.color { GOLD } else { EDGE },
                );
                ui.hit(swatch, Action::MapSettings(Color(col)), "Fade color");
            }
            replay.x = x + w - 86.;
            replay.w = 86.;
        }
        ui.button(replay, Action::MapSettings(Replay), "Replay", false);
        ui.c.fill(row(352., 1.), EDGE);
        title(&mut ui, 360., "Project style");
        ui.map_cycle(row(390., 34.), &book.current().name, ProjectStyle);
        title(&mut ui, 445., "World clock speed");
        let speed = if clock.ms_per_minute == 0 {
            "Clock paused".into()
        } else {
            format!("1 min every {} s", clock.ms_per_minute as f32 / 1000.)
        };
        ui.button(row(477., 38.), Action::MapSettings(Rate), &speed, false);
        ui.c.fill(row(535., 1.), EDGE);
        if let Some(c) = self
            .selected
            .and_then(|p| map.layer(self.camera.level).get(&p))
            && c.object.is_some_and(|id| self.lib.is_door(id))
        {
            if let Some(g) = c.gate {
                ui.button(
                    row(543., 34.),
                    Action::MapSettings(MapAction::WalkIn),
                    if g.walk_in {
                        "Walk in or use door"
                    } else {
                        "Use door to enter"
                    },
                    g.walk_in,
                );
            } else {
                title(&mut ui, 547., "Selected door leads to");
            }
            let project = &self.state.project;
            let target = c
                .gate
                .and_then(|g| project.index(g.map))
                .map_or("Local door", |i| project.maps[i].name.as_str());
            ui.map_cycle(row(584., 34.), target, Link);
        } else {
            ui.c.label("Select a door to link maps", row(547., 28.), 15., MUTED);
            ui.button(
                row(584., 34.),
                Action::MapSettings(MapAction::SetArrival),
                "Set arrival at camera",
                false,
            );
        }
    }
}
