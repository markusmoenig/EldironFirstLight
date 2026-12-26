//! Small, fixed meshes built once from the active atlas. Local +Z is the
//! front of the artwork. Placement and collision still belong to the tile.
use super::*;
mod fixtures;
mod furniture;

// Brush-local UVs are fractions of a frame on either native art sheet.
fn part(tile: Rect, [u, v, w, h]: [f32; 4]) -> Rect {
    rect(
        tile.x + tile.w * u,
        tile.y + tile.h * v,
        tile.w * w,
        tile.h * h,
    )
}

pub(in crate::editor) struct Mesh {
    faces: Vec<(Quad, Rect, Material, f32)>,
}

pub(in crate::editor) fn build(lib: &Library) -> BTreeMap<BrushId, Mesh> {
    let mut meshes = BTreeMap::new();
    for id in [
        312, 313, 681, 641, 468, 469, 470, 508, 708, 709, 22, 42, 509, 28, 363, 438, 475, 551, 553,
        682, 710, 712, 713, TORCH, 311, FIREPLACE,
    ] {
        let mut mesh = Mesh { faces: Vec::new() };
        match id {
            312 | 313 | 681 | 641 => mesh.stone(lib, id),
            468 | 469 | 470 | 508 | 708 | 709 => mesh.cask(lib, id),
            22 | 42 => mesh.rock(lib, id),
            509 => mesh.sack(lib),
            TORCH | 311 | FIREPLACE => mesh.fixture(lib, id),
            _ => mesh.furniture(lib, id),
        }
        meshes.insert(id, mesh);
    }
    meshes
}

impl Mesh {
    // Trace the crown a row at a time. Adjacent rows of equal width form
    // a single band. The ledges on each step close the pixel silhouette.
    fn stone(&mut self, lib: &Library, id: BrushId) {
        let front = lib.uv(id, 0);
        let back = lib.uv(if id == 641 { 641 } else { 313 }, 0);
        let scale = 0.8 / front.h;
        let at = |u: f32, v: f32, z: f32| [(u - front.w / 2.) * scale, (front.h - v) * scale, z];
        let mut previous = None;
        let span = |j: u32| {
            let opaque =
                |&i: &u32| lib.pixels.get_pixel(front.x as u32 + i, front.y as u32 + j)[3] >= 128;
            let cols = 0..front.w as u32;
            Some((
                cols.clone().find(opaque)? as f32,
                (cols.rev().find(opaque)? + 1) as f32,
            ))
        };
        let mut row = 0;
        let depth = if id == 641 { 0.065 } else { 0.105 };
        while row < front.h as u32 {
            let Some((l, r)) = span(row) else {
                row += 1;
                previous = None;
                continue;
            };
            let top = row as f32;
            row += 1;
            while row < front.h as u32 && span(row) == Some((l, r)) {
                row += 1;
            }
            let bottom = row as f32;
            for (z, tile, light) in [(depth, front, 1.), (-depth, back, 0.89)] {
                self.faces.push((
                    [
                        at(l, top, z),
                        at(r, top, z),
                        at(l, bottom, z),
                        at(r, bottom, z),
                    ],
                    rect(tile.x + l, tile.y + top, r - l, bottom - top),
                    Material::Solid,
                    light,
                ));
            }
            // The plain stone on the rear provides unlettered edge pixels.
            let edge = part(lib.uv(313, 0), [0.28, 0.38, 0.25, 0.5]);
            for x in [l, r] {
                self.faces.push((
                    [
                        at(x, top, -depth),
                        at(x, top, depth),
                        at(x, bottom, -depth),
                        at(x, bottom, depth),
                    ],
                    rect(edge.x, edge.y + top * 0.5, edge.w, (bottom - top) * 0.5),
                    Material::Solid,
                    0.78,
                ));
            }
            let cap_light = if previous.is_none() { 1. } else { 0.66 };
            let (a, b) = previous.unwrap_or(((l + r) * 0.5, (l + r) * 0.5));
            for (u, v) in [(l, a), (b, r)] {
                if u != v {
                    self.faces.push((
                        [
                            at(u, top, -depth),
                            at(v, top, -depth),
                            at(u, top, depth),
                            at(v, top, depth),
                        ],
                        rect(edge.x, edge.y, (v - u).abs(), edge.w),
                        Material::Solid,
                        cap_light,
                    ));
                }
            }
            previous = Some((l, r));
        }
    }

