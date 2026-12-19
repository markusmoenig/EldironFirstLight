use super::*;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub(super) use crate::rpg_visual::StyleId;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Asset {
    pub name: String,
    pub technique: Style,
    #[serde(default)]
    pub settings: BTreeMap<Style, Settings>,
    #[serde(default, skip_serializing_if = "Colors::is_default")]
    pub colors: Colors,
}

impl Asset {
    pub fn settings(&self) -> &Settings {
        static DEFAULT: LazyLock<Settings> = LazyLock::new(Settings::default);
        self.settings.get(&self.technique).unwrap_or(&DEFAULT)
    }
    pub fn settings_mut(&mut self) -> &mut Settings {
        self.settings.entry(self.technique).or_default()
    }
}

static FACTORY: LazyLock<[Asset; 5]> = LazyLock::new(|| {
    Style::ALL.map(|technique| Asset {
        name: technique.name().into(),
        technique,
        settings: Default::default(),
        colors: Colors::default(),
    })
});

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct StyleBook {
    pub active: StyleId,
    pub custom: BTreeMap<StyleId, Asset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<crate::rpg_color::palette::Palette>,
}

impl StyleBook {
    pub fn is_default(&self) -> bool {
        self.active == 0 && self.custom.is_empty() && self.imports.is_empty()
    }
    pub fn contains(&self, id: StyleId) -> bool {
        (id as usize) < FACTORY.len() || self.custom.contains_key(&id)
    }
    pub fn get(&self, id: StyleId) -> &Asset {
        FACTORY
            .get(id as usize)
            .unwrap_or_else(|| &self.custom[&id])
    }
    pub fn current(&self) -> &Asset {
        self.get(self.active)
    }
    pub fn valid(&self, valid_brush: impl Fn(BrushId) -> bool) -> bool {
        self.contains(self.active)
            && self
                .imports
                .iter()
                .all(|p| p.valid() && p.colors.len() <= crate::rpg_color::output::MAX_COLORS)
            && self.custom.iter().all(|(&id, a)| {
                (id as usize) >= FACTORY.len()
                    && !a.name.trim().is_empty()
                    && a.name.chars().count() <= 32
                    && !a.name.chars().any(char::is_control)
                    && a.colors.valid(&valid_brush)
                    && a.settings.iter().all(|(&technique, s)| s.valid(technique))
            })
    }
    pub fn step(&self, from: StyleId, delta: i32) -> StyleId {
        let ids: Vec<_> = (0..FACTORY.len() as u32)
            .chain(self.custom.keys().copied())
            .collect();
        let ix = ids.iter().position(|&id| id == from).unwrap();
        ids[(ix as i32 + delta).rem_euclid(ids.len() as i32) as usize]
    }
    pub fn duplicate(&mut self) {
        let mut asset = self.current().clone();
        let id = (FACTORY.len() as u32..)
            .find(|i| !self.custom.contains_key(i))
            .unwrap();
        let base: String = asset.name.chars().take(20).collect();
        asset.name = (1..)
            .map(|n| format!("{base} {n}"))
            .find(|name| !self.custom.values().any(|a| a.name == *name))
            .unwrap();
        self.custom.insert(id, asset);
        self.active = id;
    }
    pub fn edit(&mut self) -> &mut Asset {
        if (self.active as usize) < FACTORY.len() {
            self.duplicate();
        }
        self.custom.get_mut(&self.active).unwrap()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) enum Control {
    Lamps,
    Shadows,
    Glow,
    Fog,
    Reach,
    Edge,
    Ambient,
    Grain,
    Mortar,
    Gloss,
    Bounce,
    Falloff,
    Scale,
    Dither,
    Contrast,
    Levels,
    Fade,
    Depth,
    Outline,
    Exposure,
    Softness,
    Sun,
    Spacing,
    Angle,
    Threshold,
    Crossing,
}
use Control::*;

impl Control {
    // Label, minimum, factory value and maximum. Percent values use 100 for unity.
    pub fn spec(self) -> (&'static str, i16, i16, i16) {
        match self {
            Lamps => ("Lamp light", 0, 100, 250),
            Shadows => ("Shadows", 0, 100, 160),
            Glow => ("Glow", 0, 100, 250),
            Fog => ("Fog", 0, 100, 200),
            Reach => ("Fog reach", 25, 100, 250),
            Edge => ("Vignette", 0, 100, 140),
            Ambient => ("Ambient", 0, 100, 220),
            Grain => ("Grain", 0, 100, 200),
            Mortar => ("Mortar", 0, 100, 200),
            Gloss => ("Reflections", 0, 100, 200),
            Bounce => ("Floor light", 0, 100, 200),
            Falloff => ("Falloff", 10, 100, 250),
            Scale => ("Pixel size", 25, 100, 300),
            Dither => ("Dither", 0, 100, 200),
            Contrast => ("Contrast", 25, 100, 200),
            Levels => ("Shades", 2, 6, 6),
            Fade => ("Depth fade", 0, 100, 200),
            Depth => ("Darkness", 25, 100, 200),
            Outline => ("Outline", 0, 100, 250),
            Exposure => ("Bands", 40, 100, 180),
            Softness => ("Softness", 1, 100, 180),
            Sun => ("Sunlight", 0, 100, 200),
            Spacing => ("Spacing", 25, 100, 250),
            Angle => ("Angle", -90, 0, 90),
            Threshold => ("Threshold", -50, 0, 50),
            Crossing => ("Crosshatch", 0, 100, 200),
        }
    }
}

impl Style {
    pub fn controls(self, atmosphere: bool) -> &'static [Control] {
        if atmosphere {
            return match self {
                Self::FirstLight | Self::Gothic => &[Lamps, Shadows, Glow, Fog, Reach, Edge],
                Self::Classic => &[Lamps, Shadows, Fade, Falloff],
                Self::Storybook => &[Lamps, Shadows, Glow, Fog, Reach, Sun],
                Self::Woodcut => &[Lamps, Shadows, Glow, Fade, Falloff],
            };
        }
        match self {
            Self::FirstLight => &[Ambient, Grain, Mortar, Gloss, Bounce, Falloff],
            Self::Classic => &[Scale, Dither, Contrast, Levels, Outline],
            Self::Gothic => &[Depth, Grain, Gloss, Bounce, Falloff],
            Self::Storybook => &[Exposure, Softness, Outline, Falloff],
            Self::Woodcut => &[Spacing, Angle, Threshold, Crossing, Outline],
        }
    }
    // Keep fractional source colors at full precision. Only custom swatches are RGB8.
    pub fn inks(self) -> &'static [(&'static str, [f32; 3])] {
        match self {
            Self::FirstLight => &[("Ambient tint", [1.; 3]), ("Fog", [0.015, 0.47, 0.50])],
            Self::Classic => &CLASSIC_INKS,
            Self::Gothic => &[
                ("Stone", [0.38, 0.43, 0.49]),
                ("Firelight", [1., 0.065, 0.045]),
                ("Silver fog", [0.68, 0.80, 0.84]),
            ],
            Self::Storybook => &[
                ("Ink", [0.145, 0.094, 0.235]),
                ("Stone shadow", [0.38, 0.36, 0.61]),
                ("Wood shadow", [0.61, 0.26, 0.32]),
                ("Stone", [0.79, 0.71, 0.81]),
                ("Wood", [0.98, 0.57, 0.30]),
                ("Floor", [0.48, 0.77, 0.74]),
                ("Actor", [1., 0.9, 0.68]),
                ("Highlights", [1., 0.89, 0.66]),
                ("Mist", [0.62, 0.97, 0.87]),
            ],
            Self::Woodcut => &[
                ("Ink", [0.085, 0.072, 0.088]),
                ("Paper", [0.972, 0.902, 0.73]),
            ],
        }
    }
}

