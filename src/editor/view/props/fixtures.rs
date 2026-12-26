use super::*;

impl Mesh {
    pub(super) fn fixture(&mut self, lib: &Library, id: BrushId) {
        let wood = lib.uv(211, 0);
        let iron = lib.uv(218, 0);
        let band = part(iron, [0.1, 0.3, 0.35, 0.3]);
        match id {
            TORCH => {
                self.block(
                    [0., -0.075, 0.],
                    [0.109, 1.48, 0.109],
                    part(wood, [0., 0., 0.32, 1.]),
                    0.95,
                );
                for y in [0., 0.145, 1.115, 1.275] {
                    self.block([0., y, 0.], [0.132, 0.06, 0.132], band, 0.84);
                }
                self.round(&[(1.32, 0.076), (1.455, 0.148), (1.49, 0.148)], band, iron);
            }
            311 => {
                for (x, z) in [(-0.164, 0.121), (0.164, 0.121), (0., -0.164)] {
                    self.block([x, 0., z], [0.045, 0.255, 0.045], band, 0.94);
                }
                self.round(
                    &[(0.21, 0.213), (0.332, 0.319), (0.357, 0.329)],
                    band,
                    lib.uv(690, 0),
                );
            }
            FIREPLACE => {
                let stone = lib.uv(169, 0);
                let tile = lib.uv(id, 0);
                let lintel = if lib.classic {
                    [0.17, 0., 0.66, 0.23]
                } else {
                    [0., 0., 1., 0.218]
                };
                self.block([0., 0., -0.29], [1.49, 1.10, 0.16], lib.uv(688, 0), 0.43);
                self.block([0., 0., 0.], [1.59, 0.09, 0.75], stone, 0.74);
                for x in [-0.58, 0.58] {
                    self.block([x, 0.09, -0.055], [0.33, 0.69, 0.595], stone, 1.);
                }
                self.block([0., 0.78, -0.06], [1.50, 0.286, 0.62], stone, 1.);
                self.block([0., 1.066, -0.06], [1.59, 0.124, 0.70], lib.uv(171, 0), 1.);
                self.panel([0., 1.065, 0.292], 1.59, 0.125, part(tile, lintel));
            }
            _ => unreachable!(),
        }
    }
}

impl View<'_> {
    // The body uses the fixed object transform. Only the animated flame
    // faces the viewer, retaining the original lamp positions and timing.
    pub(in crate::editor::view) fn flame(
        &self,
        id: BrushId,
        lit: bool,
    ) -> Option<(Rect, f32, f32, f32)> {
        let frame = |brush| self.lib.animated(brush, self.time);
        Some(match id {
            TORCH => (part(frame(id), [0.25, 0., 0.5, 0.43]), 1.46, 0.59, 0.51),
            311 => (part(frame(id), [0.19, 0., 0.62, 0.56]), 0.344, 0.496, 0.448),
            FIREPLACE if lit => (frame(LOG_FIRE), 0.09, 0.761, 0.676),
            _ => return None,
        })
    }
}
