use super::*;

type Draw<'a> = dyn FnMut(Quad, Rect, Material, f32) + 'a;

// Geometry uses the original eye-relative origin (floor at -1) shifted
// by the surface elevation. Keep the authored UV scale on partial faces.
impl View<'_> {
    pub(super) fn structure(
        &self,
        lens: &projection::Projection,
        p: Point,
        level: Level,
        cell: Cell,
        draw: &mut Draw<'_>,
    ) {
        let map = self.map;
        let [x, z] = p.map(|v| v as f32);
        let surface = cell.surface;
        let ground = map.ground(level, p);
        let base = map.low(level, p, cell) - 1.;
        let cap = map.cap(level, p, cell) - 1.;
        let floor = map.floor_art(level, p, cell);
        let uv = if self.camera.level == level {
            self.tile_uv(p, floor)
        } else {
            self.lib.animated(floor, self.time)
        };
        let plane = |y| {
            [
                [x - 0.5, y, z - 0.5],
                [x + 0.5, y, z - 0.5],
                [x - 0.5, y, z + 0.5],
                [x + 0.5, y, z + 0.5],
            ]
        };
        if let Some(r) = surface.incline {
            let [dx, dz] = DIRECTIONS[r.direction as usize].map(|n| n as f32);
            let point = |u: f32, v: f32, h: f32| {
                [
                    x + dx * (v - 0.5) - dz * u,
                    base + h,
                    z + dz * (v - 0.5) + dx * u,
                ]
            };
            let span = |v, h| [point(-0.5, v, h), point(0.5, v, h)];
            let count = if r.stairs { 4 } else { 1 };
            for i in 0..count {
                let a = i as f32 / count as f32;
                let b = (i + 1) as f32 / count as f32;
                let [tl, tr] = span(b, b * 0.75);
                let [bl, br] = span(a, a * 0.75);
                let [l, r] = if count == 1 {
                    [bl, br]
                } else {
                    span(a, b * 0.75)
                };
                let part = rect(uv.x, uv.y + (1. - b) * uv.h, uv.w, uv.h * (b - a));
                draw([tl, tr, l, r], part, Material::Floor, 1.04);
                if count != 1 {
                    // The lip stays visible even when looking up at the risers.
                    let mat = if dx == 0. {
                        Material::WallZ
                    } else {
                        Material::WallX
                    };
                    if self.angle == Perspective::TopDown {
                        let [left, right] = span(a + 0.046, b * 0.75 + 0.005);
                        draw(
                            [left, right, l, r],
                            rect(part.x, part.y, part.w, part.h * 0.2),
                            Material::Floor,
                            2.85,
                        );
                    }
                    let [ml, mr] = span(a, b * 0.75 - 0.036);
                    draw(
                        [l, r, ml, mr],
                        rect(part.x, part.y, part.w, part.h * 0.2),
                        mat,
                        2.4,
                    );
                    draw([ml, mr, bl, br], part, mat, 1.05);
                }
            }
        } else {
            let mut quad = plane(surface.base(level) - 1.);
            for (v, h) in quad.iter_mut().zip(ground.0) {
                v[1] += h;
            }
            draw(quad, uv, self.ground_material(level, p, &cell, floor), 0.88);
            if let Some(basin) = map.water_at(level, p) {
                let h = basin.level() - 1.;
                let depths = basin.depths(p, ground.0, surface.base(level));
                draw(
                    plane(h),
                    uv,
                    Material::Water(depths),
                    if cap.is_finite() { 0.45 } else { 1. },
                );
            }
        }
        if !self.angle.orthographic() && cap.is_finite() {
            let finish = map.ceiling_at(cell).finish;
            let tile = if finish.open {
                // The next storey remains solid, even under an open roof.
                map.layers()
                    .filter(|(l, _)| *l > level)
                    .find_map(|(l, cells)| cells.get(&p).map(|&above| map.floor_art(l, p, above)))
                    .unwrap_or(finish.tile)
            } else {
                finish.tile
            };
            draw(plane(cap), self.lib.uv(tile, 0), Material::Ceiling, 0.72);
            if cap - base >= 2.5 && surface.incline.is_none() {
                for east in [false, true] {
                    if !finish.runs(p, east) {
                        continue;
                    }
                    let at = |u: f32, v: f32, y: f32| {
                        if east {
                            [x + v, y, z + u]
                        } else {
                            [x + u, y, z + v]
                        }
                    };
                    let bottom = cap
                        - if east && finish.beams == ceiling::Beams::Crossed {
                            0.20
                        } else {
                            0.18
                        };
                    let uv = self.lib.uv(finish.beam_tile, 0);
                    for u in [-0.1, 0.1] {
                        draw(
                            [
                                at(u, -0.5, cap),
                                at(u, 0.5, cap),
                                at(u, -0.5, bottom),
                                at(u, 0.5, bottom),
                            ],
                            uv,
                            if east {
                                Material::WallZ
                            } else {
                                Material::WallX
                            },
                            1.52,
                        );
                    }
                    draw(
                        [
                            at(-0.1, -0.5, bottom),
                            at(0.1, -0.5, bottom),
                            at(-0.1, 0.5, bottom),
                            at(0.1, 0.5, bottom),
                        ],
                        uv,
                        Material::Ceiling,
                        1.1,
                    );
                    // Close exposed ends where a run meets a different finish or height.
                    for dir in if east { [1, 3] } else { [0, 2] } {
                        let [dx, dz] = DIRECTIONS[dir];
                        let next = [p[0] + dx, p[1] + dz];
                        if map.layer(level).get(&next).is_some_and(|&other| {
                            let f = map.ceiling_at(other).finish;
                            other.wall.is_some()
                                || (f.runs(next, east)
                                    && f.beam_tile == finish.beam_tile
                                    && other.surface.incline.is_none()
                                    && (map.cap(level, next, other) - 1. - cap).abs() < 0.001)
                        }) {
                            continue;
                        }
                        let v = (dx + dz) as f32 * 0.5;
                        draw(
                            [
                                at(-0.1, v, cap),
                                at(0.1, v, cap),
                                at(-0.1, v, bottom),
                                at(0.1, v, bottom),
                            ],
                            rect(uv.x, uv.y, uv.w * 0.2, uv.h * 0.2),
                            if east {
                                Material::WallX
                            } else {
                                Material::WallZ
                            },
                            1.1,
                        );
                    }
                }
            }
        }
        for (dir, [di, dj]) in DIRECTIONS.into_iter().enumerate() {
            let n = [p[0] + di, p[1] + dj];
            let near = map.layer(level).get(&n);
            let wall = near.and_then(|c| c.wall);
            let id = wall.unwrap_or(WALL);
            let mat = if di == 0 {
                Material::WallZ
            } else {
                Material::WallX
            };
            let uv = self.lib.uv(id, 0);
            let at = |u: f32, h: f32| {
                [
                    x + di as f32 * 0.5 + dj as f32 * (0.5 - u),
                    h,
                    z + dj as f32 * 0.5 - di as f32 * (0.5 - u),
                ]
            };
            let [mx, _, mz] = at(0.5, 0.);
            let mut openings: Vec<_> = map
                .layers()
                .filter_map(|(l, _)| map.span(l, n, mx, mz))
                .collect();
            openings.sort_by_key(|s| s.level);
            let low = map.floor_at(level, p, cell, mx - x, mz - z) - 1.;
            let far = lens.axis[0] * di as f32 + lens.axis[1] * dj as f32 > 0.;
            let obstructed = lens.ortho && wall.is_some() && lens.obstructs(mx, mz, low, low + 2.5);
            let cut = lens.ortho && (!map.visual.outdoors || obstructed);
            let upper = if cut && (cap.is_finite() || openings.is_empty()) {
                cap.min(low + if far && !obstructed { 1.82 } else { 0.3 })
            } else if cap.is_finite() {
                cap
            } else if wall.is_none() && !openings.is_empty() {
                f32::INFINITY
            } else {
                low + 2.5
            };
            // Expose a shallow stone sill on the cut edge. No change to
            // the spans used for movement, headroom, light or sound.
            if cut && openings.is_empty() && (!map.visual.outdoors || wall.is_some()) {
                let rim = |u, h| {
                    let [x, y, z] = at(u, h);
                    [x + di as f32 * 0.22, y, z + dj as f32 * 0.22]
                };
                draw(
                    [at(0., upper), at(1., upper), rim(0., upper), rim(1., upper)],
                    rect(uv.x, uv.y, uv.w, uv.h * 0.22),
                    Material::Floor,
                    1.23,
                );
                if !far {
                    draw(
                        [
                            rim(0., upper),
                            rim(1., upper),
                            rim(0., low - 0.45),
                            rim(1., low - 0.45),
                        ],
                        uv,
                        mat,
                        0.63,
                    );
                }
            }
            let edge = cell.edges[dir].kind();
            let opposite = near.map_or(CellEdge::default(), |c| c.edges[(dir + 2) % 4]);
            let tiles = if cell.edges[dir] == CellEdge::default() {
                opposite.tiles()
            } else {
                cell.edges[dir].tiles()
            };
            // Give rails a narrow top edge as well as an upright face.
            let board_face = |[a, b, c, d]: Quad, id, draw: &mut Draw<'_>| {
                let uv = self.lib.uv(id, 0);
                if self.angle == Perspective::TopDown {
                    let inset =
                        |[x, y, z]: [f32; 3]| [x - 0.11 * di as f32, y, z - 0.11 * dj as f32];
                    draw(
                        [a, b, inset(a), inset(b)],
                        rect(uv.x, uv.y, uv.w, uv.h * 0.12),
                        Material::Floor,
                        1.5,
                    );
                }
                draw([a, b, c, d], uv, mat, 1.5);
            };
            if edge.solid() && surface.incline.is_none() {
                let point = |u, h: f32| {
                    let [vx, _, vz] = at(u, 0.);
                    at(u, map.floor_at(level, p, cell, vx - x, vz - z) - 1. + h)
                };
                let mut board = |l, r, b, t, id| {
                    board_face(
                        [point(l, t), point(r, t), point(l, b), point(r, b)],
                        id,
                        draw,
                    )
                };
                match edge {
                    Boundary::LowWall => board(0., 1., 0., 0.78, tiles.boards),
                    Boundary::Fence => {
                        for b in [0.22, 0.76] {
                            board(0., 1., b, b + 0.09, tiles.boards);
                        }
                        for i in 0..5 {
                            let u = (i as f32 + 0.5) / 5.;
                            board(u - 0.063, u + 0.063, 0., 1.04, tiles.posts);
                        }
                    }
                    _ => railing(tiles, &mut board),
                }
            }
            if map.visual.outdoors && wall.is_none() && openings.is_empty() {
                continue;
            }
            let cover = |mut lo: f32, hi: f32, draw: &mut Draw<'_>| {
                while lo < hi - 0.001 {
                    let h = (lo + 1.25).min(hi);
                    let part = rect(uv.x, uv.y, uv.w, uv.h * (h - lo) / 1.25);
                    draw(
                        [at(0., h), at(1., h), at(0., lo), at(1., lo)],
                        part,
                        mat,
                        1.,
                    );
                    lo = h;
                }
            };
            // Draw only intervals where the neighbouring column is solid.
            // This leaves a continuous opening between a hall and its gallery.
            let mut bottom = if map.visual.outdoors
                && surface.incline.is_none()
                && wall.is_none()
                && near.is_some()
            {
                low
            } else {
                base.min(low)
            };
            if surface.incline.is_some()
                && openings.iter().any(|s| (s.floor - 1. - low).abs() < 0.01)
            {
                bottom = low;
            }
            for s in &openings {
                let neighbor = map.layer(s.level)[&n].surface;
                let foot = neighbor.base(s.level) - 1.;
                if let Some(r) = neighbor.incline
                    && (s.floor - 1. - foot - 0.375).abs() < 0.001
                {
                    // The edge runs alongside a flight. Match its profile exactly.
                    cover(bottom, foot.min(upper), draw);
                    let count = if r.stairs { 4 } else { 1 };
                    let wood = self.lib.uv(art::PLANKS, 0);
                    let height = |u| {
                        let [x, _, z] = at(u, 0.);
                        neighbor.at(s.level, x - n[0] as f32, z - n[1] as f32) - 1.
                    };
                    let y = bottom.max(foot);
                    for k in 0..count {
                        let a = k as f32 / count as f32;
                        let b = (k + 1) as f32 / count as f32;
                        let (mut l, mut h) = (height(a), height(b));
                        if r.stairs {
                            l = l.max(h);
                            h = l;
                        }
                        if y < upper.min(l.max(h)) {
                            let part = rect(
                                wood.x + a * wood.w,
                                wood.y,
                                (b - a) * wood.w,
                                wood.h * (l.max(h) - y),
                            );
                            draw(
                                [
                                    at(a, l.min(upper).max(y)),
                                    at(b, h.min(upper).max(y)),
                                    at(a, y),
                                    at(b, y),
                                ],
                                part,
                                mat,
                                1.,
                            );
                        }
                    }
                } else {
                    cover(bottom, (s.floor - 1.).min(upper), draw);
                }
                bottom = bottom.max(s.top - 1.);
            }
            if upper.is_finite() {
                cover(bottom, upper, draw);
            } else if bottom.is_finite() && !map.visual.outdoors {
                cover(bottom, bottom + 0.25, draw);
            }
            if edge == Boundary::Auto
                && opposite.kind() == Boundary::Auto
                && surface.incline.is_none()
                && (level != 0 || !map.visual.outdoors)
                && openings
                    .iter()
                    .any(|s| s.floor < base + 0.4 && s.top > base + 1.9)
                && !openings.iter().any(|s| (s.floor - 1. - base).abs() < 0.5)
            {
                let mut board = |l, r, b, t, id| {
                    let y = base + b;
                    let h = base + t;
                    board_face([at(l, h), at(r, h), at(l, y), at(r, y)], id, draw);
                };
                railing(tiles, &mut board);
            }
        }
    }
}