const fn ink(r: f32, g: f32, b: f32) -> [f32; 3] {
    [r / 255., g / 255., b / 255.]
}
const CLASSIC_INKS: [(&str, [f32; 3]); 16] = [
    ("Ink", ink(12., 9., 29.)),
    ("Stone 1", ink(37., 27., 68.)),
    ("Stone 2", ink(65., 51., 115.)),
    ("Stone 3", ink(107., 90., 165.)),
    ("Stone 4", ink(162., 152., 213.)),
    ("Stone 5", ink(236., 221., 248.)),
    ("Warm 1", ink(61., 23., 46.)),
    ("Warm 2", ink(114., 37., 52.)),
    ("Warm 3", ink(175., 66., 50.)),
    ("Warm 4", ink(232., 119., 51.)),
    ("Warm 5", ink(255., 192., 75.)),
    ("Warm 6", ink(255., 248., 173.)),
    ("Cool 1", ink(14., 56., 74.)),
    ("Cool 2", ink(20., 108., 122.)),
    ("Cool 3", ink(58., 175., 169.)),
    ("Cool 4", ink(148., 236., 206.)),
];

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Settings {
    pub values: BTreeMap<Control, i16>,
    pub inks: BTreeMap<usize, u32>,
}
impl Settings {
    fn valid(&self, style: Style) -> bool {
        self.values.iter().all(|(&key, value)| {
            let (_, lo, _, hi) = key.spec();
            (lo..=hi).contains(value)
                && (style.controls(true).contains(&key) || style.controls(false).contains(&key))
        }) && self
            .inks
            .iter()
            .all(|(&i, &c)| i < style.inks().len() && c <= 0xffffff)
    }
    pub fn get(&self, key: Control) -> i16 {
        self.values
            .get(&key)
            .copied()
            .unwrap_or_else(|| key.spec().2)
    }
    pub fn ink(&self, style: Style, index: usize) -> Color {
        if let Some(&c) = self.inks.get(&index) {
            return rgb(c);
        }
        let [r, g, b] = style.inks()[index].1;
        [r, g, b, 1.]
    }

    pub fn uniform(&self, style: Style) -> Uniform {
        let f = |key| f32::from(self.get(key)) / 100.;
        let angle = f32::from(self.get(Angle)).to_radians();
        let mut u = Uniform {
            lighting: [f(Lamps), f(Shadows), f(Glow), f(Falloff)],
            air: [f(Fog), f(Reach), f(Edge), f(Fade)],
            surface: [f(Ambient), f(Grain), f(Mortar), f(Gloss)],
            classic: [f(Scale), f(Dither), f(Contrast), self.get(Levels) as f32],
            paint: [f(Depth), f(Exposure), f(Softness), f(Sun)],
            print: [f(Spacing), angle.cos(), angle.sin(), f(Threshold)],
            details: [f(Crossing), f(Bounce), 0., 0.],
            inks: [[0.; 4]; 16],
        };
        for i in 0..style.inks().len() {
            u.inks[i] = self.ink(style, i);
        }
        u
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Uniform {
    lighting: [f32; 4],
    air: [f32; 4],
    surface: [f32; 4],
    classic: [f32; 4],
    paint: [f32; 4],
    print: [f32; 4],
    details: [f32; 4],
    inks: [[f32; 4]; 16],
}
