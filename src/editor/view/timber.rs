use super::*;

// An outdoor linked door in the middle of a solid timber facade gets a
// gable and eaves derived from its footprint. The building remains editable
// with ordinary wall tiles. A broken footprint falls back to a plain gate.
pub(super) fn entrance(
    p: Point,
    cells: &Cells,
    horizontal: bool,
    facade: Facade,
    draw: &mut DrawFace<'_>,
) -> bool {
    let tiles = facade.tiles;
    let axis = if horizontal { [0, 1] } else { [1, 0] };
    let timber = |u: i32, d: i32| {
        let q = [
            p[0] + axis[0] * d + axis[1] * u,
            p[1] + axis[1] * d + axis[0] * u,
        ];
        cells.get(&q).is_some_and(|c| {
            c.wall == Some(TIMBER) || (facade.entrance == Entrance::Timber && c.wall.is_some())
        })
    };
    let Some(dir) = facade
        .facing
        .map(|d| if d == 0 || d == 3 { 1 } else { -1 })
        .or_else(|| [1, -1].into_iter().find(|d| timber(0, *d)))
    else {
        return false;
    };
    let width = (1..=6)
        .take_while(|i| timber(*i, 0) && timber(-*i, 0))
        .count() as i32;
    let depth = (1..=12)
        .take_while(|d| (-width..=width).all(|u| timber(u, *d * dir)))
        .count() as i32;
    if width < 1 || depth < 1 {
        return false;
    }
    let at = |u: f32, h: f32, d: f32| {
        let d = d * dir as f32;
        let [a, b] = axis.map(|v| v as f32);
        [p[0] as f32 + a * d + b * u, h, p[1] as f32 + b * d + a * u]
    };
    let front = if horizontal {
        Material::WallZ
    } else {
        Material::WallX
    };
    let side = if horizontal {
        Material::WallX
    } else {
        Material::WallZ
    };
    let half = width as f32 + 0.5;
    let pitch = if facade.roof == Roof::Gable {
        0.66 + f32::from(facade.rise) * 0.25 / half
    } else {
        0.
    };
    let ridge = 1.5 + half * pitch;
    let height = |u: f32| ridge - u.abs() * pitch;
    let back = depth as f32 + 0.5;
    for sign in [-1., 1.] {
        if facade.roof == Roof::None {
            break;
        }
        for i in 0..=width {
            let a = sign * i as f32;
            let b = sign * (i as f32 + 1.).min(half);
            if pitch > 0. {
                for d in [-0.5, back] {
                    draw(
                        [
                            at(a, height(a), d),
                            at(b, height(b), d),
                            at(a, 1.49, d),
                            at(b, 1.49, d),
                        ],
                        tiles.gable,
                        front,
                        0.86,
                    );
                }
            }
            let edge = if i == width { b + sign * 0.22 } else { b };
            for j in 0..=depth {
                let l = if j == 0 { -0.82 } else { j as f32 - 0.5 };
                let r = if j == depth {
                    back + 0.26
                } else {
                    j as f32 + 0.5
                };
                draw(
                    [
                        at(a, height(a), l),
                        at(a, height(a), r),
                        at(edge, height(edge), l),
                        at(edge, height(edge), r),
                    ],
                    tiles.roof,
                    Material::Floor,
                    0.81,
                );
            }
            for d in [-0.82, back + 0.26] {
                draw(
                    [
                        at(a, height(a), d),
                        at(edge, height(edge), d),
                        at(a, height(a) - 0.13, d),
                        at(edge, height(edge) - 0.13, d),
                    ],
                    tiles.trim,
                    front,
                    1.,
                );
            }
        }
        let u = sign * (half + 0.22);
        draw(
            [
                at(u, height(u), -0.82),
                at(u, height(u), back + 0.26),
                at(u, height(u) - 0.13, -0.82),
                at(u, height(u) - 0.13, back + 0.26),
            ],
            tiles.trim,
            side,
            1.,
        );
    }
    decorate(p, cells, horizontal, facade, dir, width, ridge, pitch, draw);
    true
}

