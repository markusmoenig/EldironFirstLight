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

    pub(super) fn build_toolbar(
        &mut self,
        world: Rect,
        map: &Map,
        level: Level,
        on: bool,
        sculpt: bool,
    ) {
        let y = world.y + 13.;
        let right = world.right() - 14.;
        let mut tools_right = right;
        if !map.storeys.is_empty() {
            // Reserve both arrows so the controls stay put at the top and bottom.
            let selector = rect(right - 172., y, 172., 37.);
            tools_right = selector.x - 14.;
            self.c.fill(selector, INK);
            self.c.edge(selector, 1., EDGE);
            self.hit(selector, Action::FloorIndicator, "Current floor");
            let name = if level == 0 {
                "Ground".to_owned()
            } else {
                format!("Floor {level:+}")
            };
            self.c
                .label(&name, rect(selector.x + 38., y, 96., 37.), 17., TEXT);
            let floors = || map.layers().map(|(l, _)| l);
            let below = floors().filter(|&l| l < level).max();
            let above = floors().filter(|&l| l > level).min();
            for (to, x, arrow) in [(below, selector.x, "‹"), (above, right - 37., "›")] {
                let area = rect(x, y, 37., 37.);
                if let Some(to) = to {
                    self.button(area, Action::Floor(Switch(to)), arrow, false);
                } else {
                    self.c.label(arrow, area, 17., EDGE);
                }
            }
        }
        let build = rect(tools_right - 92., y, 92., 37.);
        self.button(build, Action::Floor(Toggle), "Build", on);
        if map.visual.outdoors && level == 0 {
            self.button(
                rect(build.x - 106., y, 100., 37.),
                Action::Terrain,
                "Terrain",
                sculpt,
            );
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
        use building::{Detail, FloorPage};
        let active = self.floor_page;
        let outdoor = map.visual.outdoors && level == 0;
        let tools = [
            (
                FloorPage::Houses,
                TIMBER,
                "Houses",
                "Draw a house or add a wing",
            ),
            (
                FloorPage::Bridges,
                636,
                "Bridges",
                "Draw or edit a crossing",
            ),
            (
                FloorPage::Building,
                art::OAK_DOOR,
                "Doors & arches",
                "Add an arch or edit a door",
            ),
            (
                FloorPage::Edges,
                WALL,
                "Walls & fences",
                "Paint walls, paths and railings",
            ),
            (
                FloorPage::Floors,
                FLOOR,
                "Floors & levels",
                "Add floors or change height",
            ),
            (
                FloorPage::Stairs,
                701,
                "Stairs & ramps",
                "Connect two floors",
            ),
            (
                FloorPage::Ceilings,
                art::PLANKS,
                "Ceilings",
                "Add beams or open the roof",
            ),
        ];
        ui.button(
            rect(x + w - 62., r.y + 8., 62., 32.),
            Action::Floor(Toggle),
            "Done",
            false,
        );
        if active == FloorPage::Tools {
            ui.c.text("Build", row(4., 40.), 22., Face::Title, TEXT, false);
            let options = tools
                .iter()
                .filter(|(page, ..)| outdoor || !page.outdoor_only());
            let step = ((r.h - 62.) / options.clone().count() as f32).clamp(56., 81.);
            for (i, &(page, id, name, help)) in options.enumerate() {
                let area = row(51. + i as f32 * step, step - 7.);
                let hover = area.has(ui.mouse);
                ui.c.fill(area, INK);
                ui.c.edge(area, 1., if hover { GOLD } else { EDGE });
                let uv = self.lib.symbol(id, self.lib.uv(id, 0));
                let size = (area.h - 12.).min(38.);
                ui.c.world_sprite(
                    rect(x + 9., area.cy() - size / 2., size, size).fit(uv.w, uv.h),
                    uv,
                    WHITE,
                );
                let line = |y, h| rect(x + size + 19., area.cy() + y, w - size - 46., h);
                ui.c.text(
                    name,
                    line(-23., 25.),
                    18.,
                    Face::Body,
                    if hover { GOLD } else { TEXT },
                    false,
                );
                ui.c.text(help, line(2., 21.), 15., Face::Body, MUTED, false);
                ui.c.label(
                    "›",
                    rect(area.right() - 25., area.y, 20., area.h),
                    21.,
                    GOLD,
                );
                ui.hit(area, Action::Floor(Page(page)), help);
            }
            return;
        }
        ui.button(
            rect(x, r.y + 8., 90., 32.),
            Action::Floor(Page(FloorPage::Tools)),
            "‹ Tools",
            false,
        );
        let (_, _, name, help) = tools
            .iter()
            .find(|(page, ..)| *page == active)
            .copied()
            .unwrap_or((
                FloorPage::Materials,
                0,
                "Door materials",
                "Pick a part, then choose a tile",
            ));
        ui.c.text(name, row(46., 38.), 22., Face::Title, TEXT, false);
        let can_add = |to: Level| to.unsigned_abs() <= LIMIT as u16 && !map.has_level(to);
        let below = can_add(level - 1);
        let above = can_add(level + 1);
        let compact_bridge = active == FloorPage::Bridges && r.h < 600.;
        if active == FloorPage::Floors && (below || above) {
            for (to, available, i, name) in [
                (level - 1, below, 0., "+ Below"),
                (level + 1, above, 1., "+ Above"),
            ] {
                if available {
                    let area = if below && above {
                        half(88., i)
                    } else {
                        row(88., 34.)
                    };
                    ui.button(area, Action::Floor(Add(to)), name, false);
                }
            }
        } else if !compact_bridge {
            let help = if active == FloorPage::Houses
                && self.tool == Tool::Select
                && let Some(s) = self.selected.and_then(|p| map.section(p))
            {
                if map.main_section(s) {
                    "Drag inside to move the house"
                } else {
                    "Drag inside to move the wing"
                }
            } else {
                help
            };
            ui.c.text(help, row(83., 28.), 16., Face::Body, MUTED, false);
            ui.c.fill(row(119., 1.), EDGE);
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
        if active == FloorPage::Bridges {
            use construction::{Edit, Kind};
            // Drop the subtitle, rail hint and extra spacing on shorter screens.
            let y = |v: f32| {
                if compact_bridge {
                    v - 46. - if v >= 406. { 26. } else { 0. }
                } else {
                    v
                }
            };
            let half = |v, i| half(y(v), i);
            let row = |v, h| row(y(v), h);
            let (map, point) = self
                .site_preview
                .as_ref()
                .filter(|preview| preview.place.tool == Build::Site(Kind::ResizeBridge))
                .and_then(|preview| {
                    Some((&preview.result.as_ref().ok()?.0, Some(preview.place.start)))
                })
                .unwrap_or((map, self.selected));
            let selected = point.and_then(|p| map.bridge_at(p));
            let bridge = selected.map_or(self.site.bridge, |b| b.brush);
            let draw = self.tool == Tool::Build(Build::Site(Kind::Bridge));
            ui.button(
                half(133., 0.),
                Action::Floor(Site(Edit::Pick)),
                "Select bridge",
                self.tool == Tool::Select,
            );
            ui.button(
                half(133., 1.),
                Action::Floor(Site(Edit::Start(Kind::Bridge))),
                "Draw bridge",
                draw,
            );
            if !draw && selected.is_none() {
                for (i, line) in [
                    "Click a bridge in Plan",
                    "to edit its deck and railings",
                    "or move the crossing.",
                ]
                .iter()
                .enumerate()
                {
                    ui.c.label(line, row(196. + i as f32 * 25., 25.), 16., TEXT);
                }
                return;
            }
            let width = 2 * bridge.half_width + 1;
            let units = if width == 1 { "tile" } else { "tiles" };
            ui.c.label(
                &format!("Width · {width} {units}"),
                row(181., 34.),
                17.,
                GOLD,
            );
            for (d, left, label) in [(-1, x, "−"), (1, x + w - 42., "+")] {
                let area = rect(left, r.y + y(181.), 42., 34.);
                if (0..=3).contains(&(bridge.half_width + d)) {
                    ui.button(area, Action::Floor(Site(Edit::Width(d))), label, false);
                } else {
                    ui.c.label(label, area, 17., MUTED);
                }
            }
            let height = selected.map_or_else(
                || {
                    if bridge.lift == 0 {
                        "Bank height".to_owned()
                    } else {
                        format!("Banks {:+.2}", f32::from(bridge.lift) * 0.25)
                    }
                },
                |b| format!("Height {:+.2}", b.height(map)),
            );
            ui.c.label(&height, row(222., 34.), 17., GOLD);
            for (d, left, label) in [(-1, x, "−"), (1, x + w - 42., "+")] {
                let area = rect(left, r.y + y(222.), 42., 34.);
                if (-1..=1).contains(&(bridge.lift + d)) {
                    ui.button(
                        area,
                        Action::Floor(Site(Edit::BridgeHeight(d))),
                        label,
                        false,
                    );
                } else {
                    ui.c.label(label, area, 17., MUTED);
                }
            }
            ui.material_button(row(264., 40.), Slot::Deck, bridge.deck, &self.lib, focused);
            title(&mut ui, y(311.), "Side railings");
            let step = (w + 4.) / 3.;
            for (i, (kind, label)) in [
                (Boundary::Auto, "Auto"),
                (Boundary::Rail, "Always"),
                (Boundary::Open, "None"),
            ]
            .into_iter()
            .enumerate()
            {
                ui.button(
                    rect(x + i as f32 * step, r.y + y(339.), step - 4., 35.),
                    Action::Floor(Site(Edit::Railings(kind))),
                    label,
                    bridge.railing == kind,
                );
            }
            let hint = match bridge.railing {
                Boundary::Auto => "Rails at exposed drops",
                Boundary::Rail => "Rails along both sides",
                _ => "Leave both sides open",
            };
            if !compact_bridge {
                ui.c.label(hint, row(376., 26.), 16., MUTED);
            }
            if bridge.railing != Boundary::Open {
                for (i, (slot, id)) in [
                    (Slot::Posts, bridge.tiles.posts),
                    (Slot::Boards, bridge.tiles.boards),
                ]
                .into_iter()
                .enumerate()
                {
                    let mut area = half(406., i as f32);
                    area.h = 40.;
                    ui.material_button(area, slot, id, &self.lib, focused);
                }
            }
            if let Some(b) = selected {
                ui.c.label(
                    &format!("{} × {} · {}", b.length(), width, b.clearance(map)),
                    row(452., 28.),
                    17.,
                    GOLD,
                );
                let hints = if focused.is_some() {
                    ["Choose a tile on the left.", "Drag the deck to move it."]
                } else {
                    ["Drag the deck to move it.", "Drag ends or sides to resize."]
                };
                for (i, line) in hints.iter().enumerate() {
                    ui.c.label(line, row(483. + i as f32 * 23., 23.), 16., TEXT);
                }
                ui.button(
                    row(535., 34.),
                    Action::Floor(Site(Edit::DeleteBridge)),
                    "Delete bridge",
                    false,
                );
                return;
            }
            let lines = if focused.is_some() {
                [
                    "Choose a tile on the left.",
                    "Drag in Plan to preview it.",
                    "Release to build on Floor +1.",
                ]
            } else {
                [
                    "Drag straight between banks",
                    "at the same height in Plan.",
                    "Release to build on Floor +1.",
                ]
            };
            for (i, line) in lines.iter().enumerate() {
                if !compact_bridge || i < 2 {
                    ui.c.label(line, row(458. + i as f32 * 25., 24.), 16., TEXT);
                }
            }
            ui.button(
                row(if compact_bridge { 515. } else { 548. }, 34.),
                Action::Floor(ResetTiles),
                "Reset bridge settings",
                false,
            );
            return;
        }
        if matches!(active, FloorPage::Houses | FloorPage::Stairs) {
            use construction::{Edit as E, Kind as K};
            let action = |e| Action::Floor(Site(e));
            let button = |ui: &mut Panel<'_>, area: Rect, k: K| {
                ui.button(
                    area,
                    action(E::Start(k)),
                    k.name(),
                    self.tool == Tool::Build(Build::Site(k)),
                )
            };
            let picking = self.tool == Tool::Select;
            let selected = self.selected;
            if active == FloorPage::Stairs {
                ui.button(
                    row(134., 33.),
                    action(E::Pick),
                    "Select stairs or ramp",
                    picking,
                );
                title(&mut ui, 185., "Direction of ascent");
                compass(&mut ui, 215.);
                if let Some((_, _, stairs)) = selected.and_then(|p| map.flight_start(level, p)) {
                    title(&mut ui, 267., if stairs { "Stair flight" } else { "Ramp" });
                    button(&mut ui, half(299., 0.), K::MoveFlight);
                    button(&mut ui, half(299., 1.), K::RemoveFlight);
                    for (i, line) in [
                        "Click a new foot tile to move.",
                        "Removal levels the run.",
                        "The landing stays in place.",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.c.label(line, row(350. + i as f32 * 25., 24.), 16., MUTED);
                    }
                } else {
                    pair(&mut ui, 268., [Build::Stairs, Build::Ramp]);
                    for (i, line) in [
                        "Choose Stairs or Ramp.",
                        "Click the first step in Plan.",
                        "Leave four tiles ahead",
                        "for the run and landing.",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.c.label(line, row(325. + i as f32 * 25., 24.), 16., MUTED);
                    }
                }
                return;
            }
            ui.button(half(134., 0.), action(E::Pick), "Select house", picking);
            button(&mut ui, half(134., 1.), K::House);
            let (map, selected) = self
                .site_preview
                .as_ref()
                .filter(|preview| {
                    matches!(preview.place.tool, Build::Site(K::Resize | K::MoveHouse))
                })
                .and_then(|preview| {
                    Some((&preview.result.as_ref().ok()?.0, Some(preview.place.start)))
                })
                .unwrap_or((map, selected));
            if let Some(p) = selected
                && let Some(s) = map.section(p)
            {
                let compact = picking && r.h < 558.;
                if picking {
                    ui.c.label("Drag edges or corners to resize", row(171., 25.), 15., TEXT);
                }
                let shift = if compact { 18. } else { 0. };
                let row = |y, h| row(y - shift, h);
                let half = |y, i| half(y - shift, i);
                let front = ["N", "E", "S", "W"][s.front as usize];
                title(
                    &mut ui,
                    217. - shift,
                    &format!(
                        "House {}{} · {} × {}",
                        s.group,
                        if map.main_section(s) { "" } else { " · Wing" },
                        s.max[0] - s.min[0] + 1,
                        s.max[1] - s.min[1] + 1
                    ),
                );
                button(&mut ui, half(245., 0.), K::Wing);
                let door = map
                    .cells
                    .get(&p)
                    .and_then(|c| c.object)
                    .is_some_and(|id| self.lib.is_door(id));
                button(
                    &mut ui,
                    half(245., 1.),
                    if door { K::MoveDoor } else { K::Door },
                );
                if let Tool::Build(Build::Site(kind)) = self.tool {
                    let a = usize::from(s.front % 2 != 0);
                    let width = s.max[a] - s.min[a] + 1;
                    let lines = match kind {
                        K::Wing => [
                            "Drag beside the house in Plan.",
                            "Touch a wall without overlapping.",
                            "Release to add the wing.",
                        ],
                        K::Door | K::MoveDoor => [
                            "Click an outside wall in Plan.",
                            "Leave the corners clear.",
                            "Set the destination in Map.",
                        ],
                        _ => return,
                    };
                    let y = 300.;
                    for (i, line) in lines.iter().enumerate() {
                        ui.c.text(
                            line,
                            row(y + i as f32 * 26., 25.),
                            16.,
                            Face::Body,
                            TEXT,
                            false,
                        );
                    }
                    if kind == K::Wing
                        && s.roof == world::Roof::Gable
                        && s.max[1 - a] - s.min[1 - a] + 1 > width
                    {
                        title(&mut ui, 405., "For an L-shaped roof");
                        let side = if a == 0 {
                            "left or right"
                        } else {
                            "top or bottom"
                        };
                        for (i, line) in [
                            format!("Use the {side} wall."),
                            format!("Touch {width} tiles at one end."),
                            "Line up the outside corners.".into(),
                        ]
                        .iter()
                        .enumerate()
                        {
                            ui.c.text(
                                line,
                                row(438. + i as f32 * 26., 25.),
                                16.,
                                Face::Body,
                                MUTED,
                                false,
                            );
                        }
                    }
                    return;
                }
                ui.button(
                    half(286., 0.),
                    action(E::Roof),
                    &format!("{:?}", s.roof),
                    false,
                );
                ui.button(
                    half(286., 1.),
                    action(E::Rotate),
                    &format!("Front · {front}"),
                    false,
                );
                if s.roof == world::Roof::Gable {
                    let y = 328.;
                    for d in [-1, 1] {
                        ui.button(
                            rect(
                                if d < 0 { x } else { x + w - 36. },
                                r.y + y - shift,
                                36.,
                                32.,
                            ),
                            action(E::Rise(d)),
                            if d < 0 { "−" } else { "+" },
                            false,
                        );
                    }
                    ui.c.label(
                        &format!("Rise {:+.2}", f32::from(s.rise) * 0.25),
                        row(y, 32.),
                        16.,
                        GOLD,
                    );
                }
                for (i, (slot, id)) in [
                    (Slot::Roof, s.tiles.roof),
                    (Slot::Gable, s.tiles.gable),
                    (Slot::Trim, s.tiles.trim),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.material_button(
                        row(
                            if compact {
                                366. + i as f32 * 34.
                            } else {
                                368. + i as f32 * 39.
                            },
                            if compact { 31. } else { 36. },
                        ),
                        slot,
                        id,
                        &self.lib,
                        focused,
                    );
                }
                let actions = if compact { 470. } else { 491. };
                if s.hollow {
                    ui.button(half(actions, 0.), action(E::Upper), "Build Floor +1", false);
                }
                ui.button(
                    if s.hollow {
                        half(actions, 1.)
                    } else {
                        row(actions, 34.)
                    },
                    action(E::Detach),
                    "Detach roof",
                    false,
                );
                let hint =
                    if map.roof_joints().iter().any(|j| {
                        map.sections[j.hall].contains(p) || map.sections[j.wing].contains(p)
                    }) {
                        "Shared L-shaped roof"
                    } else if door {
                        "Link this door in Map."
                    } else {
                        "Detach keeps the walls."
                    };
                if r.h >= actions + 62. - shift {
                    ui.c.label(hint, row(actions + 37., 25.), 16., MUTED);
                }
            } else if self.tool == Tool::Build(Build::Site(K::House)) {
                title(&mut ui, 217., "Front faces");
                compass(&mut ui, 243.);
                ui.button(
                    row(286., 35.),
                    action(E::Hollow),
                    if self.site.hollow {
                        "Walk-in room"
                    } else {
                        "Solid exterior"
                    },
                    false,
                );
                ui.pad_options(row(333., 170.), self.site, &self.number);
                ui.c.label("Drag a rectangle in Plan.", row(498., 25.), 16., TEXT);
                ui.c.label("3 to 64 tiles each way.", row(524., 25.), 16., MUTED);
                ui.c.label("Add a door after drawing.", row(550., 25.), 16., MUTED);
            } else {
                for (i, line) in [
                    "Click a house in Plan",
                    "to edit its roof or add a wing.",
                    "",
                    "Draw house levels the site",
                    "and adds a roof.",
                    "Add a door on an outside wall.",
                ]
                .iter()
                .enumerate()
                {
                    ui.c.label(line, row(226. + i as f32 * 26., 26.), 16., MUTED);
                }
            }
            return;
        }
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
                if map.visual.outdoors && level == 0 {
                    ui.button(
                        row(348., 36.),
                        Action::Floor(Page(FloorPage::Houses)),
                        "Houses…",
                        false,
                    );
                }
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
            let explicit = level == 0 && map.section(p).is_some();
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
                for (i, slot) in Slot::HOUSE
                    .into_iter()
                    .filter(|slot| {
                        if door {
                            !explicit || !matches!(slot, Slot::Roof | Slot::Gable)
                        } else {
                            matches!(slot, Slot::Stone | Slot::Arch)
                        }
                    })
                    .enumerate()
                {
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
                if !explicit {
                    field(2, Detail::Roof, "Timber roof", &format!("{:?}", f.roof));
                }
                if !explicit && f.roof == Roof::Gable {
                    field(
                        3,
                        Detail::Height,
                        "Roof height offset",
                        &format!("{:+.2}", f32::from(f.rise) * 0.25),
                    );
                }
                field(4, Detail::Windows, "Windows", &format!("{:?}", f.windows));
                field(5, Detail::Sign, "Inn sign", &format!("{:?}", f.sign));
                if explicit {
                    ui.button(
                        row(280., 35.),
                        Action::Floor(Page(FloorPage::Houses)),
                        "Edit house roof…",
                        false,
                    );
                }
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
        let tips = match self.tool {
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
            ui.c.label(tip, row(376. + i as f32 * 22., 22.), 15., MUTED);
        }
        ui.c.fill(row(450., 1.), EDGE);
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
                row(454., 24.),
                16.,
                TEXT,
            );
            ui.c.label(&format!("Headroom  {top}"), row(478., 24.), 16., TEXT);
        }
    }
}

impl Panel<'_> {
    pub(super) fn pad_options(
        &mut self,
        r: Rect,
        site: construction::Options,
        input: &Option<(Number, String)>,
    ) {
        use construction::Edit::*;
        let action = |e| Action::Floor(Site(e));
        let row = |y| rect(r.x, r.y + y, r.w, 34.);
        self.number(
            row(0.),
            Number::Pad,
            &site
                .height
                .map_or_else(|| "Enter height…".into(), |v| format!("Height  {v}")),
            input,
        );
        self.button(
            row(40.),
            action(Sample),
            "Use first tile height",
            site.height.is_none(),
        );
        self.c.label(
            &format!("Blend · {} tiles", site.blend),
            row(80.),
            16.,
            TEXT,
        );
        for (i, d) in [-1, 1].into_iter().enumerate() {
            self.button(
                rect(
                    r.x + i as f32 * (r.w + 4.) / 2.,
                    r.y + 116.,
                    (r.w - 4.) / 2.,
                    34.,
                ),
                action(Blend(d)),
                if d < 0 { "−" } else { "+" },
                false,
            );
        }
    }
}
