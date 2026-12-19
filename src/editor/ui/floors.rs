use super::*;
use FloorAction::*;

impl Panel<'_> {
    pub(super) fn floor_switch(
        &mut self,
        world: Rect,
        map: &Map,
        level: Level,
        on: bool,
        sculpt: bool,
    ) {
        let y = world.y + 13.;
        // Pack only the available storey arrows. Terrain sits beside Ground.
        let next = map.has_level(level + 1);
        let prev = map.has_level(level - 1);
        let x = world.right() - 14. - 110. - if next { 39. } else { 0. };
        if map.visual.outdoors && level == 0 {
            self.button(
                rect(x - 110. - if prev { 39. } else { 0. }, y, 104., 37.),
                Action::Terrain,
                "Terrain",
                sculpt,
            );
        }
        let label = if map.storeys.is_empty() {
            "Floors".to_string()
        } else if level == 0 {
            "Ground".to_string()
        } else {
            format!("Floor {level:+}")
        };
        self.button(rect(x, y, 110., 37.), Action::Floor(Toggle), &label, on);
        for (dir, dx, label) in [(-1, -39., "‹"), (1, 114., "›")] {
            let next = level + dir;
            if map.has_level(next) {
                self.button(
                    rect(x + dx, y, 35., 37.),
                    Action::Floor(Switch(next)),
                    label,
                    false,
                );
            }
        }
    }
}
impl Editor {
    pub(super) fn floor_inspector(&mut self, r: Rect) {
        let map = &self.state.project.maps[self.state.map];
        let level = self.camera.level;
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(r);
        let x = r.x + 12.;
        let w = r.w - 24.;
        let row = |y, h| rect(x, r.y + y, w, h);
        let half = |y, col| rect(x + (w + 4.) * 0.5 * col, r.y + y, (w - 4.) / 2., 34.);
        ui.c.text("Floors", row(4., 40.), 22., Face::Title, TEXT, false);
        ui.button(
            rect(x + w - 62., r.y + 8., 62., 32.),
            Action::Floor(Toggle),
            "Done",
            false,
        );
        for (dir, i, name) in [(-1, 0., "Below"), (1, 1., "Above")] {
            let to = level + dir;
            if map.has_level(to) {
                ui.button(
                    half(50., i),
                    Action::Floor(Switch(to)),
                    &if to == 0 {
                        "Ground".to_string()
                    } else {
                        format!("Floor {to:+}")
                    },
                    false,
                );
            } else if to.unsigned_abs() <= LIMIT as u16 {
                ui.button(
                    half(50., i),
                    Action::Floor(Add(to)),
                    &format!("+ {name}"),
                    false,
                );
            }
        }
        let title = |ui: &mut Panel<'_>, y, label: &str| {
            ui.c.text(label, row(y, 26.), 16., Face::Body, GOLD, false)
        };
        let pair = |ui: &mut Panel<'_>, y, pair: [Build; 2]| {
            for (i, brush) in pair.into_iter().enumerate() {
                ui.button(
                    half(y, i as f32),
                    Action::Floor(Paint(brush)),
                    brush.name(),
                    self.tool == Tool::Build(brush),
                );
            }
        };
        use building::{Detail, FloorPage};
        let active = self.floor_page;
        let third = (w + 4.) / 3.;
        for (i, (name, page)) in [
            ("Height", FloorPage::Floors),
            ("Edges", FloorPage::Edges),
            ("Building", FloorPage::Building),
        ]
        .into_iter()
        .enumerate()
        {
            ui.button(
                rect(x + i as f32 * third, r.y + 91., third - 4., 33.),
                Action::Floor(Page(page)),
                name,
                page == active,
            );
        }
        let compass = |ui: &mut Panel<'_>, y| {
            for (i, label) in ["N", "E", "S", "W"].into_iter().enumerate() {
                let step = (w + 4.) / 4.;
                ui.button(
                    rect(x + i as f32 * step, r.y + y, step - 4., 34.),
                    Action::Floor(Direction(i as u8)),
                    label,
                    self.direction == i as u8,
                );
            }
        };
        if active == FloorPage::Edges {
            title(&mut ui, 134., "Paint a surface as");
            pair(&mut ui, 163., [Build::Wall, Build::Paving]);
            let material = self.lib.brush(self.brush);
            if material.group == "Surfaces" {
                let a = row(205., 36.);
                ui.c.world_sprite(rect(a.x, a.y, 36., 36.), self.lib.uv(self.brush, 0), WHITE);
                ui.c.label(
                    &material.name,
                    rect(a.x + 40., a.y, w - 40., 36.),
                    17.,
                    TEXT,
                );
            } else {
                ui.c.label("Pick from Surfaces", row(205., 36.), 16., MUTED);
            }
            title(&mut ui, 255., "Side of the selection");
            compass(&mut ui, 285.);
            pair(
                &mut ui,
                330.,
                [Build::Edge(Boundary::Auto), Build::Edge(Boundary::Open)],
            );
            pair(
                &mut ui,
                370.,
                [Build::Edge(Boundary::Rail), Build::Edge(Boundary::Fence)],
            );
            let low = Build::Edge(Boundary::LowWall);
            ui.button(
                row(410., 35.),
                Action::Floor(Paint(low)),
                low.name(),
                self.tool == Tool::Build(low),
            );
            let hints = match self.tool {
                Tool::Build(Build::Wall | Build::Paving) => [
                    "Choose a surface at left.",
                    "Drag a rectangle in Plan.",
                    "Walls skip occupied cells.",
                ],
                Tool::Build(Build::Edge(Boundary::Open)) => [
                    "Remove the barrier.",
                    "Drops still block travel.",
                    "Teal marks an open edge.",
                ],
                Tool::Build(Build::Edge(Boundary::Auto)) => [
                    "Restore automatic rails",
                    "along exposed drops.",
                    "Drag on the chosen side.",
                ],
                _ => [
                    "Drag in Plan to mark",
                    "one side of a rectangle.",
                    "Barriers stop movement.",
                ],
            };
            for (i, line) in hints.iter().enumerate() {
                ui.c.label(line, row(466. + i as f32 * 24., 24.), 16., MUTED);
            }
            return;
        }
        if active == FloorPage::Building {
            let door = self
                .selected
                .and_then(|p| map.layer(level).get(&p))
                .filter(|c| c.object.is_some_and(|id| self.lib.is_door(id)));
            let Some(c) = door else {
                title(&mut ui, 143., "Select a door in Plan");
                for (i, t) in [
                    "For a timber building,",
                    "paint a solid rectangle",
                    "of Timber Frame walls.",
                    "Center a door on its front",
                    "and link it in Map.",
                ]
                .iter()
                .enumerate()
                {
                    ui.c.label(t, row(192. + i as f32 * 25., 24.), 16., TEXT);
                }
                return;
            };
            let f = c.facade;
            let mut field = |i, key, label: &str, value: &str| {
                let y = 132. + i as f32 * 69.;
                title(&mut ui, y, label);
                ui.c.label(value, rect(x + 42., r.y + y + 26., w - 84., 35.), 17., TEXT);
                for d in [-1, 1] {
                    ui.button(
                        rect(if d < 0 { x } else { x + w - 37. }, r.y + y + 26., 37., 35.),
                        Action::Floor(Appearance(key, d)),
                        if d < 0 { "‹" } else { "›" },
                        false,
                    );
                }
            };
            field(
                0,
                Detail::Entrance,
                "Entrance",
                &format!("{:?}", f.entrance),
            );
            field(
                1,
                Detail::Facing,
                "Front faces",
                f.facing
                    .map_or("Auto", |i| ["North", "East", "South", "West"][i as usize]),
            );
            field(2, Detail::Roof, "Timber roof", &format!("{:?}", f.roof));
            if f.roof == Roof::Gable {
                field(
                    3,
                    Detail::Height,
                    "Roof height offset",
                    &format!("{:+.2}", f32::from(f.rise) * 0.25),
                );
            }
            field(4, Detail::Windows, "Windows", &format!("{:?}", f.windows));
            field(5, Detail::Sign, "Inn sign", &format!("{:?}", f.sign));
            ui.c.label("Roof, windows and sign", row(553., 22.), 15., MUTED);
            ui.c.label("need a solid footprint.", row(575., 22.), 15., MUTED);
            return;
        }
        title(&mut ui, 130., "Floor elevation");
        pair(&mut ui, 155., [Build::Lower, Build::Raise]);
        title(&mut ui, 192., "Ceiling height");
        pair(&mut ui, 217., [Build::CeilingDown, Build::CeilingUp]);
        pair(&mut ui, 254., [Build::Hall, Build::Reset]);
        title(&mut ui, 292., "Floor and opening");
        pair(&mut ui, 319., [Build::Deck, Build::Opening]);
        title(&mut ui, 360., "Ascent direction");
        compass(&mut ui, 390.);
        pair(&mut ui, 430., [Build::Stairs, Build::Ramp]);
        let tips = match self.tool {
            Tool::Build(t) if t.flight() => [
                "Click the foot in Plan.",
                "Four tiles rise one floor.",
                "Clears the floor above.",
            ],
            Tool::Build(Build::Opening) => [
                "Drag to remove empty tiles.",
                "For a balcony, raise the",
                "ceiling below the opening.",
            ],
            Tool::Build(Build::Deck) => [
                "Drag to lay timber tiles.",
                "Use on an upper floor",
                "to build a bridge.",
            ],
            Tool::Build(_) => [
                "Drag over tiles in Plan.",
                "Height changes in steps",
                "of a quarter tile.",
            ],
            Tool::Room => [
                "Drag in Plan to add a room.",
                "Dim tiles show the",
                "neighboring floor.",
            ],
            _ => [
                "Choose a brush above.",
                "Use Plan to build and",
                "Plan + 3D to walk.",
            ],
        };
        for (i, tip) in tips.into_iter().enumerate() {
            ui.c.label(tip, row(477. + i as f32 * 22., 22.), 15., MUTED);
        }
        ui.c.fill(row(550., 1.), EDGE);
        let point = if self.plan.area.has(self.mouse) {
            self.plan.at(self.mouse)
        } else {
            self.selected.unwrap_or(self.camera.point())
        };
        if let Some(c) = map.layer(level).get(&point) {
            let floor = map.floor_at(level, point, *c, 0., 0.);
            let cap = map.cap(level, point, *c);
            let top = if cap.is_finite() {
                format!("{:.2}", cap - floor)
            } else {
                "Open".into()
            };
            ui.c.label(
                &format!("Elevation  {floor:+.2}"),
                row(554., 24.),
                16.,
                TEXT,
            );
            ui.c.label(&format!("Headroom  {top}"), row(578., 24.), 16., TEXT);
        }
    }
}
