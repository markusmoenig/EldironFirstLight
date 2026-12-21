use super::*;

// A unit of height recedes half a tile to the northeast. Keep the ground
// axes aligned with the screen and use the same ray for lighting and depth.
const RECESS: f32 = 0.5;
pub(super) const SPRITE_SCALE: f32 = 0.82;

/// The player's facing drives gameplay. The viewing basis may be independent.
pub(in crate::editor) struct Projection {
    pub axis: [f32; 2],
    pub sin: f32,
    pub cos: f32,
    pub focus: f32,
    pub ortho: bool,
    oblique: bool,
    eye: [f32; 3],
    origin: [f32; 2],
}
impl View<'_> {
    pub(in crate::editor) fn axes(&self) -> ([f32; 2], f32, f32) {
        if self.angle == Perspective::TopDown {
            let d = std::f32::consts::FRAC_1_SQRT_2;
            let h = RECESS / d;
            let length = h.hypot(1.);
            ([d, -d], -1. / length, h / length)
        } else if self.angle == Perspective::Isometric {
            let d = std::f32::consts::FRAC_1_SQRT_2;
            ([d, -d], -1. / 3_f32.sqrt(), (2_f32 / 3.).sqrt())
        } else {
            let (s, c) = self.camera.pitch.sin_cos();
            (self.camera.forward(), s, c)
        }
    }
    pub(in crate::editor) fn projection(&self, r: Rect) -> Projection {
        let (axis, sin, cos) = self.axes();
        let focus = if self.angle.orthographic() {
            r.w.min(r.h * 1.6) * self.zoom
                / if self.angle == Perspective::TopDown {
                    14.
                } else {
                    17.
                }
        } else {
            r.w.min(r.h * 1.6) * 0.61
        };
        let eye = [
            self.camera.x,
            self.map.elevation(self.camera),
            self.camera.y,
        ];
        Projection {
            axis,
            sin,
            cos,
            focus,
            ortho: self.angle.orthographic(),
            oblique: self.angle == Perspective::TopDown,
            eye,
            origin: [r.cx(), r.cy()],
        }
    }
}

impl Projection {
    // Prefer the smallest shift that keeps the player's feet and direction
    // marker clear of the inset. Picking uses the resulting vertices.
    pub(super) fn avoid(&mut self, inset: Rect, area: Rect) {
        let dx = (inset.right() + self.focus * 1.1 - area.cx()).max(0.);
        let dy = (area.cy() + self.focus * 1.5 - inset.y).max(0.);
        if dx < dy && dx < area.w * 0.36 {
            self.origin[0] += dx;
        } else {
            self.origin[1] -= dy.min(area.h * 0.28);
        }
    }
    pub(super) fn outside_column(&self, x: f32, z: f32, r: Rect, facade: bool) -> bool {
        // Oblique columns move sideways with height. Use the scene radius instead.
        if self.oblique {
            return false;
        }
        // Height cannot change the horizontal position in orthographic projection.
        let u = self.origin[0]
            + self.focus * ((z - self.eye[2]) * self.axis[0] - (x - self.eye[0]) * self.axis[1]);
        let margin = self.focus * if facade { 16. } else { 3. };
        u < r.x - margin || u > r.right() + margin
    }
    // Screen displacement, clip depth and homogeneous divisor.
    fn coordinates(&self, [x, y, z]: [f32; 3]) -> [f32; 4] {
        let [x, y, z] = [x - self.eye[0], y - self.eye[1], z - self.eye[2]];
        let [dx, dz] = self.axis;
        let forward = x * dx + z * dz;
        let depth = forward * self.cos + y * self.sin;
        if self.oblique {
            // Project relative to the player's feet and centre the upright sprite.
            let recess = (y + 1.) * RECESS;
            return [
                self.focus * (x + recess),
                self.focus * (recess - z - ACTOR_HEIGHT * SPRITE_SCALE * 0.5),
                0.5 + depth / 160.,
                1.,
            ];
        }
        let (z_clip, w) = if self.ortho {
            (0.5 + depth / 160., 1.)
        } else {
            (depth - 0.045, depth)
        };
        [
            self.focus * (z * dx - x * dz),
            self.focus * (y * self.cos - forward * self.sin),
            z_clip,
            w,
        ]
    }
    fn projected(&self, p: [f32; 3], sprite_floor: Option<f32>) -> [f32; 4] {
        let [mut u, mut v, z, w] = self.coordinates(p);
        // Sprites stand on their projected footprint. Preserve their proportions
        // and world-space lighting while masonry and doors recede diagonally.
        if self.oblique
            && let Some(floor) = sprite_floor
        {
            let h = (p[1] - floor) * self.focus;
            u -= h * RECESS;
            v += h * (SPRITE_SCALE - RECESS);
        }
        [u, v, z, w]
    }
    pub(super) fn clip(&self, p: [f32; 3], screen: Rect, sprite_floor: Option<f32>) -> [f32; 4] {
        let [u, v, z, w] = self.projected(p, sprite_floor);
        [
            (2. * self.origin[0] / screen.w - 1.) * w + 2. * u / screen.w,
            (1. - 2. * self.origin[1] / screen.h) * w + 2. * v / screen.h,
            z,
            w,
        ]
    }
    pub(in crate::editor) fn screen(&self, p: [f32; 3]) -> Option<[f32; 2]> {
        self.screen_at(p, None)
    }
    pub(in crate::editor) fn screen_at(
        &self,
        p: [f32; 3],
        sprite_floor: Option<f32>,
    ) -> Option<[f32; 2]> {
        let [u, v, _, w] = self.projected(p, sprite_floor);
        (w > 0.04).then(|| [self.origin[0] + u / w, self.origin[1] - v / w])
    }
    /// Foreground geometry only needs cutting where it crosses the
    /// projected player column. This keeps adjacent galleries and bridges.
    pub(super) fn obstructs(&self, x: f32, z: f32, bottom: f32, top: f32) -> bool {
        let [dx, dz] = self.axis;
        let (x, z) = (x - self.eye[0], z - self.eye[2]);
        let toward = -(x * dx + z * dz);
        let rise = toward * (-self.sin / self.cos);
        toward > -0.7
            && (x * dz - z * dx).abs() < 1.12
            && bottom - self.eye[1] < rise + 1.45
            && top - self.eye[1] > rise - 1.6
    }
    pub(super) fn facing(&self, c: &mut Canvas, camera: Camera) {
        let [dx, dz] = camera.forward();
        let [x, y, z] = self.eye;
        let arrow = |d: f32, u: f32| {
            if self.oblique {
                // Orbit the sprite instead of crossing its face when looking north.
                let reach = 0.42 + 0.36 * dz.abs() + (d - 0.5) * 0.73;
                return [
                    self.origin[0] + self.focus * (dx * reach - dz * u * 0.68),
                    self.origin[1] + self.focus * (dz * reach + dx * u * 0.68),
                ];
            }
            self.screen([x + dx * d - dz * u, y - 0.97, z + dz * d + dx * u])
                .unwrap()
        };
        c.tri(
            [arrow(1.02, 0.), arrow(0.53, -0.26), arrow(0.53, 0.26)],
            INK,
        );
        c.tri(
            [arrow(0.95, 0.), arrow(0.58, -0.18), arrow(0.58, 0.18)],
            GOLD,
        );
    }
}