fn railing(tiles: EdgeTiles, board: &mut impl FnMut(f32, f32, f32, f32, BrushId)) {
    board(0., 1., 0.67, 0.76, tiles.boards);
    board(0., 1., 0.11, 0.19, tiles.boards);
    for u in [0.08, 0.5, 0.92] {
        board(u - 0.032, u + 0.032, 0., 0.71, tiles.posts);
    }
}

#[test]
fn bridge_has_ten_railings_and_respects_manual_overrides() {
    let mut e = Editor::new();
    let boards = |e: &Editor| {
        let v = View {
            angle: Perspective::FirstPerson,
            zoom: 1.,
            lib: &e.lib,
            rules: &e.state.project.rules,
            map: e.map(),
            camera: e.camera,
            time: 0.,
            opened: &e.opened,
            preview: None,
        };
        let mut n = 0;
        for (&p, &c) in e.map().layer(1) {
            v.structure(
                &v.projection(Rect::default()),
                p,
                1,
                c,
                &mut |_, _, mat, b| {
                    if b == 1.5 && matches!(mat, Material::WallX | Material::WallZ) {
                        n += 1
                    }
                },
            );
        }
        n
    };
    e.floor_action(FloorAction::Switch(1));
    e.floor_action(FloorAction::Direction(1));
    for (edge, count) in [
        (Boundary::Auto, 50),
        (Boundary::Open, 45),
        (Boundary::LowWall, 46),
        (Boundary::Fence, 52),
        (Boundary::Rail, 50),
        (Boundary::Auto, 50),
    ] {
        e.build_region(Build::Edge(edge), [1, 7], [1, 7]);
        e.commit();
        assert_eq!(boards(&e), count);
    }
}

