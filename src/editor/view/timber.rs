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
    true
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
