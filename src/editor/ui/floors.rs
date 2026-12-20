use super::*;
use FloorAction::*;
use materials::Slot;

impl Panel<'_> {
    fn material_button(
        &mut self,
        r: Rect,
        slot: Slot,
        id: BrushId,
        lib: &Library,
        active: Option<Slot>,
    ) {
        let on = active == Some(slot);
        self.c.fill(r, INK);
        let uv = lib.symbol(id, lib.uv(id, 0));
        let art = rect(r.x + 4., r.y + 4., r.h - 8., r.h - 8.).fit(uv.w, uv.h);
        self.c.world_sprite(art, uv, WHITE);
        self.c.text(
            slot.name(),
            rect(r.x + r.h + 2., r.y, r.w - r.h - 5., r.h),
            16.,
            Face::Body,
            if on { GOLD } else { TEXT },
            false,
        );
        self.c.edge(
            r,
            if on { 2. } else { 1. },
            if on {
                GOLD
            } else if r.has(self.mouse) {
                MUTED
            } else {
                EDGE
            },
        );
        self.hit(
            r,
            Action::Floor(FloorAction::Material(slot)),
            &format!("{}   #{}", lib.brush(id).name, id),
        );
    }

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
        let focused = self.materials.slot;
        let current = self.current_material();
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
        let tab = (w + 4.) / 4.;
        for (i, (name, page)) in [
            ("Height", FloorPage::Floors),
            ("Ceilings", FloorPage::Ceilings),
            ("Edges", FloorPage::Edges),
            ("Building", FloorPage::Building),
        ]
        .into_iter()
        .enumerate()
        {
            ui.button(
                rect(x + i as f32 * tab, r.y + 91., tab - 4., 33.),
                Action::Floor(Page(page)),
                name,
                page == active || page == FloorPage::Building && active == FloorPage::Materials,
            );
        }
        if active == FloorPage::Ceilings {
            ui.ceiling_panel(
                rect(x, r.y + 134., w, r.h - 134.),
                &self.lib,
                self.ceiling_brush.settings,
                &self.ceiling_brush,
                self.tool,
                false,
            );
            return;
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
            if self.materials.sampling {
                ui.c.label("Click a side in Plan", row(205., 36.), 16., GOLD);
            } else if let Tool::Build(Build::Edge(b)) = self.tool {
                let prompt = match b {
                    Boundary::Auto => "Only at exposed drops",
                    Boundary::Open => "Removes the barrier",
                    _ => "Drag to paint one side",
                };
                ui.c.label(prompt, row(205., 36.), 16., MUTED);
            } else {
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
            }
            title(&mut ui, 250., "Side of the selection");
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
                half(410., 0.),
                Action::Floor(Paint(low)),
                low.name(),
                self.tool == Tool::Build(low),
            );
            ui.button(
                half(410., 1.),
                Action::Floor(SampleEdge),
                "Sample",
                self.materials.sampling,
            );
            if let Tool::Build(Build::Edge(kind)) = self.tool
                && kind != Boundary::Open
            {
                let t = self.materials.tiles(kind);
                title(
                    &mut ui,
                    454.,
                    match kind {
                        Boundary::Auto => "Auto rails",
                        _ => Build::Edge(kind).name(),
                    },
                );
                ui.button(
                    rect(x + w - 73., r.y + 451., 73., 30.),
                    Action::Floor(ResetTiles),
                    "Reset",
                    false,
                );
                if kind == Boundary::LowWall {
                    ui.material_button(row(488., 45.), Slot::Block, t.boards, &self.lib, focused);
                } else {
                    for (i, (slot, id)) in [(Slot::Posts, t.posts), (Slot::Boards, t.boards)]
                        .into_iter()
                        .enumerate()
                    {
                        let mut area = half(488., i as f32);
                        area.h = 45.;
                        ui.material_button(area, slot, id, &self.lib, focused);
                    }
                }
                if let Some(id) = current {
                    ui.c.label(
                        &format!("{}  #{}", self.lib.brush(id).name, id),
                        row(537., 25.),
                        16.,
                        GOLD,
                    );
                    ui.c.label("Choose a tile at left", row(562., 24.), 16., MUTED);
                } else {
                    ui.c.label("Select a part, then", row(537., 25.), 16., MUTED);
                    ui.c.label("choose its tile at left.", row(562., 24.), 16., MUTED);
                }
                return;
            }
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
                _ if self.materials.sampling => [
                    "Choose N, E, S or W.",
                    "Click a tile to copy",
                    "that side’s materials.",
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
        if matches!(active, FloorPage::Building | FloorPage::Materials) {
            let cells = map.layer(level);
            let target = self
                .selected
                .and_then(|p| cells.get(&p).map(|c| (p, c)))
                .filter(|(_, c)| {
                    c.surface.incline.is_none() && c.object.is_none_or(|id| self.lib.is_door(id))
                });
            let Some((p, c)) = target else {
                title(&mut ui, 143., "Openings");
                for (i, t) in [
                    "Select a wall, bare floor",
                    "or door in Plan to add",
                    "an arch or a lintel.",
                    "Select a timber door",
                    "to dress a building.",
                ]
                .iter()
                .enumerate()
                {
                    ui.c.label(t, row(192. + i as f32 * 25., 24.), 16., TEXT);
                }
                return;
            };
            let f = c.facade;
            let door = c.object.is_some();
            let automatic = door && !map.visual.outdoors && f.entrance == Entrance::Auto;
            let masonry = f.entrance.frame() || automatic;
            let span = opening::width(cells, p);
            if active == FloorPage::Materials && (door || masonry) {
                title(&mut ui, 134., "Materials");
                ui.button(
                    rect(x + w - 78., r.y + 130., 78., 33.),
                    Action::Floor(Page(FloorPage::Building)),
                    "Back",
                    false,
                );
                for (i, slot) in Slot::HOUSE.into_iter().enumerate() {
                    if !door && !matches!(slot, Slot::Stone | Slot::Arch) {
                        continue;
                    }
                    let i = if door { i } else { i - 10 };
                    let mut area = half(171. + (i / 2) as f32 * 48., (i % 2) as f32);
                    area.h = 44.;
                    ui.material_button(area, slot, slot.on_door(c).unwrap(), &self.lib, focused);
                }
                let pane = if f.tiles.lit { "Panes on" } else { "Panes off" };
                if door {
                    ui.button(half(465., 0.), Action::Floor(PaneLight), pane, f.tiles.lit);
                }
                if focused != Some(Slot::Door) {
                    ui.button(
                        half(465., 1.),
                        Action::Floor(ResetTiles),
                        if focused.is_some() {
                            "Reset tile"
                        } else {
                            "Reset all"
                        },
                        false,
                    );
                }
                if let Some(id) = current {
                    ui.c.label(
                        &format!("{}  #{}", self.lib.brush(id).name, id),
                        row(506., 29.),
                        17.,
                        GOLD,
                    );
                    let tip = match focused {
                        Some(Slot::Door) => "Choose from Doors",
                        Some(Slot::Stone) => "Portal and arch backing",
                        Some(Slot::Arch) => "Frame blocks",
                        Some(Slot::Board) => "Behind the sign",
                        Some(Slot::Timber) => "Panel above the door",
                        Some(Slot::Panes) if !f.tiles.lit => "Turn panes on to see",
                        Some(Slot::Sign) if f.sign == Feature::Off => "Turn the sign on to see",
                        Some(Slot::Window | Slot::Panes | Slot::Sill)
                            if f.windows == Feature::Off =>
                        {
                            "Turn windows on to see"
                        }
                        _ => "Choose a tile at left",
                    };
                    ui.c.label(tip, row(537., 26.), 16., MUTED);
                } else {
                    ui.c.label("Select a part, then", row(506., 26.), 16., MUTED);
                    ui.c.label("choose a tile at left.", row(532., 26.), 16., MUTED);
                }
                ui.c.label("Changes this opening only", row(565., 24.), 15., MUTED);
                return;
            }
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
            if door && span == 1 {
                field(
                    0,
                    Detail::Entrance,
                    "Entrance",
                    &format!("{:?}", f.entrance),
                );
            }
            if (door || masonry) && span == 1 {
                field(
                    1,
                    Detail::Facing,
                    "Front faces",
                    f.facing
                        .map_or("Auto", |i| ["North", "East", "South", "West"][i as usize]),
                );
            }
            if !door || masonry || f.entrance == Entrance::Plain {
                if !door || span > 1 {
                    title(
                        &mut ui,
                        132.,
                        if c.wall.is_some() {
                            "Cut an opening"
                        } else if door {
                            "Door surround"
                        } else {
                            "Open passage"
                        },
                    );
                    ui.c.label(
                        if c.wall.is_some() {
                            "Replaces this wall"
                        } else if door {
                            "Keeps door and link"
                        } else {
                            "No door required"
                        },
                        row(162., 28.),
                        16.,
                        MUTED,
                    );
                }
                if span > 1 {
                    title(&mut ui, 202., "Front faces");
                    ui.c.label(
                        f.facing
                            .map_or("Auto", |i| ["North", "East", "South", "West"][i as usize]),
                        row(233., 30.),
                        17.,
                        TEXT,
                    );
                }
                let y = if !door && !masonry { 205. } else { 275. };
                title(&mut ui, y, "Opening shape");
                for (i, (shape, label)) in [(Entrance::Arch, "Arch"), (Entrance::Lintel, "Lintel")]
                    .into_iter()
                    .enumerate()
                {
                    ui.button(
                        half(y + 28., i as f32),
                        Action::Floor(Frame(shape)),
                        label,
                        shape == f.entrance || automatic && shape == Entrance::Arch,
                    );
                }
                if masonry {
                    title(&mut ui, 350., "Passage width");
                    ui.c.label(
                        &format!("{span} tile{}", if span == 1 { "" } else { "s" }),
                        row(378., 35.),
                        17.,
                        TEXT,
                    );
                    for d in [-1, 1] {
                        if (d < 0 && span > 1) || (d > 0 && span < 3) {
                            ui.button(
                                rect(if d < 0 { x } else { x + w - 37. }, r.y + 378., 37., 35.),
                                Action::Floor(Width(d)),
                                if d < 0 { "−" } else { "+" },
                                false,
                            );
                        }
                    }
                    let hint = match (span, opening::horizontal(cells, p, f)) {
                        (1, true) => "Widens to the east",
                        (1, false) => "Widens to the south",
                        (2, true) => "Next tile to the west",
                        (2, false) => "Next tile to the north",
                        _ => "Centered on selection",
                    };
                    ui.c.label(hint, row(418., 24.), 15., MUTED);
                    if span > 1 {
                        ui.c.label("Narrow to 1 to rotate", row(442., 24.), 15., MUTED);
                    }
                    ui.button(
                        row(487., 37.),
                        Action::Floor(Frame(Entrance::Plain)),
                        "Remove frame",
                        false,
                    );
                } else {
                    ui.c.label(
                        if door {
                            "This door has no frame."
                        } else {
                            "Select a shape to build."
                        },
                        row(y + 74., 26.),
                        16.,
                        MUTED,
                    );
                    ui.c.label("Choose 1 to 3 tiles wide.", row(y + 100., 26.), 16., MUTED);
                    if !door {
                        return;
                    }
                }
            } else {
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
            }
            ui.button(
                row(549., 39.),
                Action::Floor(Page(FloorPage::Materials)),
                "Materials…",
                false,
            );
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