    fn cask(&mut self, lib: &Library, id: BrushId) {
        let upright = matches!(id, 708 | 470);
        // The Cask tile shows the long side. The round barrel tiles show
        // the end, so wrap the standing cask's banded wood around them.
        let broadside = id == 508;
        let wood = lib.uv(if broadside { 508 } else { 708 }, 0);
        let lid = lib.uv(
            match id {
                708 => 470,
                508 => 469,
                _ => id,
            },
            0,
        );
        let radius = if upright { 0.35 } else { 0.39 };
        let half = if upright { 0.40 } else { 0.41 };
        let at = |[u, v]: [f32; 2], t: f32, r: f32| {
            if upright {
                [u * r, (1. + t) * half, v * r]
            } else if broadside {
                [t * half, radius - v * r, u * r]
            } else {
                [u * r, radius - v * r, t * half]
            }
        };
        // The metal bands bulge slightly beyond the wooden staves.
        let profile = [
            (1., 0.85),
            (0.58, 0.97),
            (0.34, 1.),
            (-0.34, 1.),
            (-0.58, 0.97),
            (-1., 0.85),
        ];
        let circle = |i: usize| {
            let (s, c) = (std::f32::consts::TAU * (i % 12) as f32 / 12.).sin_cos();
            [s, c]
        };
        for i in 0..12 {
            let (a, b) = (circle(i), circle(i + 1));
            // Repeat the inner part of the stave artwork around the barrel,
            // avoiding the transparent corners of the standing sprite.
            let u = wood.x + wood.w * (0.25 + (i % 4) as f32 * 0.125);
            let v = |t: f32| wood.y + wood.h * (0.53 - 0.40 * t);
            for &[(t, r), (s, q)] in profile.array_windows::<2>() {
                let mut quad = [
                    at(a, t, r * radius),
                    at(b, t, r * radius),
                    at(a, s, q * radius),
                    at(b, s, q * radius),
                ];
                let uv = if broadside {
                    quad.swap(1, 2);
                    rect(
                        wood.x + wood.w * (0.5 - 0.375 * t),
                        wood.y + wood.h * (0.375 + 0.09375 * (i % 4) as f32),
                        wood.w * 0.375 * (t - s),
                        wood.h * 0.09375,
                    )
                } else {
                    rect(u, v(t), wood.w * 0.125, v(s) - v(t))
                };
                self.faces.push((quad, uv, Material::Solid, 1.));
            }
            for t in [-1., 1.] {
                let end = if !upright && t < 0. {
                    lib.uv(469, 0)
                } else {
                    lid
                };
                let center = at([0., 0.], t, 0.);
                self.faces.push((
                    [
                        at(a, t, radius * 0.85),
                        at(b, t, radius * 0.85),
                        center,
                        center,
                    ],
                    // Keep the fan inside the opaque circle on both sheets.
                    end.inset(if id == 709 && lib.classic {
                        1.75
                    } else {
                        end.w * 0.06
                    }),
                    Material::Lid(a, b),
                    1.05,
                ));
            }
        }
    }

    // Return the rotated local X axis for attachments such as a hearth fire.
    pub(super) fn draw(
        &self,
        origin: [f32; 3],
        heading: u8,
        draw: &mut dyn FnMut(Quad, Rect, Material, f32),
    ) -> [f32; 2] {
        let (s, c) = ((4. - f32::from(heading)) * std::f32::consts::FRAC_PI_4).sin_cos();
        let [x, y, z] = origin;
        for &(q, uv, mat, light) in &self.faces {
            draw(
                q.map(|[u, h, v]| [x + c * u + s * v, y + h, z + c * v - s * u]),
                uv,
                mat,
                light,
            );
        }
        [c, -s]
    }
}

impl Mesh {
    // Primitives use a bottom centre, in tile units above the floor.
    fn panel(&mut self, [x, y, z]: [f32; 3], w: f32, h: f32, uv: Rect) {
        let (l, r) = (x - w * 0.5, x + w * 0.5);
        self.faces.push((
            [[l, y + h, z], [r, y + h, z], [l, y, z], [r, y, z]],
            uv,
            Material::Solid,
            1.,
        ));
    }