// A section owns the roof. Door trim is confined to the gap between the
// nearest corners or other doors and never searches for a solid backing row.
pub(super) fn doorway(
    p: Point,
    cells: &Cells,
    horizontal: bool,
    facade: Facade,
    s: &construction::Section,
    draw: &mut DrawFace<'_>,
) {
    let dir = if facade.facing.unwrap_or(s.front) == 0 || facade.facing.unwrap_or(s.front) == 3 {
        1
    } else {
        -1
    };
    let axis = usize::from(!horizontal);
    let width = (1..=6)
        .take_while(|i| {
            [-1, 1].into_iter().all(|sign| {
                let mut q = p;
                q[axis] += sign * i;
                s.contains(q) && cells.get(&q).is_some_and(|c| c.wall.is_some())
            })
        })
        .count() as i32;
    let mut f = facade;
    if width == 0 {
        f.windows = Feature::Off;
        f.sign = Feature::Off;
    }
    // A centred gable has room for the hanging sign over the entrance.
    let half = (s.max[axis] - s.min[axis] + 1) as f32 * 0.5;
    let pitch = if axis == usize::from(s.front % 2 != 0) && 2 * p[axis] == s.min[axis] + s.max[axis]
    {
        roof_pitch(s, half)
    } else {
        0.
    };
    decorate(
        p,
        cells,
        horizontal,
        f,
        dir,
        width,
        1.5 + half * pitch,
        pitch,
        draw,
    );
}

fn decorate(
    p: Point,
    cells: &Cells,
    horizontal: bool,
    facade: Facade,
    dir: i32,
    width: i32,
    ridge: f32,
    pitch: f32,
    draw: &mut DrawFace<'_>,
) {
    let tiles = facade.tiles;
    let axis = if horizontal { [0, 1] } else { [1, 0] };
    let front = if horizontal {
        Material::WallZ
    } else {
        Material::WallX
    };
    let half = width as f32 + 0.5;
    let at = |u: f32, h: f32, d: f32| {
        let d = d * dir as f32;
        let [a, b] = axis.map(|v| v as f32);
        [p[0] as f32 + a * d + b * u, h, p[1] as f32 + b * d + a * u]
    };
    let mut panel = |a, b, y, h, d, id, brightness| {
        draw(
            [at(a, h, d), at(b, h, d), at(a, y, d), at(b, y, d)],
            id,
            front,
            brightness,
        );
    };
    panel(-0.5, 0.5, 1., 1.5, -0.5, tiles.timber, 1.);
    panel(-half, half, 1.38, 1.55, -0.52, tiles.trim, 0.88);
    if pitch > 0. {
        panel(-0.08, 0.08, 1.5, ridge, -0.53, tiles.trim, 1.);
    }
    panel(-0.68, 0.68, 0.98, 1.18, -0.6, tiles.trim, 1.);
    // A cask beside the entry marks an inn. Reuse the catalog mug as its sign.
    if facade.sign.enabled((-width..=width).any(|u| {
        let q = [
            p[0] - axis[0] * dir + axis[1] * u,
            p[1] - axis[1] * dir + axis[0] * u,
        ];
        cells.get(&q).is_some_and(|c| c.object == Some(469))
    })) {
        // On a low or flat roof, hang the sign beside the door instead of across it.
        let (offset, drop) = if ridge < 2.51 { (-1., 1.15) } else { (0., 0.) };
        panel(
            offset - 0.46,
            offset + 0.46,
            1.59 - drop,
            2.51 - drop,
            -0.62,
            tiles.trim,
            1.2,
        );
        panel(
            offset - 0.42,
            offset + 0.42,
            1.64 - drop,
            2.46 - drop,
            -0.64,
            tiles.board,
            1.15,
        );
        panel(
            offset - 0.38,
            offset + 0.38,
            1.67 - drop,
            2.43 - drop,
            -0.66,
            tiles.sign,
            2.,
        );
    }
    for s in [-1., 1.] {
        panel(0.46 * s, 0.59 * s, -1., 1., -0.57, tiles.trim, 1.);
        if facade.windows.enabled(width >= 2) {
            let u = (half - 0.54) * s;
            panel(u - 0.38, u + 0.38, -0.32, 0.67, -0.52, tiles.trim, 1.);
            panel(u - 0.31, u + 0.31, -0.25, 0.60, -0.53, tiles.window, 1.45);
            if tiles.lit {
                for du in [-0.092, 0.092] {
                    for v in [0.06, 0.29] {
                        panel(
                            u + du - 0.073,
                            u + du + 0.073,
                            v - 0.095,
                            v + 0.095,
                            -0.54,
                            tiles.panes,
                            2.8,
                        );
                    }
                }
            }
            panel(u - 0.42, u + 0.42, -0.34, -0.25, -0.59, tiles.sill, 1.3);
        }
    }
}

