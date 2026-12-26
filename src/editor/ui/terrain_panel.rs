use super::*;
use landscape::Shape::*;

impl Panel<'_> {
    pub(super) fn terrain_overlay(
        &mut self,
        map: &Map,
        g: Plan,
        s: Sculpt,
        tool: Tool,
        corner: Option<Point>,
    ) {
        self.c.clip = g.area;
        if tool == Tool::Sculpt(Water) {
            if g.area.has(self.mouse) {
                let [x, z] = g.at(self.mouse);
                let [u, v] = g.xy(x as f32, z as f32);
                self.c.edge(
                    rect(u - g.tile / 2., v - g.tile / 2., g.tile, g.tile),
                    1.5,
                    GOLD,
                );
            }
            self.c.clip = self.c.screen;
            return;
        }
        // Trace contour segments on the same two triangles used for walking.
        if s.contours && g.tile >= 5. {
            for (&p @ [x, z], cell) in &map.cells {
                let [x, z] = g.xy(x as f32, z as f32);
                if !g.area.inset(-g.tile).has([x, z]) || cell.wall.is_some() {
                    continue;
                }
                let patch = map.terrain.patch(p);
                let k = g.tile;
                let tile = rect(x - k / 2., z - k / 2., k, k);
                if !patch.walkable() {
                    self.c.fill(tile, [0.86, 0.2, 0.06, 0.23]);
                }
                let corners = [
                    [tile.x, tile.y],
                    [tile.right(), tile.y],
                    [tile.x, tile.bottom()],
                    [tile.right(), tile.bottom()],
                ];
                for h in patch.min().floor() as i32 + 1..=patch.max().floor() as i32 {
                    for [a, b, c] in [[0, 1, 2], [1, 2, 3]] {
                        let mut first = None;
                        for (i, j) in [(a, b), (b, c), (c, a)] {
                            let (u, v) = (patch.0[i], patch.0[j]);
                            if (u < h as f32) == (v < h as f32) {
                                continue;
                            }
                            let t = (h as f32 - u) / (v - u);
                            let point = std::array::from_fn(|n| {
                                corners[i][n] + t * (corners[j][n] - corners[i][n])
                            });
                            if let Some(start) = first {
                                segment(self.c, g.area, start, point, [1., 0.9, 0.56, 0.68], 1.25);
                            }
                            first = Some(point);
                        }
                    }
                }
            }
        }
        if tool == Tool::Sculpt(Pad) {
            self.c.clip = self.c.screen;
            return;
        }
        if tool == Tool::Sculpt(Corner) {
            for (p, color) in [
                (corner, GOLD),
                (g.area.has(self.mouse).then(|| g.corner(self.mouse)), WHITE),
            ] {
                if let Some([x, z]) = p {
                    let [x, z] = g.xy(x as f32 - 0.5, z as f32 - 0.5);
                    self.c.edge(rect(x - 5., z - 5., 10., 10.), 2., color);
                }
            }
            self.c.clip = self.c.screen;
            return;
        }
        if g.area.has(self.mouse) {
            let [x, z] = g.at(self.mouse);
            let [u, v] = g.xy(x as f32, z as f32);
            if matches!(tool, Tool::Sculpt(Tiles(_))) {
                for p @ [i, j] in landscape::paint_disk([x, z], s.radius) {
                    let [cx, cy] = g.xy(i as f32, j as f32);
                    let k = g.tile;
                    let a = rect(cx - k / 2., cy - k / 2., k, k);
                    if map.paintable_ground(p) {
                        self.c.fill(a, [1., 0.7, 0., 0.16]);
                        self.c.edge(a, 1.4, GOLD);
                    } else {
                        self.c.edge(a, 1., [0.88, 0.32, 0.2, 0.72]);
                    }
                }
                self.c.clip = self.c.screen;
                return;
            }
            let radius = s.radius as f32 * g.tile;
            let n = (radius * 0.75).clamp(28., 180.) as i32;
            let at = |i| {
                let (sin, cos) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
                [u + cos * radius, v + sin * radius]
            };
            for i in 0..n {
                segment(self.c, g.area, at(i), at(i + 1), INK, 3.6);
                segment(self.c, g.area, at(i), at(i + 1), GOLD, 1.9);
            }
            self.c.fill(rect(u - 5., v - 1., 10., 2.), GOLD);
            self.c.fill(rect(u - 1., v - 5., 2., 10.), GOLD);
        }
        self.c.clip = self.c.screen;
    }
}
fn segment(c: &mut Canvas, area: Rect, a: [f32; 2], b: [f32; 2], color: Color, width: f32) {
    if !area.inset(width).has(a) || !area.inset(width).has(b) {
        return;
    }
    let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    let k = width * 0.5 / dx.hypot(dy).max(0.01);
    let offset = |p: [f32; 2], d: f32| [p[0] - dy * k * d, p[1] + dx * k * d];
    let (l, r, u, v) = (offset(a, -1.), offset(a, 1.), offset(b, -1.), offset(b, 1.));
    c.tri([l, r, u], color);
    c.tri([u, r, v], color);
}