    fn block(&mut self, [x, y, z]: [f32; 3], [w, h, d]: [f32; 3], uv: Rect, light: f32) {
        let [l, r, b, t, n, f] = [x - w * 0.5, x + w * 0.5, y, y + h, z - d * 0.5, z + d * 0.5];
        for q in [
            [[l, t, f], [r, t, f], [l, b, f], [r, b, f]],
            [[r, t, n], [l, t, n], [r, b, n], [l, b, n]],
            [[l, t, n], [l, t, f], [l, b, n], [l, b, f]],
            [[r, t, f], [r, t, n], [r, b, f], [r, b, n]],
            [[l, t, n], [r, t, n], [l, t, f], [r, t, f]],
            [[l, b, f], [r, b, f], [l, b, n], [r, b, n]],
        ] {
            self.faces.push((q, uv, Material::Solid, light));
        }
    }

    fn round(&mut self, profile: &[(f32, f32)], side: Rect, cap: Rect) {
        let (y, r) = *profile.last().unwrap();
        let point = |i: usize| {
            let (s, c) = (std::f32::consts::TAU * (i % 12) as f32 / 12.).sin_cos();
            [s, c]
        };
        let at = |[x, z]: [f32; 2], h: f32, r: f32| [x * r, h, z * r];
        let base = profile[0].0;
        for i in 0..12 {
            let (a, b) = (point(i), point(i + 1));
            for &[(h, u), (k, v)] in profile.array_windows::<2>() {
                let uv = part(
                    side,
                    [
                        (i % 4) as f32 / 4.,
                        (y - k) / (y - base),
                        0.25,
                        (k - h) / (y - base),
                    ],
                );
                self.faces.push((
                    [at(a, k, v), at(b, k, v), at(a, h, u), at(b, h, u)],
                    uv,
                    Material::Solid,
                    1.,
                ));
            }
            self.faces.push((
                [at(a, y, r), at(b, y, r), [0., y, 0.], [0., y, 0.]],
                cap,
                Material::Lid(a, b),
                1.,
            ));
        }
    }

    fn sack(&mut self, lib: &Library) {
        let fabric = lib.uv(509, 0);
        self.round(
            &[
                (0., 0.24),
                (0.13, 0.33),
                (0.33, 0.28),
                (0.49, 0.09),
                (0.54, 0.09),
                (0.66, 0.17),
            ],
            part(fabric, [0.237, 0.586, 0.52, 0.36]),
            part(fabric, [0.31, 0.7, 0.35, 0.245]),
        );
        self.round(
            &[(0.475, 0.116), (0.535, 0.116)],
            lib.uv(211, 0),
            lib.uv(211, 0),
        );
    }

    // A low uneven ring, a broken shoulder and an off-centre summit.
    fn rock(&mut self, lib: &Library, id: BrushId) {
        let tile = lib.uv(id, 0);
        let (w, h, uv) = if id == 22 {
            (
                0.263,
                0.194,
                part(
                    tile,
                    if lib.classic {
                        [0.59, 0.735, 0.211, 0.19]
                    } else {
                        [0.40, 0.76, 0.257, 0.203]
                    },
                ),
            )
        } else {
            (
                0.32,
                0.303,
                part(
                    tile,
                    if lib.classic {
                        [0.455, 0.758, 0.225, 0.187]
                    } else {
                        [0.327, 0.77, 0.255, 0.184]
                    },
                ),
            )
        };
        let rim = [
            (-0.96, -0.23, 0.61),
            (-0.47, -0.78, 0.7),
            (0.29, -0.939, 0.8),
            (0.92, -0.51, 0.52),
            (1., 0.29, 0.42),
            (0.34, 0.78, 0.73),
            (-0.53, 0.68, 0.48),
        ];
        let ring = |i: usize| {
            let (x, z, y) = rim[i % rim.len()];
            (
                [w * x, -0.055, w * z],
                [w * (x * 0.65 - 0.09), h * y, w * z * 0.68],
            )
        };
        let apex = [-w * 0.16, h, -w * 0.21];
        for i in 0..rim.len() {
            let (a, b) = ring(i);
            let (c, d) = ring(i + 1);
            self.faces.push(([b, d, a, c], uv, Material::Solid, 1.04));
            self.faces
                .push(([apex, apex, b, d], uv, Material::Solid, 1.22));
        }
    }
}

impl Library {
    pub(in crate::editor) fn rotatable_prop(&self, id: BrushId) -> bool {
        self.props == PropMode::Objects
            && self.meshes.contains_key(&id)
            && !matches!(id, 22 | 42 | TORCH | 311)
    }
}