#[test]
fn material_defaults_and_custom_tiles_reach_each_timber_face() {
    let map = Map::valley();
    let mut f = Facade::default();
    let emitted = |f| {
        let mut ids = BTreeSet::new();
        assert!(entrance(
            [6, 2],
            &map.cells,
            false,
            f,
            &mut |_, id, _, _| {
                ids.insert(id);
                [[0.; 4]; 2]
            }
        ));
        ids
    };
    assert_eq!(
        emitted(f),
        BTreeSet::from([67, 105, 191, 211, 252, 447, 690])
    );
    f.tiles = HouseTiles {
        roof: 113,
        gable: 115,
        timber: 116,
        trim: 223,
        window: 155,
        panes: 114,
        sill: 207,
        sign: 427,
        board: 208,
        ..Default::default()
    };
    assert_eq!(
        emitted(f),
        BTreeSet::from([113, 114, 115, 116, 155, 207, 208, 223, 427])
    );
    f.tiles.lit = false;
    f.roof = Roof::Flat;
    assert_eq!(
        emitted(f),
        BTreeSet::from([113, 116, 155, 207, 208, 223, 427])
    );
    f.windows = Feature::Off;
    f.sign = Feature::Off;
    f.roof = Roof::None;
    assert_eq!(emitted(f), BTreeSet::from([116, 223]));
}

fn roof_pitch(s: &construction::Section, half: f32) -> f32 {
    if s.roof == Roof::Gable {
        (0.66 * half + f32::from(s.rise) * 0.25).clamp(0.25, 5.) / half
    } else {
        0.
    }
}

// At an L the hall's end square carries both slopes. Measure u and v
// from the inside corner, toward the outer eaves. The crease u = v runs
// up the valley to the ridge, then down the hip to the outside corner.
fn elbow_tile(
    s: &construction::Section,
    p: Point,
    joint: &construction::RoofJoint,
    draw: &mut DrawFace<'_>,
) -> bool {
    let a = usize::from(s.front % 2 != 0);
    let b = 1 - a;
    let width = s.max[a] - s.min[a] + 1;
    let u = if joint.side < 0 {
        p[a] - s.min[a]
    } else {
        s.max[a] - p[a]
    };
    let v = width
        - 1
        - if joint.end < 0 {
            p[b] - s.min[b]
        } else {
            s.max[b] - p[b]
        };
    if v < 0 {
        return false;
    }
    let half = width as f32 * 0.5;
    let pitch = roof_pitch(s, half);
    let vertex = |x: f32, z: f32| {
        let mut point = [0.; 3];
        point[a * 2] = p[a] as f32 - joint.side as f32 * (x - u as f32 - 0.5);
        point[b * 2] = p[b] as f32 + joint.end as f32 * (z - v as f32 - 0.5);
        point[1] = 1.52 + (half - (x.max(z) - half).abs()) * pitch;
        point
    };
    let cuts = |i: i32| {
        let l = i as f32;
        let r = l + if i == width - 1 { 1.18 } else { 1. };
        [l, half.clamp(l, r), r]
    };
    for x in cuts(u).windows(2).filter(|t| t[0] < t[1]) {
        for z in cuts(v).windows(2).filter(|t| t[0] < t[1]) {
            // The renderer splits quads between vertices 1 and 2. Align
            // that diagonal with the fold, including odd-width ridge tiles.
            let mut quad = [
                vertex(x[0], z[1]),
                vertex(x[0], z[0]),
                vertex(x[1], z[1]),
                vertex(x[1], z[0]),
            ];
            // Follow the direction of the boards on each arm.
            if x == z {
                // Mirror the texture across the diagonal. Repeat the last
                // vertex to submit a single triangle through the quad API.
                let [l, near, far, r] = quad;
                for tip in [l, r] {
                    draw([tip, near, far, near], s.tiles.roof, Material::Floor, 0.86);
                }
            } else {
                if z[0] >= x[1] {
                    quad.swap(1, 2);
                }
                draw(quad, s.tiles.roof, Material::Floor, 0.86);
            }
        }
    }
    let mut trim = |axis: usize, l: [f32; 3], r: [f32; 3]| {
        let lower = |[x, y, z]: [f32; 3]| [x, y - 0.13, z];
        draw(
            [l, r, lower(l), lower(r)],
            s.tiles.trim,
            if axis == 0 {
                Material::WallX
            } else {
                Material::WallZ
            },
            1.,
        );
    };
    let (x, z) = (cuts(u), cuts(v));
    if u == width - 1 {
        trim(a, vertex(x[2], z[0]), vertex(x[2], z[2]));
    }
    if v == width - 1 {
        trim(b, vertex(x[0], z[2]), vertex(x[2], z[2]));
    }
    true
}

