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
        title(&mut ui, 97., "Floor elevation");
        pair(&mut ui, 126., [Build::Lower, Build::Raise]);
        title(&mut ui, 169., "Ceiling height");
        pair(&mut ui, 198., [Build::CeilingDown, Build::CeilingUp]);
        pair(&mut ui, 238., [Build::Hall, Build::Reset]);
        title(&mut ui, 282., "Floor and opening");
        pair(&mut ui, 311., [Build::Deck, Build::Opening]);
        title(&mut ui, 360., "Ascent direction");
        for (i, label) in ["N", "E", "S", "W"].into_iter().enumerate() {
            let step = (w + 4.) / 4.;
            ui.button(
                rect(x + i as f32 * step, r.y + 390., step - 4., 34.),
                Action::Floor(Direction(i as u8)),
                label,
                self.direction == i as u8,
            );
        }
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
        ui.c.fill(row(555., 1.), EDGE);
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
                row(566., 24.),
                16.,
                TEXT,
            );
            ui.c.label(&format!("Headroom  {top}"), row(591., 24.), 16., TEXT);
        }
    }
}
