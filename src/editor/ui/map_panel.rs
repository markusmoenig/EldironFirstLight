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

        use travel::Page;
        let page = self.map_page;
        let nav = |page| Action::MapSettings(MapAction::Page(page));
        if page == Page::Main {
            ui.button(
                rect(x, p.y + 7., w - 153., 32.),
                nav(Page::Perspective),
                "View…",
                false,
            );
        } else {
            ui.c.text("Map", row(3., 40.), 22., Face::Title, TEXT, false);
        }
        ui.button(
            rect(x + w - 151., p.y + 7., 84., 32.),
            nav(if page == Page::Main {
                Page::Manage
            } else {
                Page::Main
            }),
            if page == Page::Main { "Manage" } else { "Back" },
            false,
        );
        ui.button(
            rect(x + w - 62., p.y + 7., 62., 32.),
            Action::MapSettings(Toggle),
            "Done",
            false,
        );
        let mut name = row(46., 34.);
        if page == Page::Main && !visual.outdoors {
            name.w -= 94.;
            ui.button(
                rect(name.right() + 4., name.y, 90., name.h),
                nav(Page::Ceilings),
                "Ceilings…",
                false,
            );
        }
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
        let cell = |i: f32, y| rect(x + i * (half + 4.), p.y + y, half, 35.);
        let settings = Action::MapSettings;
        if page == Page::Perspective {
            let project = &self.state.project;
            title(&mut ui, 98., "Project perspective");
            for (i, mode) in Perspective::ALL.into_iter().enumerate() {
                ui.button(
                    row(130. + i as f32 * 40., 36.),
                    settings(MapAction::ProjectView(mode)),
                    mode.label(),
                    project.perspective == mode,
                );
            }
            ui.c.fill(row(255., 1.), EDGE);
            title(&mut ui, 266., "This map");
            for (i, mode) in std::iter::once(None)
                .chain(Perspective::ALL.map(Some))
                .enumerate()
            {
                ui.button(
                    row(298. + i as f32 * 40., 36.),
                    settings(MapAction::MapView(mode)),
                    mode.map_or("Inherit", Perspective::label),
                    map.perspective == mode,
                );
            }
            let active = project.perspective_for(self.state.map);
            ui.c.label(
                &format!("Play uses {}", active.label()),
                row(465., 28.),
                16.,
                GOLD,
            );
            if active.orthographic() {
                for (i, s) in [
                    "The arrow shows facing.",
                    "Drag or A/D to turn.",
                    "Scroll or pinch to zoom.",
                ]
                .into_iter()
                .enumerate()
                {
                    ui.c.label(s, row(505. + i as f32 * 26., 26.), 16., MUTED);
                }
            }
            return;
        }
        if page == Page::Ceilings {
            ui.ceiling_panel(
                rect(x, p.y + 94., w, p.h - 94.),
                &self.lib,
                map.ceiling,
                &self.ceiling_brush,
                self.tool,
                true,
            );
            return;
        }
        if page == Page::Manage || page == Page::ConfirmDelete {
            let n = self.state.project.maps.len();
            let i = self.state.map;
            title(&mut ui, 93., &format!("Map {} of {}", i + 1, n));
            if i > 0 {
                ui.button(
                    cell(0., 126.),
                    settings(MapAction::Order(-1)),
                    "Move left",
                    false,
                );
            }
            if i + 1 < n {
                ui.button(
                    cell(1., 126.),
                    settings(MapAction::Order(1)),
                    "Move right",
                    false,
                );
            }
            ui.c.label("First map opens on load", row(170., 28.), 16., MUTED);
            ui.button(row(211., 36.), Action::Add, "Add empty map", false);
            ui.button(
                row(254., 36.),
                Action::Host(Command::Blank),
                "New blank project",
                false,
            );
            if map.cells.is_empty() && map.storeys.is_empty() && map.terrain.is_empty() {
                title(&mut ui, 313., "Starter landscape");
                ui.button(
                    row(345., 36.),
                    settings(MapAction::Valley),
                    "Build Overland valley",
                    false,
                );
                ui.c.label("Includes three local doors", row(388., 26.), 16., MUTED);
            } else {
                ui.c.label("Add an empty map to", row(328., 25.), 16., MUTED);
                ui.c.label("build the starter valley.", row(353., 25.), 16., MUTED);
            }
            if n > 1 {
                if page == Page::ConfirmDelete {
                    title(&mut ui, 437., "Delete this map?");
                    ui.button(cell(0., 474.), nav(Page::Manage), "Cancel", false);
                    ui.button(cell(1., 474.), settings(MapAction::Delete), "Delete", true);
                } else {
                    ui.button(
                        row(474., 36.),
                        nav(Page::ConfirmDelete),
                        "Delete map…",
                        false,
                    );
                }
            }
            return;
        }
        let door = self
            .selected
            .and_then(|p| map.layer(self.camera.level).get(&p))
            .filter(|c| c.object.is_some_and(|id| self.lib.is_door(id)));
        if page == Page::Landing {
            let Some(g) = door.and_then(|c| c.gate) else {
                title(&mut ui, 100., "Select a linked door");
                return;
            };
            let dest = &self.state.project.maps[self.state.project.index(g.map).unwrap()];
            let a = g.arrival.unwrap_or(dest.arrival);
            title(&mut ui, 93., "Door landing");
            ui.c.label(&dest.name, row(124., 34.), 19., TEXT);
            for (i, name) in [
                format!("X   {}", a.point[0]),
                format!("Z   {}", a.point[1]),
                format!("Floor  {:+}", a.level),
                ["North", "East", "South", "West"][a.facing as usize].to_owned(),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 172. + i as f32 * 43.;
                if i < 2 {
                    ui.number(
                        rect(x + 42., p.y + y, w - 84., 36.),
                        Number::Coordinate(i),
                        &name,
                        &self.number,
                    );
                } else {
                    ui.c.label(&name, row(y, 36.), 17., TEXT);
                }
                for d in [-1, 1] {
                    ui.button(
                        rect(if d < 0 { x } else { x + w - 38. }, p.y + y, 38., 36.),
                        settings(MapAction::Landing(i, d)),
                        if d < 0 { "‹" } else { "›" },
                        false,
                    );
                }
            }
            ui.button(
                row(365., 36.),
                settings(MapAction::DefaultArrival),
                "Use map arrival",
                g.arrival.is_none(),
            );
            if self.landing_mark.is_some_and(|(id, _)| id == g.map) {
                ui.button(
                    row(409., 36.),
                    settings(MapAction::UseMark),
                    "Use marked landing",
                    false,
                );
            } else {
                ui.c.label("Mark a camera position", row(412., 25.), 16., MUTED);
                ui.c.label("on the destination map.", row(437., 25.), 16., MUTED);
            }
            let target = dest.layer(a.level).get(&a.point);
            let warning = if target.is_none_or(|c| {
                c.wall.is_some()
                    || c.gate.is_some()
                    || c.field == Some(crate::rpg_rules::encounter::Magic::Barrier)
                    || self.lib.tile_blocked(&self.state.project, c)
                    || c.object.is_some_and(|id| self.lib.is_door(id))
            }) || !dest.ground(a.level, a.point).walkable()
                || dest.too_deep(a.level, a.point)
            {
                "Check blocked landing"
            } else if g.arrival.is_some() {
                "Custom landing"
            } else {
                "Map arrival"
            };
            ui.c.label(warning, row(492., 28.), 16., GOLD);
            return;
        }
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
        ui.c.fill(row(343., 1.), EDGE);
        ui.map_cycle(
            row(349., 34.),
            &format!("World · {}", book.current().name),
            ProjectStyle,
        );

        let speed = if clock.ms_per_minute == 0 {
            "Clock paused".into()
        } else {
            format!("1 min every {} s", clock.ms_per_minute as f32 / 1000.)
        };
        ui.button(row(391., 34.), Action::MapSettings(Rate), &speed, false);
        ui.c.fill(row(438., 1.), EDGE);
        if let Some(c) = door {
            title(&mut ui, 448., "Selected door leads to");
            let project = &self.state.project;
            let target = c
                .gate
                .and_then(|g| project.index(g.map))
                .map_or("Local door", |i| project.maps[i].name.as_str());
            ui.map_cycle(row(482., 34.), target, Link);
            if let Some(g) = c.gate {
                ui.button(
                    row(524., 35.),
                    settings(MapAction::WalkIn),
                    if g.walk_in {
                        "Walk in or use door"
                    } else {
                        "Use door to enter"
                    },
                    g.walk_in,
                );
                ui.button(
                    row(564., 33.),
                    nav(Page::Landing),
                    if g.arrival.is_some() {
                        "Custom landing…"
                    } else {
                        "Map arrival…"
                    },
                    false,
                );
            }
        } else {
            ui.button(
                row(450., 35.),
                settings(MapAction::SetArrival),
                "Set arrival at camera",
                false,
            );
            ui.button(
                row(493., 35.),
                settings(MapAction::Mark),
                "Mark door landing",
                false,
            );
            ui.c.label("Select a door to link maps", row(545., 30.), 15., MUTED);
        }
    }
}