// Hit-test the actual projected triangles, including steps, cut walls,
// transparent sprites and upper floors. Only the active level can be edited.
impl Editor {
    pub(super) fn pick_orthographic(&self) -> Option<Point> {
        let c = &self.canvas;
        let [mx, my] = [
            2. * self.mouse[0] / c.screen.w - 1.,
            1. - 2. * self.mouse[1] / c.screen.h,
        ];
        let mut depth = 1.;
        let mut hit = None;
        for &(start, level, p) in &c.ortho_hits {
            for tri in c.vertices[start..start + 6].as_chunks::<3>().0 {
                let [a, b, d] = [tri[0].pos, tri[1].pos, tri[2].pos];
                let (bx, by, dx, dy) = (b[0] - a[0], b[1] - a[1], d[0] - a[0], d[1] - a[1]);
                let det = bx * dy - dx * by;
                if det.abs() < 1e-10 {
                    continue;
                }
                let u = ((mx - a[0]) * dy - (my - a[1]) * dx) / det;
                let v = ((my - a[1]) * bx - (mx - a[0]) * by) / det;
                if u < 0. || v < 0. || u + v > 1. {
                    continue;
                }
                let mix = |a: f32, b: f32, d: f32| a + (b - a) * u + (d - a) * v;
                let z = mix(a[2], b[2], d[2]);
                if z > depth {
                    continue;
                }
                let uv = |i: usize| mix(tri[0].uv[i], tri[1].uv[i], tri[2].uv[i]) as u32;
                if self
                    .lib
                    .pixels
                    .get_pixel_checked(uv(0), uv(1))
                    .map(|p| p[3])
                    .or_else(|| c.poses.alpha(uv(0), uv(1)))
                    .is_none_or(|a| a < 128)
                {
                    continue;
                }
                depth = z;
                hit = (level == self.camera.level).then_some(p);
            }
        }
        hit
    }
}

impl View<'_> {
    // A double-height room can expose the gallery and the hall together.
    // Keep enclosed floors separate until the player approaches a landing.
    pub(super) fn visible_level(&self, level: Level) -> bool {
        let active = self.camera.level;
        if self.angle == Perspective::TopDown && !self.map.visual.outdoors {
            return level == active || level == active - 1;
        }
        if !self.angle.orthographic() || active == level || self.map.visual.outdoors {
            return true;
        }
        if active.abs_diff(level) > 1 {
            return false;
        }
        let lower = active.min(level);
        let upper = active.max(level);
        let landing = f32::from(upper) * STOREY;
        if active == lower && self.map.elevation(self.camera) > landing - 1.1 {
            return true;
        }
        let [x, z] = self.camera.point();
        self.map.layer(lower).iter().any(|(&p, c)| {
            (p[0] - x).abs() <= 16
                && (p[1] - z).abs() <= 16
                && c.wall.is_none()
                && c.surface.incline.is_none()
                && self.map.cap(lower, p, *c) >= landing + HEADROOM
        })
    }
}
