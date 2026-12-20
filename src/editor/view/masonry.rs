//! A doorway in local (across, height above floor, depth) coordinates.
//! The same profile drives the front, rear, through stones and door leaves.
use super::*;

const COURSE: f32 = 1.25 / 4.;
const DEPTH: f32 = 0.55;
type Point2 = [f32; 2];
type Draw<'a> = dyn FnMut(Quad, Rect, Material, f32) + 'a;

struct Profile {
    half: f32,
    spring: f32,
    rise: f32,
    radius: f32,
    count: usize,
}

impl Profile {
    fn new(width: usize, arched: bool, height: f32) -> Self {
        let half = width as f32 * 0.5 - 0.04;
        let cap = height.min(2.5);
        let spring = if arched {
            (5. * COURSE).min(cap - 0.44)
        } else {
            (6. * COURSE).min(cap - 0.36)
        };
        let rise = if arched {
            (cap - spring - 0.35).clamp(0.08, half.min(0.56))
        } else {
            0.
        };
        let radius = if arched {
            (half * half + rise * rise) / (2. * rise)
        } else {
            0.
        };
        let count = if arched {
            [7, 9, 11][width - 1]
        } else {
            2 * width + 1
        };
        Self {
            half,
            spring,
            rise,
            radius,
            count,
        }
    }

    // Circular segment through the spring points and crown. Make the last
    // stones land squarely on the piers even on a shallow, wide arch.
    fn joint(&self, i: usize, thickness: f32) -> Point2 {
        let t = 2. * i as f32 / self.count as f32 - 1.;
        if self.rise == 0. {
            return [t * (self.half + COURSE), self.spring + thickness];
        }
        if i == 0 || i == self.count {
            return [t * (self.half + thickness), self.spring];
        }
        let (s, c) = (t * (self.half / self.radius).asin()).sin_cos();
        [
            s * (self.radius + thickness),
            self.spring + self.rise - self.radius + c * (self.radius + thickness),
        ]
    }
    fn head(&self, u: f32) -> f32 {
        if self.rise == 0. {
            return self.spring;
        }
        self.spring + self.rise - self.radius + (self.radius * self.radius - u * u).max(0.).sqrt()
    }
}

// The default wall repeats two stones across and four courses vertically.
// Sample between the mortar joints, including the light top and dark foot.
// Other artwork is an artist-supplied single block.
fn block(tile: Rect, index: usize, wall: bool) -> Rect {
    if !wall {
        return tile;
    }
    let (x, y) = [
        (6., 0.),
        (16., 8.),
        (0., 24.),
        (6., 16.),
        (0., 8.),
        (16., 24.),
    ][index % 6];
    rect(
        tile.x + x * tile.w / 32.,
        tile.y + y * tile.h / 32.,
        14. * tile.w / 32.,
        tile.h / 4.,
    )
}