#[test]
fn material_boards_and_posts_use_separate_tiles_on_automatic_and_manual_edges() {
    let e = Editor::new();
    let p = [1, 7];
    let v = View {
        angle: Perspective::FirstPerson,
        zoom: 1.,
        lib: &e.lib,
        rules: &e.state.project.rules,
        map: e.map(),
        camera: e.camera,
        time: 0.,
        opened: &e.opened,
        preview: None,
    };
    let mut cell = e.map().layer(1)[&p];
    let t = EdgeTiles {
        posts: 113,
        boards: 115,
    };
    for (kind, count) in [
        (Boundary::Auto, 3),
        (Boundary::Rail, 3),
        (Boundary::Fence, 5),
        (Boundary::LowWall, 0),
    ] {
        cell.edges[1] = CellEdge::new(kind, t);
        let mut ids = vec![];
        v.structure(
            &v.projection(Rect::default()),
            p,
            1,
            cell,
            &mut |_, uv, _, power| {
                if power == 1.5 {
                    ids.push((uv.x, uv.y));
                }
            },
        );
        let uv = |id| {
            let r = e.lib.uv(id, 0);
            (r.x, r.y)
        };
        let mut expected = vec![uv(t.boards); if kind == Boundary::LowWall { 1 } else { 2 }];
        expected.extend(vec![uv(t.posts); count]);
        assert_eq!(ids, expected, "{kind:?}");
    }
}