impl Editor {
    pub(super) fn terrain_inspector(&mut self, r: Rect, brush: Shape) {
        let s = self.terrain_settings();
        let p = if self.plan.area.has(self.mouse) {
            self.plan.at(self.mouse)
        } else {
            self.camera.point()
        };
        let ground = self.map().terrain.patch(p);
        let lift = self.map().cells.get(&p).map_or(0., |c| c.surface.base(0));
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(r);
        let x = r.x + 12.;
        let w = r.w - 24.;
        let row = |y, h| rect(x, r.y + y, w, h);
        ui.c.text("Terrain", row(4., 40.), 22., Face::Title, TEXT, false);
        ui.button(
            rect(x + w - 62., r.y + 8., 62., 32.),
            Action::Terrain,
            "Done",
            false,
        );
        let painting = matches!(brush, Tiles(_));
        let tile = if self.lib.ground_brush(self.brush) {
            self.brush
        } else {
            49
        };
        let tab = |i: f32| rect(x + i * (w + 4.) / 3., r.y + 50., (w - 8.) / 3., 38.);
        ui.button(
            tab(0.),
            Action::Tool(Tool::Sculpt(Raise)),
            "Sculpt",
            !painting && brush != Water,
        );
        ui.button(tab(1.), Action::Brush(tile), "Paint", painting);
        ui.button(
            tab(2.),
            Action::Tool(Tool::Sculpt(Water)),
            "Water",
            brush == Water,
        );
        if brush == Water {
            use water::Edit::*;
            let action = Action::Water;
            if self.camera.level != 0 || !self.state.project.maps[self.state.map].visual.outdoors {
                ui.c.label("Use on outdoor Ground", row(115., 30.), 16., GOLD);
                return;
            }
            let Some(d) = &self.water else {
                ui.c.label("Fill a basin", row(108., 32.), 20., GOLD);
                for (i, line) in [
                    "Click the low point in Plan.",
                    "Set the water level, then",
                    "apply the preview.",
                    "",
                    "Click water to adjust it",
                    "or remove the whole fill.",
                ]
                .iter()
                .enumerate()
                {
                    ui.c.label(line, row(154. + i as f32 * 24., 24.), 16., TEXT);
                }
                return;
            };
            let existing = d.index < self.state.project.maps[self.state.map].water.len();
            ui.c.label(
                if existing { "Edit water" } else { "Fill basin" },
                row(97., 32.),
                20.,
                GOLD,
            );
            let half = |i: f32, y| rect(x + i * (w + 4.) / 2., r.y + y, (w - 4.) / 2., 36.);
            ui.button(rect(x, r.y + 140., 36., 36.), action(Nudge(-4)), "−", false);
            ui.number(
                rect(x + 40., r.y + 140., w - 80., 36.),
                Number::Water,
                &format!("Level  {}", f32::from(d.height) / 16.),
                &self.number,
            );
            ui.button(
                rect(x + w - 36., r.y + 140., 36., 36.),
                action(Nudge(4)),
                "+",
                false,
            );
            match &d.preview {
                Err(reason) => ui.c.label(reason, row(196., 32.), 14., GOLD),
                Ok(m) => {
                    let b = &m.water[d.index];
                    let depth = b.level() - m.low(0, b.seed, m.cells[&b.seed]);
                    ui.c.label(
                        &format!("{} tiles    Depth {depth:.2}", b.wet.len()),
                        row(186., 26.),
                        16.,
                        TEXT,
                    );
                    if b.open {
                        ui.c.label("Reaches an open edge", row(216., 26.), 16., GOLD);
                    }
                    if let Some(bridge) = m
                        .bridges
                        .iter()
                        .find(|s| s.points().any(|p| b.wet.contains_key(&p)))
                    {
                        ui.c.label(
                            &format!("Bridge   {}", bridge.clearance(m)),
                            row(246., 26.),
                            16.,
                            TEXT,
                        );
                    }
                    ui.button(half(0., 290.), action(Apply), "Apply", true);
                }
            }
            ui.button(half(1., 290.), action(Cancel), "Cancel", false);
            if existing {
                ui.button(row(338., 36.), action(Remove), "Remove water", false);
            }
            ui.c.label("Wade up to 0.75 tiles", row(392., 28.), 16., MUTED);
            return;
        }
        if !painting {
            for (i, b) in [Raise, Lower, Smooth, Flatten, Cliff, Path]
                .into_iter()
                .enumerate()
            {
                let area = rect(
                    x + (i % 2) as f32 * (w + 4.) / 2.,
                    r.y + 94. + (i / 2) as f32 * 41.,
                    (w - 4.) / 2.,
                    36.,
                );
                ui.button(area, Action::Tool(Tool::Sculpt(b)), b.label(), b == brush);
            }
            ui.button(
                rect(x, r.y + 220., (w - 4.) / 2., 34.),
                Action::Tool(Tool::Sculpt(Corner)),
                "Corner height",
                brush == Corner,
            );
            ui.button(
                rect(x + (w + 4.) / 2., r.y + 220., (w - 4.) / 2., 34.),
                Action::Tool(Tool::Sculpt(Pad)),
                "Level pad",
                brush == Pad,
            );
        }
        if brush == Pad {
            ui.pad_options(row(272., 300.), self.site, &self.number);
            ui.c.label("Drag across Ground.", row(435., 26.), 16., TEXT);
            ui.c.label("All corners level together.", row(463., 26.), 15., MUTED);
            ui.c.label("Red marks a blocked pad.", row(490., 26.), 15., MUTED);
            return;
        }
        if brush == Corner {
            ui.c.label("Click a corner in Plan", row(273., 28.), 16., TEXT);
            if let Some(p) = self.corner {
                let m = &self.state.project.maps[self.state.map];
                ui.c.label(
                    &format!("X {}    Z {}", p[0], p[1]),
                    row(311., 28.),
                    17.,
                    GOLD,
                );
                if m.editable_corner(p) {
                    ui.number(
                        row(356., 38.),
                        Number::Height(p),
                        &format!("Height  {}", m.terrain.get(p)),
                        &self.number,
                    );
                    ui.c.label("Enter −64 to 64 tiles", row(410., 26.), 16., TEXT);
                    ui.c.label("Snaps to 1/16 tile", row(438., 26.), 16., MUTED);
                } else {
                    ui.c.label("Empty or protected corner", row(354., 32.), 16., MUTED);
                }
            }
            return;
        }
        for (i, (a, name, t, value)) in [
            (
                Adjust::Radius,
                "Radius",
                (s.radius - 1) as f32 / 9.,
                if s.radius == 1 {
                    "1 tile".into()
                } else {
                    format!("{} tiles", s.radius)
                },
            ),
            (
                Adjust::Strength,
                "Strength",
                (s.strength * 16. - 1.) / 15.,
                format!("{:.0}%", s.strength * 100.),
            ),
            (
                Adjust::Falloff,
                "Falloff",
                s.falloff,
                format!("{:.0}%", s.falloff * 100.),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if painting && a != Adjust::Radius {
                continue;
            }
            let y = if painting {
                102.
            } else {
                256. + i as f32 * 54.
            };
            ui.c.text(name, row(y, 25.), 17., Face::Body, GOLD, false);
            ui.c.label(&value, rect(x + w - 64., r.y + y, 64., 25.), 16., TEXT);
            let hit = row(y + 23., 30.).inset(5.);
            let rail = rect(hit.x, hit.cy() - 2., hit.w, 4.);
            ui.c.fill(rail.inset(-2.), INK);
            ui.c.fill(rail, EDGE);
            ui.c.fill(rect(rail.x, rail.y, rail.w * t, 4.), rgb(0xda8346));
            ui.c.jewel(hit.x + t * hit.w, hit.cy(), 18.);
            ui.hit(hit, Action::TerrainSetting(a), name);
        }
        if painting {
            ui.c.text(
                &self.lib.brush(tile).name,
                row(165., 28.),
                17.,
                Face::Body,
                GOLD,
                false,
            );
            let step = (w / 4.).min(63.);
            let left = x + (w - step * 4.) / 2.;
            for (i, id) in [49, 62, 63, 76, 66, 67, 43, 44, 109, 110, 96, 70]
                .into_iter()
                .enumerate()
            {
                let a = rect(
                    left + (i % 4) as f32 * step,
                    r.y + 200. + (i / 4) as f32 * step,
                    step - 3.,
                    step - 3.,
                );
                ui.artwork(
                    a,
                    self.lib.uv(id, 0),
                    tile == id,
                    Action::Brush(id),
                    &self.lib.brush(id).name,
                );
            }
            ui.button(
                row(396., 35.),
                Action::TerrainSetting(Adjust::AutoRock),
                "Auto rock on cliffs",
                s.auto_rock,
            );
            ui.c.label(
                if s.auto_rock {
                    "Rock on steep tiles."
                } else {
                    "Keep tile on steep slopes."
                },
                row(437., 25.),
                16.,
                MUTED,
            );
            return;
        }
        ui.button(
            row(420., 34.),
            Action::TerrainSetting(Adjust::Contours),
            "Contours and steep slopes",
            s.contours,
        );
        let hints = match brush {
            Flatten => [
                "Drag from the height",
                "you want to keep.",
                "Use 100% for a level pad.",
            ],
            Path => [
                "Paint a dirt path and",
                "soften bumps along it.",
                "Check steep sections.",
            ],
            Cliff => [
                "Raise a steep rock face.",
                "Red slopes block travel.",
                "Smooth to soften edges.",
            ],
            Smooth => [
                "Drag to soften slopes.",
                "Repeat a stroke for",
                "a gentler hillside.",
            ],
            _ => [
                "Drag on outdoor ground.",
                "Red slopes block travel.",
                "Each stroke is one undo.",
            ],
        };
        for (i, h) in hints.iter().enumerate() {
            ui.c.label(h, row(462. + i as f32 * 23., 22.), 16., MUTED);
        }
        ui.c.fill(row(540., 1.), EDGE);
        ui.c.label(
            &if lift == 0. {
                format!("Elevation  {:+.2}", ground.at(0., 0.))
            } else {
                format!(
                    "Ground {:.2}  Floor {:.2}",
                    ground.at(0., 0.),
                    ground.at(0., 0.) + lift
                )
            },
            row(554., 25.),
            17.,
            TEXT,
        );
        ui.c.label(
            if ground.walkable() {
                "Walkable grade"
            } else {
                "Too steep"
            },
            row(578., 25.),
            16.,
            GOLD,
        );
    }
}
