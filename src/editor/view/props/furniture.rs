use super::*;

impl Mesh {
    fn legs(&mut self, wood: Rect, x: f32, z: f32, thickness: f32, height: f32) {
        for u in [-x, x] {
            for v in [-z, z] {
                self.block([u, 0., v], [thickness, height, thickness], wood, 0.84);
            }
        }
    }

    pub(super) fn furniture(&mut self, lib: &Library, id: BrushId) {
        let tile = lib.uv(id, 0);
        let wood = lib.uv(211, 0);
        let grain = part(wood, [0., 0., 0.27, 1.]);
        let boards = lib.uv(440, 0);
        let stone = lib.uv(171, 0);
        match id {
            28 => {
                self.block([0., -0.1, 0.], [0.106, 0.91, 0.11], grain, 0.94);
                self.block([0., 0.32, 0.085], [0.78, 0.31, 0.073], wood, 0.9);
                self.panel(
                    [0., 0.32, 0.123],
                    0.78,
                    0.31,
                    part(tile, [0.04, 0.24, 0.92, 0.36]),
                );
            }
            551 => {
                self.block([0., 0., -0.125], [0.89, 1., 0.065], wood, 0.82);
                for side in [-0.433, 0.433] {
                    self.block([side, 0., 0.], [0.075, 1., 0.32], grain, 0.93);
                }
                for y in [0., 0.47, 0.935] {
                    self.block([0., y, 0.], [0.96, 0.07, 0.35], boards, 0.93);
                }
                for (y, v) in [(0.07, 0.54), (0.54, 0.16)] {
                    self.block([0., y, 0.], [0.80, 0.395, 0.22], wood, 0.70);
                    self.panel(
                        [0., y, 0.112],
                        0.8,
                        0.395,
                        part(tile, [0.07, v, 0.86, 0.365]),
                    );
                }
            }
            475 => {
                self.legs(grain, 0.46, 0.26, 0.105, 0.54);
                for x in [-0.46, 0.46] {
                    self.block([x, 0.105, 0.], [0.071, 0.08, 0.52], wood, 0.93);
                }
                self.block([0., 0.445, 0.], [0.97, 0.085, 0.53], wood, 0.87);
                self.block([0., 0.53, 0.], [1.18, 0.091, 0.74], wood, 1.);
                for i in 0..4 {
                    self.block(
                        [0., 0.621, (i as f32 - 1.5) * 0.185],
                        [1.18, 0.024, 0.18],
                        part(boards, [0., 0.25 * i as f32, 1., 0.25]),
                        1.,
                    );
                }
                let plank = if lib.classic {
                    [0.07, 0.09, 0.86, 0.82]
                } else {
                    [0.06, 0.065, 0.88, 0.143]
                };
                self.panel([0., 0.53, 0.371], 1.18, 0.115, part(tile, plank));
            }
            438 => {
                self.block([0., 0., 0.], [0.5, 0.08, 0.5], wood, 0.83);
                self.block([0., 0.08, 0.], [0.21, 0.46, 0.21], wood, 0.95);
                let lid = if lib.classic {
                    [0.04, 0.04, 0.92, 0.92]
                } else {
                    [0.065, 0.075, 0.87, 0.32]
                };
                self.round(
                    &[(0.51, 0.42), (0.54, 0.49), (0.62, 0.49)],
                    wood,
                    part(tile, lid),
                );
            }
            553 | 363 => {
                let chair = id == 553;
                self.legs(grain, 0.174, 0.16, 0.075, 0.312);
                self.block([0., 0.31, 0.], [0.493, 0.096, 0.444], boards, 1.06);
                if chair {
                    for x in [-0.173, 0.173] {
                        self.block([x, 0.39, -0.16], [0.08, 0.45, 0.08], grain, 0.92);
                    }
                    self.block([0., 0.518, -0.16], [0.385, 0.27, 0.062], wood, 1.);
                    self.panel(
                        [0., 0.518, -0.127],
                        0.385,
                        0.27,
                        part(tile, [0.245, 0.137, 0.51, 0.348]),
                    );
                } else {
                    self.panel(
                        [0., 0.31, 0.223],
                        0.493,
                        0.096,
                        part(tile, [0.09, 0.54, 0.82, 0.18]),
                    );
                }
            }
            682 | 713 => {
                let altar = id == 713;
                let h = if altar { 0.47 } else { 0.24 };
                for x in [-0.30, 0.30] {
                    self.block([x, 0., 0.], [0.185, h, 0.32], stone, 0.82);
                    self.block([x, 0., 0.], [0.237, 0.08, 0.393], stone, 0.97);
                }
                let d = if altar { 0.54 } else { 0.42 };
                self.block([0., h, 0.], [0.94, 0.155, d], stone, 1.);
                if altar {
                    // A narrow runner folds over the front of the altar.
                    let cloth = part(
                        tile,
                        [0.30, if lib.classic { 0.55 } else { 0.285 }, 0.40, 0.19],
                    );
                    self.block([0., h + 0.155, 0.], [0.351, 0.01, d], cloth, 1.);
                    self.block([0., h - 0.14, d / 2.], [0.351, 0.305, 0.023], cloth, 1.);
                } else {
                    self.panel(
                        [0., h, d * 0.5 + 0.002],
                        0.94,
                        0.155,
                        part(tile, [0.132, 0.54, 0.68, 0.155]),
                    );
                }
            }
            710 | 712 => self.chest(lib, id),
            _ => unreachable!(),
        }
    }

