use super::*;

type Draw<'a> = dyn FnMut(Quad, Rect, Material, f32) + 'a;

// Geometry uses the original eye-relative origin (floor at -1) shifted
// by the surface elevation. Keep the authored UV scale on partial faces.
impl View<'_> {
    pub(super) fn structure(&self, p: Point, level: Level, cell: Cell, draw: &mut Draw<'_>) {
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
            draw(quad, uv, Material::Floor, 0.88);
        }
        if cap.is_finite() {
            draw(
                plane(cap),
                self.lib.uv(art::PLANKS, 0),
                Material::Ceiling,
                0.72,
            );
            if p[0] % 2 != 0 && cap - base >= 2.5 && surface.incline.is_none() {
                beam(x, z, &mut |mut q, id, mat, f| {
                    for v in &mut q {
                        v[1] += cap - CEILING;
                    }
                    draw(q, self.lib.uv(id, 0), mat, f);
                    [[0.; 4]; 2]
                });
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
            let upper = if cap.is_finite() {
                cap
            } else if wall.is_none() && !openings.is_empty() {
                f32::INFINITY
            } else {
                low + 2.5
            };
            let edge = cell.edges[dir];
            let opposite = near.map_or(Boundary::Auto, |c| c.edges[(dir + 2) % 4]);
            if edge.solid() && surface.incline.is_none() {
                let point = |u, h: f32| {
                    let [vx, _, vz] = at(u, 0.);
                    at(u, map.floor_at(level, p, cell, vx - x, vz - z) - 1. + h)
                };
                let mut board = |l, r, b, t, id| {
                    draw(
                        [point(l, t), point(r, t), point(l, b), point(r, b)],
                        self.lib.uv(id, 0),
                        mat,
                        1.5,
                    )
                };
                match edge {
                    Boundary::LowWall => board(0., 1., 0., 0.78, WALL),
                    Boundary::Fence => {
                        for b in [0.22, 0.76] {
                            board(0., 1., b, b + 0.09, 211);
                        }
                        for i in 0..5 {
                            let u = (i as f32 + 0.5) / 5.;
                            board(u - 0.063, u + 0.063, 0., 1.04, art::PLANKS);
                        }
                    }
                    _ => railing(&mut |l, r, b, t| board(l, r, b, t, art::PLANKS)),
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
            }
            if edge == Boundary::Auto
                && opposite == Boundary::Auto
                && surface.incline.is_none()
                && (level != 0 || !map.visual.outdoors)
                && openings
                    .iter()
                    .any(|s| s.floor < base + 0.4 && s.top > base + 1.9)
                && !openings.iter().any(|s| (s.floor - 1. - base).abs() < 0.5)
            {
                let wood = self.lib.uv(art::PLANKS, 0);
                let mut board = |l, r, b, t| {
                    let y = base + b;
                    let h = base + t;
                    draw([at(l, h), at(r, h), at(l, y), at(r, y)], wood, mat, 1.5);
                };
                railing(&mut board);
            }
        }
    }
}

fn railing(board: &mut impl FnMut(f32, f32, f32, f32)) {
    board(0., 1., 0.67, 0.76);
    board(0., 1., 0.11, 0.19);
    for u in [0.08, 0.5, 0.92] {
        board(u - 0.032, u + 0.032, 0., 0.71);
    }
}

#[test]
fn bridge_has_ten_railings_and_respects_manual_overrides() {
    let mut e = Editor::new();
    let boards = |e: &Editor| {
        let v = View {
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
            v.structure(p, 1, c, &mut |_, _, mat, b| {
                if b == 1.5 && matches!(mat, Material::WallX | Material::WallZ) {
                    n += 1
                }
            });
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