// Emit only the roof directly above this tile. Neighbouring footprints share
// an exact edge. Split the centre tile on odd widths to preserve the ridge.
pub(super) fn roof_tile(
    map: &Map,
    s: &construction::Section,
    p: Point,
    joint: Option<&construction::RoofJoint>,
    draw: &mut DrawFace<'_>,
) {
    let mut joined_end = 0;
    if let Some(j) = joint {
        if map.sections[j.hall] == *s {
            if elbow_tile(s, p, j, draw) {
                return;
            }
        } else {
            joined_end = -j.side;
        }
    }
    let a = usize::from(s.front % 2 != 0);
    let b = 1 - a;
    let mid = (s.min[a] + s.max[a]) as f32 * 0.5;
    let half = (s.max[a] - s.min[a] + 1) as f32 * 0.5;
    let pitch = roof_pitch(s, half);
    let at = |u: f32, h: f32, v: f32| if a == 0 { [u, h, v] } else { [v, h, u] };
    let front = if a == 0 {
        Material::WallZ
    } else {
        Material::WallX
    };
    let side = if a == 0 {
        Material::WallX
    } else {
        Material::WallZ
    };
    let height = |u: f32| 1.52 + (half - (u - mid).abs()) * pitch;
    let exposed = |axis: usize, d: i32| {
        let mut q = p;
        q[axis] += d;
        !s.contains(q) && map.section(q).is_none()
    };
    let edge =
        |axis: usize, d: i32| p[axis] as f32 + d as f32 * if exposed(axis, d) { 0.68 } else { 0.5 };
    let (left, right) = (edge(a, -1), edge(a, 1));
    let (near, far) = (edge(b, -1), edge(b, 1));
    // Mitre the two overhangs outside the inside corner as well. Each
    // eave stops at the diagonal instead of crossing the other fascia.
    let mitre = joint.and_then(|j| {
        let (across, along, other) = if joined_end == 0 {
            (j.side, j.end, &map.sections[j.wing])
        } else {
            (-j.end, joined_end, &map.sections[j.hall])
        };
        let u = mid + across as f32 * half;
        let v = if along < 0 {
            other.max[b] as f32 + 0.5
        } else {
            other.min[b] as f32 - 0.5
        };
        (p[a] as f32 + across as f32 * 0.5 == u && p[b] as f32 + along as f32 * 0.5 == v)
            .then_some((u, v, along))
    });
    let limits = |u: f32| {
        if let Some((_, v, along)) = mitre
            && (u - mid).abs() > half
        {
            if along < 0 {
                return (v + 0.18, far);
            }
            return (near, v - 0.18);
        }
        (near, far)
    };
    let mut slope = |l: f32, r: f32| {
        let (lo, hi) = (height(l), height(r));
        draw(
            [
                at(l, lo, limits(l).0),
                at(l, lo, limits(l).1),
                at(r, hi, limits(r).0),
                at(r, hi, limits(r).1),
            ],
            s.tiles.roof,
            Material::Floor,
            0.86,
        );
        for (d, v) in [(-1, near), (1, far)] {
            if d == joined_end {
                continue;
            }
            if (d < 0 && p[b] == s.min[b]) || (d > 0 && p[b] == s.max[b]) {
                // Even touching roofs can have different heights. Close each
                // gable just inside its boundary, but omit the shared eave.
                let face = p[b] as f32 + d as f32 * 0.499;
                if pitch > 0. {
                    draw(
                        [
                            at(l, lo, face),
                            at(r, hi, face),
                            at(l, 1.49, face),
                            at(r, 1.49, face),
                        ],
                        s.tiles.gable,
                        front,
                        0.85,
                    );
                }
                if !exposed(b, d) {
                    continue;
                }
                draw(
                    [
                        at(l, lo, v),
                        at(r, hi, v),
                        at(l, lo - 0.13, v),
                        at(r, hi - 0.13, v),
                    ],
                    s.tiles.trim,
                    front,
                    1.,
                );
            }
        }
    };
    if let Some((u, _, _)) = mitre {
        slope(left, u);
        slope(u, right);
    } else if left < mid && mid < right && pitch > 0. {
        slope(left, mid);
        slope(mid, right);
    } else {
        slope(left, right);
    }
    for (d, u) in [(-1, left), (1, right)] {
        if exposed(a, d) {
            let h = height(u);
            let (near, far) = limits(u);
            draw(
                [
                    at(u, h, near),
                    at(u, h, far),
                    at(u, h - 0.13, near),
                    at(u, h - 0.13, far),
                ],
                s.tiles.trim,
                side,
                1.,
            );
        }
    }
}