    fn chest(&mut self, lib: &Library, id: BrushId) {
        let small = id == 710;
        let scale = if small { 0.74 } else { 1. };
        let tile = lib.uv(id, 0);
        let wood = lib.uv(211, 0);
        let iron = lib.uv(218, 0);
        let trim = part(iron, [0.1, 0.1, 0.18, 0.7]);
        let plank = lib.uv(209, 0);
        let w = 0.4 * scale;
        let d = 0.245 * scale;
        self.block([0., 0., 0.], [2. * w, 0.34 * scale, d * 2.], wood, 1.);
        // Gable strips close the two ends of the curved lid. Straps run
        // right over the arch while the original latch stays on the front.
        let profile = [
            (-1., 0.34),
            (-0.85, 0.46),
            (-0.46, 0.535),
            (0.46, 0.535),
            (0.85, 0.46),
            (1., 0.34),
        ];
        for &[(u, h), (v, k)] in profile.array_windows::<2>() {
            let at = |x: f32, z: f32, y: f32| [x, scale * y, d * z];
            for x in [-w, w] {
                self.faces.push((
                    [at(x, u, h), at(x, v, k), at(x, u, 0.34), at(x, v, 0.34)],
                    wood,
                    Material::Solid,
                    0.9,
                ));
            }
            for (l, r, tex) in [
                (-1., -0.79, plank),
                (-0.79, -0.64, trim),
                (-0.64, 0.64, plank),
                (0.64, 0.79, trim),
                (0.79, 1., plank),
            ] {
                let uv = part(tex, [0., (u + 1.) * 0.5, 1., (v - u) * 0.5]);
                self.faces.push((
                    [
                        at(l * w, u, h),
                        at(r * w, u, h),
                        at(l * w, v, k),
                        at(r * w, v, k),
                    ],
                    uv,
                    Material::Solid,
                    1.,
                ));
            }
        }
        self.block(
            [0., 0.298 * scale, 0.],
            [2. * w + 0.014, 0.038 * scale, d * 2. + 0.01],
            iron,
            0.84,
        );
        let front = match (small, lib.classic) {
            (true, false) => [0.13, 0.55, 0.74, 0.445],
            (true, true) => [0.042, 0.39, 0.916, 0.6],
            (false, true) => [0., 0.25, 1., 0.75],
            (false, false) => [0.02, 0.36, 0.96, 0.64],
        };
        self.panel([0., 0., d + 0.007], w * 2., 0.36 * scale, part(tile, front));
    }
}