#[test]
fn isometric_room_cuts_the_near_walls_without_editing_the_spans() {
    let e = Editor::new();
    let mut map = Map::new("Room");
    map.room(-2, -2, 2, 2);
    let mut v = View {
        lib: &e.lib,
        rules: &e.state.project.rules,
        map: &map,
        camera: Camera::default(),
        time: 0.,
        opened: &e.opened,
        preview: None,
        angle: Perspective::FirstPerson,
        zoom: 1.,
    };
    let section = |v: &View<'_>, p| {
        let mut ceiling = false;
        let mut height = 0_f32;
        v.structure(
            &v.projection(Rect::default()),
            p,
            0,
            map.cells[&p],
            &mut |quad, _, mat, _| {
                ceiling |= matches!(mat, Material::Ceiling);
                if matches!(mat, Material::WallX | Material::WallZ) {
                    for vertex in quad {
                        height = height.max(vertex[1] + 1.);
                    }
                }
            },
        );
        (ceiling, height)
    };
    let p = [-2, 0];
    let before = map.cap(0, p, map.cells[&p]);
    assert_eq!(section(&v, p), (true, before));
    v.angle = Perspective::Isometric;
    for p in [[-2, 0], [0, 2]] {
        let (ceiling, h) = section(&v, p);
        assert!(!ceiling && h > 0. && h < 0.4);
    }
    for p in [[2, 0], [0, -2]] {
        let (ceiling, h) = section(&v, p);
        assert!(!ceiling && h > 1.7 && h < before);
    }
    assert_eq!(before, map.cap(0, p, map.cells[&p]));
}
