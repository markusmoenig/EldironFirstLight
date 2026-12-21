use super::*;
use crate::rpg_color::{fx, output, palette};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Colors {
    pub palette: Option<palette::Palette>,
    pub fx: fx::Library<BrushId>,
    pub strength: u8,
    #[serde(skip_serializing_if = "output::Output::is_default")]
    pub output: output::Output,
}
impl Default for Colors {
    fn default() -> Self {
        Self {
            palette: None,
            fx: Default::default(),
            strength: 100,
            output: Default::default(),
        }
    }
}
impl Colors {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn valid(&self, valid_brush: impl Fn(BrushId) -> bool) -> bool {
        self.strength <= 100
            && self.output.valid()
            && self.palette.as_ref().is_none_or(palette::Palette::valid)
            && self.fx.get(self.fx.active).is_some()
            && self.fx.custom.iter().all(|(&id, g)| {
                (fx::CUSTOM..u32::MAX - 1).contains(&id)
                    && g.colors.iter().all(|&c| c <= 0xffffff)
                    && g.values
                        .iter()
                        .zip(fx::FIELDS)
                        .all(|(value, (_, lo, hi))| (lo..=hi).contains(value))
            })
            && self.fx.next < u32::MAX - 1
            && self.fx.recolors.iter().all(|(&id, rules)| {
                valid_brush(id) && rules.iter().all(|(&a, &b)| a <= 0xffffff && b <= 0xffffff)
            })
    }

    pub fn grade(&self) -> &fx::Grade {
        self.fx.get(self.fx.active).unwrap()
    }
    pub(super) fn edit_grade(&mut self) -> &mut fx::Grade {
        if self.fx.active < fx::CUSTOM {
            self.fx.active = self.fx.duplicate(self.fx.active);
        }
        self.fx.custom.get_mut(&self.fx.active).unwrap()
    }
}

// Only a palette, a brush rule or a source pixel edit invalidates the mapped
// atlas. The GPU handles grade and strength edits without an atlas upload.
pub(super) type Mapping = (Option<palette::Palette>, fx::Recolors<BrushId>);

#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub(super) struct Uniform {
    grade: [fx::Row; 17],
    bounds: [[f32; 4]; 16],
    flags: [u32; 4],
    pub output: [u32; 4],
    table: output::Table,
}
impl Default for Uniform {
    fn default() -> Self {
        bytemuck::Zeroable::zeroed()
    }
}

impl Library {
    fn mapped(&self, colors: &Colors) -> RgbaImage {
        let swatches = colors
            .palette
            .as_ref()
            .map_or(&[][..], |p| p.colors.as_slice());
        let mut display = palette::remap_atlas(&self.pixels, swatches);
        for (&id, rules) in &colors.fx.recolors {
            for frame in 0..self.brush(id).frames.len() {
                let uv = self.uv(id, frame);
                palette::recolor_frame(
                    &self.pixels,
                    &mut display,
                    [uv.x as u32, uv.y as u32, uv.w as u32, uv.h as u32],
                    rules,
                );
            }
        }
        display
    }
}