pub(super) struct Opening {
    x: f32,
    z: f32,
    across: bool,
    rear: f32,
    width: usize,
    shape: Profile,
    height: f32,
    backing: bool,
    cut: bool,
}
impl Opening {
    pub(super) fn new(view: &View<'_>, level: Level, p: Point, base: f32, cut: bool) -> Self {
        let cells = view.map.layer(level);
        let cell = cells[&p];
        let across = opening::horizontal(cells, p, cell.facade);
        let width = opening::width(cells, p);
        let offset = if width == 2 { 0.5 } else { 0. };
        let x = p[0] as f32 + if across { offset } else { 0. };
        let z = p[1] as f32 + if across { 0. } else { offset };
        let height = view.map.cap(level, p, cell) - base;
        let clearance = opening::sides(p, across)
            .into_iter()
            .take(width - 1)
            .map(|q| view.map.cap(level, q, cells[&q]) - base)
            .fold(height, f32::min);
        let shape = Profile::new(width, cell.facade.entrance != Entrance::Lintel, clearance);
        let backing = height.is_finite()
            && !view.map.visual.outdoors
            && [-1., 1.].into_iter().all(|s| {
                let u = s * (width as f32 + 1.) * 0.5;
                let q = if across { [x + u, z] } else { [x, z + u] };
                cells
                    .get(&q.map(|v| v.round() as i32))
                    .is_none_or(|c| c.wall.is_some())
            });
        Self {
            x,
            z,
            across,
            rear: if matches!(cell.facade.facing, Some(0 | 3)) {
                1.
            } else {
                -1.
            },
            width,
            shape,
            height,
            backing,
            cut,
        }
    }
    fn at(&self, [u, h]: Point2, d: f32) -> [f32; 3] {
        if self.across {
            [self.x + u, h - 1., self.z + d]
        } else {
            [self.x + d, h - 1., self.z + u]
        }
    }
    pub(super) fn bounds(&self) -> [[f32; 3]; 2] {
        let s = &self.shape;
        [
            self.at(
                [
                    -s.half,
                    (s.spring + s.rise).min(if self.cut { 1.8 } else { self.height }),
                ],
                0.,
            ),
            self.at([s.half, 0.], 0.),
        ]
    }
    pub(super) fn draw(&self, lib: &Library, tiles: HouseTiles, draw: &mut Draw<'_>) {
        let s = &self.shape;
        let front = if self.across {
            Material::WallZ
        } else {
            Material::WallX
        };
        let side = if self.across {
            Material::WallX
        } else {
            Material::WallZ
        };
        let art = lib.uv(tiles.arch, 0);
        let sample = |i| block(art, i, tiles.arch == WALL);
        // Fill the spandrels behind the ring. Step the hidden edge inside the
        // stones and align the texture to the wall grid on BOTH sides.
        if self.backing && !self.cut {
            let uv = lib.uv(tiles.stone, 0);
            for sign in [-1., 1.] {
                let at = |u, h| self.at([u, h], sign * 0.5);
                for tile in 0..self.width {
                    let start = tile as f32 - self.width as f32 * 0.5;
                    let strips = if s.rise == 0. { 1 } else { 8 };
                    for j in 0..strips {
                        let a = j as f32 / strips as f32;
                        let b = (j + 1) as f32 / strips as f32;
                        let (l, r) = (start + a, start + b);
                        let mut bottom = s.head((l + r) * 0.5) + 0.12;
                        while bottom < self.height - 0.001 {
                            let line = (bottom / 1.25).floor() * 1.25 + 1.25;
                            let top = line.min(self.height);
                            let part = rect(
                                uv.x + uv.w * if sign > 0. { 1. - b } else { a },
                                uv.y + (line - top) * uv.h / 1.25,
                                (b - a) * uv.w,
                                (top - bottom) * uv.h / 1.25,
                            );
                            let (l, r) = if sign > 0. { (r, l) } else { (l, r) };
                            draw(
                                [at(l, top), at(r, top), at(l, bottom), at(r, bottom)],
                                part,
                                front,
                                1.,
                            );
                            bottom = top;
                        }
                    }
                }
            }
        }
        // Solid stones with a recessed mortar bed. The projecting faces
        // share their edge positions with the underside and the outer return.
        let stone =
            |[a, b, c, d]: [Point2; 4], uv: Rect, depth: f32, light: f32, draw: &mut Draw<'_>| {
                for sign in [-1., 1.] {
                    let at = |pt| self.at(pt, sign * depth);
                    let mid = |p: Point2, q: Point2| {
                        [p[0] * 0.94 + q[0] * 0.06, p[1] * 0.94 + q[1] * 0.06]
                    };
                    draw([a, b, c, d].map(at), uv, front, light * 0.43);
                    let raised = |p| self.at(p, sign * (depth + 0.003));
                    draw([mid(a, b), b, mid(c, d), d].map(raised), uv, front, light);
                    // Turn the long axis of the stone into the reveal. Keep the
                    // dark end of the sample on the same radial joint throughout.
                    for (p, q, mat, brightness) in [
                        (c, d, Material::Ceiling, 0.85),
                        (a, b, Material::Floor, 0.75),
                    ] {
                        draw(
                            [at(q), self.at(q, 0.), at(p), self.at(p, 0.)],
                            uv,
                            mat,
                            brightness,
                        );
                    }
                    // Return the two ends too, including the projecting keystone.
                    for (p, q) in [(a, c), (b, d)] {
                        draw(
                            [at(p), self.at(p, 0.), at(q), self.at(q, 0.)],
                            uv,
                            side,
                            0.7,
                        );
                    }
                }
            };
        let rows = if s.rise == 0. { 6 } else { 5 };
        for sign in [-1., 1.] {
            let u = s.half * sign;
            for i in 0..rows {
                let y = s.spring * i as f32 / rows as f32;
                let h = s.spring * (i + 1) as f32 / rows as f32;
                let v = u + sign
                    * if i == 0 || i == rows - 1 {
                        COURSE + 0.045
                    } else {
                        COURSE
                    };
                let uv = sample(i + if sign > 0. { 2 } else { 0 });
                let depth = DEPTH + if i == 0 || i == rows - 1 { 0.035 } else { 0. };
                let at = |x, y, d| self.at([x, y], d);
                for d in [-depth, depth] {
                    draw(
                        [at(u, h, d), at(v, h, d), at(u, y, d), at(v, y, d)],
                        uv,
                        front,
                        1.05,
                    );
                    for x in [u, v] {
                        draw(
                            [at(x, h, d), at(x, h, 0.), at(x, y, d), at(x, y, 0.)],
                            uv,
                            side,
                            0.88,
                        );
                    }
                }
                draw(
                    [
                        at(u, h, -depth),
                        at(v, h, -depth),
                        at(u, h, depth),
                        at(v, h, depth),
                    ],
                    uv,
                    Material::Floor,
                    1.,
                );
            }
        }
        if self.cut {
            return;
        }
        for i in 0..s.count {
            let key = i == s.count / 2;
            let thickness = if key { COURSE + 0.04 } else { COURSE };
            let a = s.joint(i, thickness);
            let b = s.joint(i + 1, thickness);
            let c = s.joint(i, 0.);
            let d = s.joint(i + 1, 0.);
            stone(
                [a, b, c, d],
                sample(i),
                if key { DEPTH + 0.05 } else { DEPTH },
                if key { 1.32 } else { 1.07 },
                draw,
            );
        }
    }
    pub(super) fn door(&self, uv: Rect, open: bool, draw: &mut Draw<'_>) {
        let s = &self.shape;
        let leaves = if self.width == 1 { 1 } else { 2 };
        let w = 2. * s.half / leaves as f32;
        let peak = s.rise + s.spring;
        for j in 0..leaves {
            let sign = if j == 0 { 1. } else { -1. };
            // Hinge the leaves on the rear face so the arched top swings
            // clear of the underside, including on wide doors.
            let at = |t: f32, h: f32| {
                if open {
                    self.at([sign * (s.half - 0.016), h], self.rear * (DEPTH + t * w))
                } else {
                    self.at([sign * (s.half - t * w), h], self.rear * DEPTH)
                }
            };
            let strips = if s.rise == 0. { 1 } else { uv.w as usize };
            for i in 0..strips {
                let l = i as f32 / strips as f32;
                let r = (i + 1) as f32 / strips as f32;
                let h = s
                    .head(s.half - w * (l + r) * 0.5)
                    .min(if self.cut { 1.8 } else { peak });
                let part = rect(
                    uv.x + l * uv.w,
                    uv.y + (1. - h / peak) * uv.h,
                    (r - l) * uv.w,
                    h / peak * uv.h,
                );
                draw(
                    [at(l, h), at(r, h), at(l, 0.), at(r, 0.)],
                    part,
                    Material::Door,
                    1.,
                );
            }
        }
    }
}
