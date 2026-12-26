use super::{Style, opening, view::View, world::*};
use bytemuck::{Pod, Zeroable};

const MAX_LIGHTS: usize = 16;
const WALL_FLAME: f32 = 0.64;
const STANDING_FLAME: f32 = -0.42;

// Rust and WGSL share a vec4-aligned uniform. A 64² window covers the
// visible 22-cell radius plus the maximum 10-cell reach of nearby lights.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Lighting {
    eye_count: [f32; 4],
    forward: [f32; 4],
    pub sky: [f32; 4],
    style: u32,
    pixel_size: f32,
    layers: u32,
    time: f32,
    lights: [Lamp; MAX_LIGHTS],
    // Two 32-bit words each for open cells and floor contact shadows.
    rows: [[u32; 4]; 64],
    settings: super::styles::Uniform,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Lamp {
    position_radius: [f32; 4],
    color_power: [f32; 4],
}

impl Lighting {
    pub(super) fn lantern(&mut self, reach: f32) {
        self.lights.rotate_right(1);
        let [x, y, z, n] = self.eye_count;
        self.lights[0] = Lamp {
            position_radius: [x, y, z, reach],
            color_power: [1., 0.72, 0.4, 1.45],
        };
        self.eye_count[3] = (n + 1.).min(MAX_LIGHTS as f32);
    }
    pub(super) fn new(
        view: &View<'_>,
        style: Style,
        settings: &super::styles::Settings,
        width: f32,
        spaces: &mut Vec<u32>,
    ) -> Self {
        let mut scene = Self::zeroed();
        scene.time = view.time;
        scene.style = style as u32;
        scene.settings = settings.uniform(style);
        scene.pixel_size = (width / 480.).round().max(1.);
        let camera = view.camera;
        let ([dx, dz], sin, cos) = view.axes();
        scene.forward = [
            dx * cos,
            sin,
            dz * cos,
            if view.angle.orthographic() { 1. } else { 0. },
        ];
        let [cx, cz] = camera.point();
        let mut lamps = Vec::new();
        let eye = view.map.elevation(camera);
        let stacked = !view.map.terrain.is_empty()
            || !view.map.storeys.is_empty()
            || view.map.cells.values().any(|c| !c.surface.flat());
        spaces.clear();
        if stacked {
            scene.layers = view.map.storeys.len() as u32 + 1;
            spaces.resize(scene.layers as usize * 4096, 0);
        }
        for (index, (level, cells)) in view.map.layers().enumerate() {
            for (&p @ [i, j], cell) in cells {
                let col = (i - cx + 32) as usize;
                let row = (j - cz + 32) as usize;
                if col >= 64 || row >= 64 {
                    continue;
                }
                let mask = 1 << (col % 32);
                let (host, owner) = if cell.wing.is_some() {
                    let host = opening::anchor(cells, p);
                    (host, &cells[&host])
                } else {
                    (p, cell)
                };
                let door = owner.object.is_some_and(|id| view.lib.is_door(id));
                if cell.wall.is_some() {
                    continue;
                }
                if level == camera.level && (!door || view.opened.contains(&(level, host))) {
                    scene.rows[row][col / 32] |= mask;
                }
                let mounted = cell.object == Some(TORCH);
                if level == camera.level && cell.object.is_some() && !door && !mounted {
                    scene.rows[row][2 + col / 32] |= mask;
                }
                if stacked && (!door || view.opened.contains(&(level, host))) {
                    // Two twelve-bit heights, biased and quantized to eighths.
                    let encode = |h: f32| ((h - 1.) * 8. + 2048.).round().clamp(1., 4095.) as u32;
                    let lo = encode(view.map.low(level, p, *cell));
                    let hi = encode(view.map.cap(level, p, *cell));
                    let contact = u32::from(cell.object.is_some() && !door && !mounted);
                    spaces[index * 4096 + row * 64 + col] = lo | (hi << 12) | (contact << 24);
                }
                if let Some(light) = cell.light {
                    let x = i as f32;
                    let z = j as f32;
                    let base = view.map.floor_at(level, p, *cell, 0., 0.);
                    let distance = (camera.x - x).hypot(camera.y - z).hypot(eye - base);
                    if light.intensity > 0. && distance <= 22. + light.radius {
                        let [r, g, b] = TINTS[light.tint];
                        lamps.push((
                            distance,
                            Lamp {
                                position_radius: [
                                    x,
                                    base + if mounted { WALL_FLAME } else { STANDING_FLAME },
                                    z,
                                    light.radius,
                                ],
                                color_power: [r, g, b, light.power(view.time + x + z * 0.37)],
                            },
                        ));
                    }
                }
            }
        }
        lamps.sort_by(|a, b| a.0.total_cmp(&b.0));
        scene.eye_count = [camera.x, eye, camera.y, lamps.len().min(MAX_LIGHTS) as f32];
        for (out, (_, lamp)) in scene.lights.iter_mut().zip(lamps) {
            *out = lamp;
        }
        scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;

    fn sample(editor: &Editor) -> Lighting {
        Lighting::new(
            &View {
                angle: super::super::Perspective::FirstPerson,
                zoom: 1.,
                lib: &editor.lib,
                rules: &editor.state.project.rules,
                map: editor.map(),
                camera: editor.camera,
                time: 0.,
                opened: &editor.opened,
                preview: None,
            },
            Style::default(),
            &Default::default(),
            1024.,
            &mut Vec::new(),
        )
    }

    #[test]
    fn light_grid_tracks_doors_walls_and_floor_contacts() {
        let mut editor = Editor::crypt_fixture();
        let open = sample(&editor);
        // Camera at (0, 1). The door is five rows ahead at (0, -4).
        assert_eq!(open.rows[27][1] & 1, 1);
        assert_eq!(open.rows[27][0] >> 30, 2); // left leaf open, adjacent wall opaque
        assert_eq!(open.rows[27][1] & 7, 3); // right leaf open too
        assert_ne!(open.rows[29][3] & (1 << 2), 0); // chest
        assert_eq!(open.rows[28][2] & (1 << 30), 0); // wall torch
        editor.play();
        let closed = sample(&editor);
        assert_eq!(closed.rows[27][1] & 3, 0);
        assert_eq!(closed.rows[27][0] >> 31, 0);
        editor.choose(WALL);
        editor.paint([-1, 1]);
        assert_eq!(sample(&editor).rows[32][0] >> 31, 0);
    }

    #[test]
    fn nearby_active_lights_keep_their_inspector_values() {
        let mut editor = Editor::crypt_fixture();
        let before = sample(&editor);
        editor.light.intensity = 0.;
        editor.edit_light();
        assert_eq!(sample(&editor).eye_count[3], before.eye_count[3] - 1.);
        editor.choose(TORCH);
        editor.light = Light {
            radius: 3.,
            intensity: 0.7,
            tint: 1,
            flicker: false,
        };
        for x in -3..=3 {
            for z in -2..=2 {
                editor.paint([x, z]);
            }
        }
        let lit = sample(&editor);
        assert_eq!(lit.eye_count[3] as usize, MAX_LIGHTS);
        assert_eq!(lit.lights[0].position_radius, [0., WALL_FLAME, 1., 3.]);
        assert_eq!(lit.lights[0].color_power, [0.12, 0.84, 1., 0.7]);
    }
}