impl Editor {
    pub(super) fn sync_colors(&mut self) {
        let look = &self
            .state
            .project
            .styles
            .display(
                self.preview,
                self.draft.as_ref().filter(|_| self.previewing_draft()),
                self.drag,
            )
            .colors;
        self.lib.sync_palette(&mut self.canvas, look);
        let Some(s) = self.playing.as_ref() else {
            return;
        };
        let map = self.map();
        let level = self.camera.level;
        let mut layers = Vec::new();
        for layer in &s.adventure.visuals {
            let cfg = &layer.config;
            let elapsed = s.adventure.steps.saturating_sub(layer.start);
            if cfg.duration > 0 && elapsed >= cfg.duration {
                continue;
            }
            if cfg.area != FxArea::View && layer.map != map.id {
                continue;
            }
            let bounds = match cfg.area {
                FxArea::Map | FxArea::View => [0., 0., -1., 0.],
                FxArea::Tile if layer.level == level => {
                    [layer.point[0] as f32, layer.point[1] as f32, 0.51, 0.]
                }
                FxArea::Subject => {
                    let Some((p, _)) = map
                        .layer(level)
                        .iter()
                        .find(|(_, c)| c.binding == Some(layer.b))
                    else {
                        continue;
                    };
                    [p[0] as f32, p[1] as f32, 0.52, 1.]
                }
                FxArea::Location => {
                    let Some(l) = self
                        .state
                        .project
                        .rules
                        .catalogs
                        .locations
                        .get(&cfg.location)
                        .filter(|l| l.level == level && l.map == map.id)
                    else {
                        continue;
                    };
                    [
                        l.point[0] as f32,
                        l.point[1] as f32,
                        l.radius as f32 + 0.5,
                        0.,
                    ]
                }
                _ => continue,
            };
            let mut power = if cfg.strength == 0 {
                1.
            } else {
                cfg.strength as f32 / 100.
            };
            if cfg.fade > 0 {
                let span = if cfg.duration == 0 {
                    elapsed + 1
                } else {
                    (elapsed + 1).min(cfg.duration - elapsed)
                };
                power *= (span as f32 / cfg.fade as f32).min(1.);
            }
            if cfg.driver != Driver::Constant {
                let value = if matches!(cfg.driver, Driver::Low | Driver::Live) {
                    cfg.read(
                        &self.state.project.rules,
                        &s.player,
                        &s.fixtures,
                        layer.b,
                        self.canvas.minute as u16,
                        &cfg.name,
                    )
                    .unwrap_or(0)
                    .max(0) as u32
                } else {
                    cfg.sample
                };
                let f = (value as f32 / if cfg.full == 0 { 100. } else { cfg.full as f32 }).min(1.);
                power *= if cfg.driver == Driver::Low { 1. - f } else { f };
            }
            let mut fallback = fx::Grade::default();
            fallback.colors[0] =
                [0xef3411, 0x205cff, 0x39cc30, 0x411878][layer.tint.min(3) as usize];
            fallback.values[6] = 30;
            let grade = cfg
                .grade
                .and_then(|id| look.fx.get(id))
                .unwrap_or(&fallback);
            layers.push((grade.row(power, 0), bounds));
        }
        let u = &mut self.canvas.colors;
        for (i, (row, bounds)) in layers.into_iter().take(16).enumerate() {
            u.grade[i + 1] = row;
            u.bounds[i] = bounds;
            u.flags[3] += 1;
        }
    }
}
impl Library {
    pub(super) fn sync_palette(&self, canvas: &mut super::Canvas, look: &Colors) {
        let mapped = look.palette.is_some() || !look.fx.recolors.is_empty();
        if mapped
            && canvas
                .mapping
                .as_ref()
                .is_none_or(|(p, r)| *p != look.palette || *r != look.fx.recolors)
        {
            canvas.poses.invalidate();
            canvas.mapped_pixels = Some(self.mapped(look));
            canvas.mapping = Some((look.palette.clone(), look.fx.recolors.clone()));
        }
        let output = &look.output;
        let uniform = &mut canvas.colors;
        if canvas.output_palette != output.palette {
            uniform.table = output.table();
            canvas.output_palette.clone_from(&output.palette);
        }
        uniform.grade[0] = look.grade().row(f32::from(look.strength) / 100., 0);
        uniform.flags = [
            mapped as u32,
            (look.fx.active != 0 && look.strength != 0) as u32,
            output.dither.side(),
            0,
        ];
        uniform.output = output.params();
    }
}

use std::sync::LazyLock;

pub(super) static NATIVE: LazyLock<Vec<u32>> = LazyLock::new(|| {
    include_str!("../../assets/first-light.gpl")
        .lines()
        .filter_map(|s| u32::from_str_radix(s.split_once('#')?.1, 16).ok())
        .collect()
});

pub(super) fn native_palette() -> palette::Palette {
    palette::Palette {
        name: "First Light".into(),
        author: String::new(),
        colors: NATIVE.clone(),
    }
}

use crate::rpg_rules::encounter::{Binding, Driver, FxArea, Settings as NodeSettings};
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct ActiveGrade {
    pub config: NodeSettings,
    pub b: Binding,
    pub map: u32,
    pub level: Level,
    pub point: Point,
    pub tint: u8,
    pub start: u32,
}
impl ActiveGrade {
    pub fn matches(
        &self,
        cfg: &NodeSettings,
        b: Binding,
        map: u32,
        level: Level,
        point: Point,
    ) -> bool {
        self.config.area == cfg.area
            && (cfg.grade.is_none() || cfg.grade == self.config.grade)
            && match cfg.area {
                FxArea::View => true,
                FxArea::Map => map == self.map,
                FxArea::Subject => b == self.b,
                FxArea::Location => cfg.location == self.config.location,
                FxArea::Tile => self.map == map && self.level == level && self.point == point,
            }
    }
}