// A wall normally gets its visible face from the adjacent walking surface.
// Outside a raised room there is no neighbouring upper floor to draw it.
pub(super) fn upper_walls(
    map: &Map,
    s: &construction::Section,
    p: Point,
    top: Level,
    draw: &mut DrawFace<'_>,
) {
    for [dx, dz] in DIRECTIONS {
        let q = [p[0] + dx, p[1] + dz];
        if s.contains(q) {
            continue;
        }
        let point = |u: f32, y: f32| {
            [
                p[0] as f32 + 0.5 * dx as f32 + u * dz as f32,
                y,
                p[1] as f32 + 0.5 * dz as f32 + u * dx as f32,
            ]
        };
        for l in 1..=top {
            let cells = map.layer(l);
            if cells.contains_key(&q) {
                continue;
            }
            let id = match cells.get(&p) {
                Some(c) => c.wall,
                None => Some(map.cells[&p].wall.unwrap_or(TIMBER)),
            };
            if let Some(tile) = id {
                let y = 1.5 + f32::from(l - top) * STOREY;
                draw(
                    [
                        point(-0.5, y),
                        point(0.5, y),
                        point(-0.5, y - STOREY),
                        point(0.5, y - STOREY),
                    ],
                    tile,
                    if dx == 0 {
                        Material::WallZ
                    } else {
                        Material::WallX
                    },
                    1.,
                );
            }
        }
    }
}

#[test]
fn construction_elbow_has_a_continuous_valley_and_only_two_gables() {
    let mut map = Map::valley();
    // The starter uses the same wood on the gables and the roof. Assign
    // distinct identifiers so we can check the faces separately.
    for s in &mut map.sections {
        s.tiles.gable = 115;
    }
    let joints = map.roof_joints();
    assert_eq!(joints.len(), 1);
    let mut seam = [Vec::new(), Vec::new()];
    let mut valley = Vec::new();
    let mut ends = [false; 2];
    for (i, s) in map.sections.iter().enumerate() {
        for p in s.points() {
            roof_tile(&map, s, p, joints.first(), &mut |quad, id, _, _| {
                for [x, y, z] in quad {
                    if id == s.tiles.gable {
                        assert!(if i == 0 { z > 4.49 } else { x < 1.51 });
                        ends[i] = true;
                    }
                    if id == s.tiles.roof && x == 5.5 && z <= -0.5 {
                        seam[i].push([z, y]);
                    }
                    if id == s.tiles.roof && x + z == 5. && (5.5..=7.5).contains(&x) {
                        valley.push((x, y));
                    }
                }
                [[0.; 4]; 2]
            });
        }
    }
    for points in &mut seam {
        points.sort_by(|a, b| a.partial_cmp(b).unwrap());
        points.dedup();
    }
    assert_eq!(ends, [true, true]);
    assert_eq!(seam[0].len(), 5);
    assert_eq!(seam[0], seam[1]);
    for i in 0..=2 {
        assert!(
            valley
                .iter()
                .any(|&(x, y)| x == 5.5 + i as f32 && (y - 1.52 - 0.66 * i as f32).abs() < 0.0001)
        );
    }
}

#[test]
fn construction_back_to_back_roofs_stop_at_the_shared_wall() {
    let mut e = Editor::new();
    e.new_blank_project();
    e.map_mut().visual.outdoors = true;
    e.map_mut().room(-5, -2, 5, 10);
    for (z, dir) in [(0, 0), (4, 2)] {
        e.direction = dir;
        e.build_region(Build::Site(construction::Kind::House), [-2, z], [2, z + 3]);
        e.commit();
    }
    assert_eq!(e.map().sections.len(), 2);
    for (i, s) in e.map().sections.iter().enumerate() {
        let mut extent = [f32::INFINITY, f32::NEG_INFINITY];
        for p in s.points() {
            roof_tile(e.map(), s, p, None, &mut |quad, id, _, _| {
                if id == s.tiles.roof {
                    for [_, _, z] in quad {
                        extent[0] = extent[0].min(z);
                        extent[1] = extent[1].max(z);
                    }
                }
                [[0.; 4]; 2]
            });
        }
        assert_eq!(extent[1 - i], 3.5);
    }
}
