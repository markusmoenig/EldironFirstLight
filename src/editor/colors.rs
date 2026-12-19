use super::*;
use rpg_color::{fx, output, palette};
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
    grade: fx::Row,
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
            canvas.mapped_pixels = Some(self.mapped(look));
            canvas.mapping = Some((look.palette.clone(), look.fx.recolors.clone()));
        }
        let output = &look.output;
        let uniform = &mut canvas.colors;
        if canvas.output_palette != output.palette {
            uniform.table = output.table();
            canvas.output_palette.clone_from(&output.palette);
        }
        uniform.grade = look.grade().row(f32::from(look.strength) / 100., 0);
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
