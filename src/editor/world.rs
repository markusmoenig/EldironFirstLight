use super::events;
use super::{art, construction};
pub use crate::architecture::{DIRECTIONS, HEADROOM, LIMIT, Level, STEPS, STOREY, Span, Surface};
use crate::rpg_rules::encounter::{Binding, Rules};
pub type Cells = BTreeMap<Point, Cell>;
pub type Doors = std::collections::BTreeSet<(Level, Point)>;
use crate::rpg_visual::{MapVisual, Transition, TransitionKind, WorldClock};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub struct Gate {
    #[serde(default)]
    pub walk_in: bool,
    pub map: u32,
    // Return passages may lead to a particular exit on the destination.
    pub arrival: Option<Arrival>,
}
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Arrival {
    #[serde(default)]
    pub level: Level,
    pub point: Point,
    /// Clockwise quarter turns from north.
    pub facing: u8,
}
impl Arrival {
    pub fn valid(self) -> bool {
        self.level.unsigned_abs() <= LIMIT as u16
            && self.facing <= 3
            && self.point.iter().all(|v| v.unsigned_abs() <= 100000)
    }
    pub fn camera(self) -> Camera {
        Camera {
            level: self.level,
            x: self.point[0] as f32,
            y: self.point[1] as f32,
            yaw: f32::from(self.facing) * std::f32::consts::FRAC_PI_2,
            pitch: 0.,
        }
    }
}
use crate::BrushId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Point = [i32; 2];
pub const FIREPLACE: BrushId = 442;
pub const LOG_FIRE: BrushId = 610;
pub const TORCH: BrushId = 294;
pub const TIMBER: BrushId = 252;
pub const WALL: BrushId = 171;
pub const FLOOR: BrushId = 177;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub struct Light {
    pub radius: f32,
    pub intensity: f32,
    pub flicker: bool,
    pub tint: usize,
}
impl Default for Light {
    fn default() -> Self {
        Self {
            radius: 5.,
            intensity: 1.,
            flicker: true,
            tint: 0,
        }
    }
}
pub const TINTS: [[f32; 3]; 4] = [
    [1., 0.48, 0.065],
    [0.12, 0.84, 1.],
    [0.74, 0.27, 1.],
    [0.47, 1., 0.41],
];
impl Light {
    pub fn power(self, time: f32) -> f32 {
        self.intensity
            * if self.flicker {
                0.94 + 0.06 * (time * 11.).sin() + 0.04 * (time * 21.).sin()
            } else {
                1.
            }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Boundary {
    #[default]
    Auto,
    Open,
    Rail,
    Fence,
    LowWall,
}
impl Boundary {
    pub fn solid(self) -> bool {
        matches!(self, Self::Rail | Self::Fence | Self::LowWall)
    }
}

// Keep bare boundary names for the usual case. A painted edge still uses the
// same geometry and movement rules, including automatic rails on exposed drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CellEdge {
    Plain(Boundary),
    Painted { kind: Boundary, tiles: EdgeTiles },
}
impl Default for CellEdge {
    fn default() -> Self {
        Self::Plain(Boundary::Auto)
    }
}
impl CellEdge {
    pub fn new(kind: Boundary, tiles: EdgeTiles) -> Self {
        if kind == Boundary::Open || tiles == kind.tiles() {
            Self::Plain(kind)
        } else {
            Self::Painted { kind, tiles }
        }
    }
    pub fn kind(self) -> Boundary {
        match self {
            Self::Plain(k) | Self::Painted { kind: k, .. } => k,
        }
    }
    pub fn tiles(self) -> EdgeTiles {
        match self {
            Self::Plain(k) => k.tiles(),
            Self::Painted { tiles, .. } => tiles,
        }
    }
    pub fn valid(self, valid: impl Fn(BrushId) -> bool) -> bool {
        match self {
            Self::Plain(_) => true,
            Self::Painted { kind, tiles } => {
                kind != Boundary::Open && valid(tiles.posts) && valid(tiles.boards)
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeTiles {
    pub posts: BrushId,
    pub boards: BrushId,
}
impl Boundary {
    pub fn tiles(self) -> EdgeTiles {
        match self {
            Self::Fence => EdgeTiles {
                posts: art::PLANKS,
                boards: 211,
            },
            Self::LowWall => EdgeTiles {
                posts: WALL,
                boards: WALL,
            },
            _ => EdgeTiles {
                posts: art::PLANKS,
                boards: art::PLANKS,
            },
        }
    }
}
fn auto_edges(edges: &[CellEdge; 4]) -> bool {
    *edges == [CellEdge::default(); 4]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HouseTiles {
    pub roof: BrushId,
    pub gable: BrushId,
    pub timber: BrushId,
    pub trim: BrushId,
    pub window: BrushId,
    pub panes: BrushId,
    pub sill: BrushId,
    pub sign: BrushId,
    pub board: BrushId,
    pub stone: BrushId,
    pub arch: BrushId,
    pub lit: bool,
}
impl Default for HouseTiles {
    fn default() -> Self {
        Self {
            roof: 690,
            gable: art::PLANKS,
            timber: TIMBER,
            trim: 211,
            window: 191,
            panes: 67,
            sill: art::PLANKS,
            sign: 447,
            board: art::PLANKS,
            stone: WALL,
            arch: WALL,
            lit: true,
        }
    }
}
impl HouseTiles {
    fn unchanged(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(&self, valid: impl Fn(BrushId) -> bool) -> bool {
        [
            self.roof,
            self.gable,
            self.timber,
            self.trim,
            self.window,
            self.panes,
            self.sill,
            self.sign,
            self.board,
            self.stone,
            self.arch,
        ]
        .into_iter()
        .all(valid)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Entrance {
    #[default]
    Auto,
    Plain,
    Stone,
    Arch,
    Lintel,
    Timber,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Roof {
    #[default]
    Gable,
    Flat,
    None,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feature {
    #[default]
    Auto,
    On,
    Off,
}
impl Feature {
    pub fn enabled(self, default: bool) -> bool {
        match self {
            Self::Auto => default,
            Self::On => true,
            Self::Off => false,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facade {
    #[serde(default, skip_serializing_if = "HouseTiles::unchanged")]
    pub tiles: HouseTiles,
    pub entrance: Entrance,
    pub roof: Roof,
    pub rise: i8,
    pub windows: Feature,
    pub sign: Feature,
    pub facing: Option<u8>,
}
impl Facade {
    fn unchanged(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(self) -> bool {
        (-2..=8).contains(&self.rise) && self.facing.is_none_or(|d| d < 4)
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub struct Cell {
    #[serde(
        default = "super::direction::south",
        skip_serializing_if = "super::direction::is_south"
    )]
    pub heading: u8,
    #[serde(skip)]
    pub(super) motion: Option<super::direction::Motion>,
    /// A wide opening has only one door, behavior and link, at its anchor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wing: Option<super::opening::Wing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<super::ceiling::Finish>,
    #[serde(default, skip_serializing_if = "auto_edges")]
    pub edges: [CellEdge; 4],
    #[serde(default, skip_serializing_if = "Facade::unchanged")]
    pub facade: Facade,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<Binding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tile: Option<Binding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<Binding>,
    #[serde(default, skip_serializing_if = "super::setup::Fixture::empty")]
    pub fixture: super::setup::Fixture,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loose: Option<super::equipment::Loose>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<crate::rpg_rules::encounter::Magic>,
    #[serde(default, skip_serializing_if = "Surface::flat")]
    pub surface: Surface,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<Gate>,
    /// Manual artwork takes priority over steep ground's automatic rock.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub painted_floor: bool,
    pub floor: BrushId,
    pub wall: Option<BrushId>,
    pub object: Option<BrushId>,
    pub light: Option<Light>,
}
impl Default for Cell {
    fn default() -> Self {
        Self {
            heading: 4,
            motion: None,
            wing: None,
            ceiling: None,
            edges: Default::default(),
            facade: Default::default(),
            binding: None,
            tile: None,
            ground: None,
            fixture: Default::default(),
            loose: None,
            field: None,
            painted_floor: false,
            floor: FLOOR,
            surface: Surface::default(),
            gate: None,
            wall: None,
            object: None,
            light: None,
        }
    }
}
impl Cell {
    pub fn occupied(&self) -> bool {
        self.object.is_some()
            || self.light.is_some()
            || self.gate.is_some()
            || self.binding.is_some()
            || self.tile.is_some()
            || self.ground.is_some()
            || self.loose.is_some()
            || self.field.is_some()
            || self.wing.is_some()
            || self.facade.entrance.frame()
            || self.edges != [CellEdge::default(); 4]
    }
    pub fn binding_mut(&mut self, layer: events::Layer) -> &mut Option<Binding> {
        match layer {
            events::Layer::Object => &mut self.binding,
            events::Layer::Tile => &mut self.tile,
            events::Layer::Ground => &mut self.ground,
        }
    }

    pub fn top(self) -> BrushId {
        self.object.or(self.wall).unwrap_or(self.floor)
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Storey {
    #[serde(with = "cells")]
    pub cells: Cells,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Perspective {
    #[default]
    FirstPerson,
    TopDown,
    Isometric,
}

impl Perspective {
    pub const ALL: [Self; 3] = [Self::FirstPerson, Self::TopDown, Self::Isometric];

    pub fn orthographic(self) -> bool {
        self != Self::FirstPerson
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FirstPerson => "First person",
            Self::TopDown => "2.5D top down",
            Self::Isometric => "Isometric",
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Map {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) bridges: Vec<super::bridge::Bridge>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<super::construction::Section>,
    // Tile under each walk-in room floor, restored when the footprint changes.
    #[serde(default, with = "cells", skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) house_floors: BTreeMap<Point, (BrushId, bool)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perspective: Option<Perspective>,
    #[serde(default)]
    pub ceiling: super::ceiling::Ceiling,
    #[serde(default, skip_serializing_if = "crate::terrain::Terrain::is_empty")]
    pub terrain: crate::terrain::Terrain,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) water: Vec<super::water::Basin>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub storeys: BTreeMap<Level, Storey>,
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub visual: MapVisual,
    #[serde(default)]
    pub arrival: Arrival,
    pub name: String,
    #[serde(with = "cells")]
    pub cells: BTreeMap<Point, Cell>,
}
mod cells {
    use super::*;
    pub fn serialize<S: serde::Serializer, T: Serialize>(
        v: &BTreeMap<Point, T>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        v.iter().collect::<Vec<_>>().serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
        d: D,
    ) -> Result<BTreeMap<Point, T>, D::Error> {
        Ok(Vec::<(Point, T)>::deserialize(d)?.into_iter().collect())
    }
}
impl Map {
    pub fn new(name: &str) -> Self {
        Self {
            bridges: Vec::new(),
            sections: Vec::new(),
            house_floors: BTreeMap::new(),
            perspective: None,
            ceiling: Default::default(),
            terrain: Default::default(),
            water: Vec::new(),
            storeys: BTreeMap::new(),
            id: 0,
            visual: Default::default(),
            arrival: Default::default(),
            name: name.into(),
            cells: BTreeMap::new(),
        }
    }
    pub(super) fn link(&mut self, p: Point, map: u32, arrival: Option<Arrival>) {
        let cell = self.cells.entry(p).or_default();
        cell.object = Some(art::OAK_DOOR);
        cell.gate = Some(Gate {
            map,
            arrival,
            walk_in: false,
        });
    }
    pub(super) fn room(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        for x in left..=right {
            for y in top..=bottom {
                self.cells.insert([x, y], Cell::default());
            }
        }
    }
    pub fn bounds(&self) -> [i32; 4] {
        let mut points = self.layers().flat_map(|(_, cells)| cells.keys());
        let Some(&[x, y]) = points.next() else {
            return [-9, -6, 9, 6];
        };
        points.fold([x, y, x, y], |[l, t, r, b], &[i, j]| {
            [l.min(i), t.min(j), r.max(i), b.max(j)]
        })
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Replacement {
    pub brush: BrushId,
    pub frame: usize,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropMode {
    #[default]
    Objects,
    Billboards,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "ProjectFile")]
pub struct Project {
    pub perspective: Perspective,
    pub rules: Rules,
    #[serde(skip_serializing_if = "super::scripts::Scripts::empty")]
    pub scripts: super::scripts::Scripts,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub blocking: BTreeMap<BrushId, bool>,
    pub next_placement: u32,
    pub clock: WorldClock,
    pub maps: Vec<Map>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub sheets: BTreeMap<BrushId, super::direction::Sheet>,
    pub art: Vec<Replacement>,
    pub classic: bool,
    pub props: PropMode,
    #[serde(skip_serializing_if = "super::styles::StyleBook::is_default")]
    pub styles: super::styles::StyleBook,
}

fn initial_placement() -> u32 {
    1
}
#[derive(Deserialize)]
struct ProjectFile {
    #[serde(default)]
    perspective: Perspective,
    #[serde(default = "super::encounter::starter_rules")]
    rules: Rules,
    #[serde(default)]
    scripts: super::scripts::Scripts,
    #[serde(default)]
    blocking: BTreeMap<BrushId, bool>,
    #[serde(default = "initial_placement")]
    next_placement: u32,
    #[serde(default)]
    clock: WorldClock,
    maps: Vec<Map>,
    #[serde(default)]
    sheets: BTreeMap<BrushId, super::direction::Sheet>,
    art: Vec<Replacement>,
    #[serde(default)]
    classic: bool,
    #[serde(default)]
    props: PropMode,
    #[serde(default)]
    styles: super::styles::StyleBook,
    colors: Option<super::Colors>,
}
impl From<ProjectFile> for Project {
    fn from(file: ProjectFile) -> Self {
        let mut styles = file.styles;
        // Projects from the Colors inspector had one project-wide grade.
        if styles.is_default()
            && let Some(colors) = file.colors
            && !colors.is_default()
        {
            styles.edit().colors = colors;
        }
        let mut maps = file.maps;
        if maps.iter().all(|m| m.id == 0) {
            for (i, m) in maps.iter_mut().enumerate() {
                m.id = i as u32 + 1;
            }
        }
        Self {
            maps,
            perspective: file.perspective,
            rules: file.rules,
            scripts: file.scripts,
            blocking: file.blocking,
            next_placement: file.next_placement,
            clock: file.clock,
            sheets: file.sheets,
            art: file.art,
            classic: file.classic,
            props: file.props,
            styles,
        }
    }
}
impl Project {
    pub fn perspective_for(&self, map: usize) -> Perspective {
        self.maps[map].perspective.unwrap_or(self.perspective)
    }

    pub fn index(&self, id: u32) -> Option<usize> {
        self.maps.iter().position(|m| m.id == id)
    }
    pub fn starter() -> Self {
        let mut crypt = Map::new("Crypt");
        crypt.ceiling.finish.tile = WALL;
        crypt.ceiling.finish.beams = super::ceiling::Beams::None;
        crypt.room(-3, -3, 3, 3);
        crypt.room(0, -4, 0, 4);
        // The burial chamber and a small, damp side chapel.
        crypt.room(-2, -10, 2, -5);
        crypt.room(-3, -9, 3, -7);
        crypt.room(-10, -8, -5, -6);
        crypt.room(-9, -9, -7, -5);
        crypt.room(-9, -5, -9, -3);
        // A dogleg passage reaches the old west stores.
        crypt.room(-7, -1, -4, -1);
        crypt.room(-12, -3, -8, 1);
        crypt.room(-11, 2, -8, 3);
        // The east hall widens into a timber-floored guard post.
        crypt.room(4, 0, 7, 0);
        crypt.room(7, -3, 10, 2);
        crypt.room(9, -2, 12, 1);
        crypt.room(7, -5, 9, -4);
        // Broken southern arcade.
        crypt.room(-1, 5, 4, 7);
        crypt.room(5, 6, 8, 6);
        crypt.room(8, 4, 11, 7);
        for (&[x, y], cell) in &mut crypt.cells {
            cell.floor = match (x, y) {
                (-12..=-8, -3..=3) => 392,
                (7..=12, -5..=2) => art::PLANKS,
                (-10, -8..=-7) | (-9, -9..=-8) | (-8, -9) | (-5, -6) => 246,
                (-10..=-5, -9..=-5) => 70,
                (-2, -7..=-6) | (1, -5) => 178,
                (4, 5) | (1, 7) | (3, 6) | (8, 6) | (9, 5) => 182,
                (8..=9, 4) | (8, 5) | (11, 6..=7) | (10, 7) => 246,
                _ => FLOOR,
            };
        }
        for (x, y, id) in [
            (0, -4, 389),
            (0, 4, 389),
            (-7, -1, 389),
            (6, 0, 389),
            (-9, -4, 389),
            (-2, -3, TORCH),
            (-3, -9, TORCH),
            (3, -9, TORCH),
            (-12, -2, TORCH),
            (-8, 3, TORCH),
            (-7, -8, 311),
            (9, -5, TORCH),
            (12, 1, TORCH),
            (3, 7, TORCH),
            (11, 4, TORCH),
            (0, -7, 737),
            (2, -2, 712),
            (-2, -8, 312),
            (2, -8, 312),
            (-2, -6, 312),
            (2, -6, 312),
            (-8, -8, 713),
            (-10, -7, 681),
            (-6, -6, 641),
            (-8, -6, 682),
            (-11, -3, 469),
            (-10, -3, 708),
            (-8, -2, 710),
            (-11, 1, 469),
            (-11, 2, 708),
            (-10, 2, 509),
            (-9, 2, 469),
            (7, -5, 551),
            (8, -4, 712),
            (10, -2, 475),
            (10, -1, 553),
            (12, -2, 551),
            (8, 1, 747),
            (2, 6, 682),
            (9, 5, 681),
            (10, 6, 712),
        ] {
            let c = crypt
                .cells
                .get_mut(&[x, y])
                .expect("Crypt placement on floor");
            c.object = Some(id);
            if id == 553 {
                c.heading = 0;
            } // Face the study table.
            if matches!(id, TORCH | 311) {
                c.light = Some(Light {
                    tint: usize::from(y == -9),
                    ..Light::default()
                });
            }
        }
        let entry = [0, -4];
        crypt.cells.get_mut(&entry).unwrap().facade.entrance = Entrance::Arch;
        crypt.resize_opening(0, entry, 3).unwrap();
        // Reuse one chest event with separate persistent placement identities.
        for (p, placement, behavior) in [
            ([2, -2], 1, 1),
            ([8, -4], 2, 1),
            ([6, 0], 3, 2),
            ([0, -7], 4, 3),
        ] {
            crypt.cells.get_mut(&p).unwrap().binding = Some(Binding {
                placement,
                behavior,
            });
        }
        let mut cellar = Map::new("Cellar");
        cellar.room(-8, -3, -3, 2);
        cellar.room(-2, -1, 4, 0);
        cellar.room(4, -2, 8, 3);
        let mut vault = Map::new("Vault");
        vault.room(-5, -4, 5, 4);
        vault.room(-8, -1, 8, 1);
        vault.room(-2, -6, 2, 6);
        // IDs survive renames and changes to the order of the map strip.
        let mut overland = Map::valley();
        overland.id = 1;
        crypt.id = 2;
        cellar.id = 3;
        vault.id = 4;
        use TransitionKind::*;
        for (map, style, kind, duration_ms, color) in [
            (&mut overland, None, Blend, 1400, 0),
            (&mut crypt, Some(0), Fade, 1200, 0x06090e),
            (&mut cellar, Some(1), Fade, 800, 0x29160e),
            (&mut vault, Some(2), Blend, 1600, 0),
        ] {
            map.visual.style = style;
            map.visual.entry = Transition {
                kind,
                duration_ms,
                color,
            };
        }
        for (&[x, y], c) in &mut cellar.cells {
            c.floor = if x.abs() < 3 { 392 } else { art::PLANKS };
            if matches!((x, y), (-3, 1) | (-3, -2) | (5, 1) | (7, -2)) {
                c.object = Some(TORCH);
                c.light = Some(Light {
                    radius: 7.,
                    intensity: 1.45,
                    ..Light::default()
                });
            }
            if (x, y) == (-4, 1) || (x, y) == (-4, -1) || (x, y) == (-5, -2) {
                c.object = Some(if y < 0 { 708 } else { 469 });
            }
            if matches!((x, y), (-8, -3) | (-7, -3) | (7, 3) | (8, 3) | (-8, 1)) {
                c.object = Some(469);
            }
            if (x, y) == (6, -2) {
                c.object = Some(712);
            }
        }
        for (&[x, y], c) in &mut vault.cells {
            if x.abs() <= 1 {
                c.floor = 392;
            }
            if x.abs() == 2 && (y == 0 || y == -4) {
                c.wall = Some(WALL);
            }
            if x.abs() == 2 && y.abs() == 3 {
                c.object = Some(312);
            }
            if (x.abs() == 1 && y == -5) || (x.abs() == 2 && y == 1) {
                c.object = Some(TORCH);
                c.light = Some(Light {
                    tint: 1,
                    flicker: false,
                    ..Default::default()
                });
            }
            if (x, y) == (0, -3) {
                c.object = Some(713);
            }
        }
        crypt.arrival = Arrival {
            level: 0,
            point: [0, 1],
            facing: 0,
        };
        cellar.arrival = Arrival {
            level: 0,
            point: [-7, 0],
            facing: 1,
        };
        vault.arrival = Arrival {
            level: 0,
            point: [0, 4],
            facing: 0,
        };
        let mut tavern = Map::tavern();
        let keeper = tavern.cells.get_mut(&[1, -3]).unwrap();
        keeper.object = Some(749);
        keeper.binding = Some(Binding {
            placement: 5,
            behavior: 4,
        });
        use super::styles::Control::{Ambient, Edge, Fog, Glow, Reach};
        let mut styles = super::styles::StyleBook::default();
        let hearth = styles.edit();
        hearth.name = "Hearthlight".into();
        hearth.settings_mut().values.extend([
            (Fog, 20),
            (Reach, 155),
            (Ambient, 160),
            (Edge, 68),
            (Glow, 110),
        ]);
        hearth
            .settings_mut()
            .inks
            .extend([(1, 0x9b6244), (0, 0xffe2c9)]);
        tavern.visual.style = Some(styles.active);
        styles.active = 0;
        tavern.visual.entry = Transition {
            kind: Fade,
            duration_ms: 800,
            color: 0x29160e,
        };
        tavern.link(
            [0, 6],
            overland.id,
            Some(Arrival {
                point: [4, 2],
                level: 0,
                facing: 3,
            }),
        );
        overland.link([6, 2], tavern.id, None);
        overland.link(
            [4, -1],
            tavern.id,
            Some(Arrival {
                point: [-10, 3],
                level: 0,
                facing: 0,
            }),
        );
        tavern.link(
            [-10, 5],
            overland.id,
            Some(Arrival {
                point: [4, 1],
                level: 0,
                facing: 2,
            }),
        );
        for (map, doors) in [
            (&mut overland, [[6, 2], [4, -1]]),
            (&mut tavern, [[0, 6], [-10, 5]]),
        ] {
            for p in doors {
                map.cells
                    .get_mut(&p)
                    .unwrap()
                    .gate
                    .as_mut()
                    .unwrap()
                    .walk_in = true;
            }
        }
        overland.link(CRYPT_GATE, crypt.id, None);
        crypt.link(
            [0, 8],
            overland.id,
            Some(Arrival {
                level: 0,
                point: CRYPT_APPROACH,
                facing: 2,
            }),
        );
        crypt.link([-13, 0], cellar.id, None);
        cellar.link(
            [-9, 0],
            crypt.id,
            Some(Arrival {
                level: 0,
                point: [-10, 0],
                facing: 1,
            }),
        );
        crypt.link([13, 0], vault.id, None);
        vault.link(
            [0, 7],
            crypt.id,
            Some(Arrival {
                level: 0,
                point: [10, 0],
                facing: 3,
            }),
        );
        Self {
            perspective: Perspective::default(),
            rules: super::encounter::starter_rules(),
            scripts: Default::default(),
            blocking: BTreeMap::new(),
            next_placement: 6,
            clock: WorldClock::default(),
            maps: vec![overland, crypt, cellar, vault, tavern],
            sheets: Default::default(),
            art: vec![],
            classic: false,
            props: PropMode::default(),
            styles,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Camera {
    pub level: Level,
    pub x: f32,
    pub y: f32,
    pub yaw: f32,
    pub pitch: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            level: 0,
            x: 0.,
            y: 0.,
            yaw: 0.,
            pitch: 0.,
        }
    }
}
impl Camera {
    pub fn point(self) -> Point {
        [self.x.round() as i32, self.y.round() as i32]
    }
    pub fn forward(self) -> [f32; 2] {
        [self.yaw.sin(), -self.yaw.cos()]
    }
}

pub(super) const CRYPT_GATE: Point = [-5, -4];
pub(super) const CRYPT_APPROACH: Point = [CRYPT_GATE[0], CRYPT_GATE[1] + 2];

impl Map {
    pub(super) fn valley() -> Self {
        let mut overland = Self::new("Overland");
        overland.visual.outdoors = true;
        overland.sculpt_valley();
        // Lay the two sections with the same footprint and entrance rules as
        // Structures. Neither roof depends on a map link or nearby scenery.
        use construction::Kind::{Door, House, Wing};
        for (kind, start, end) in [
            (House, [6, -4], [9, 4]),
            (Wing, [2, -4], [5, -1]),
            (Door, [6, 2], [6, 2]),
            (Door, [4, -1], [4, -1]),
        ] {
            construction::Placement {
                tool: super::Build::Site(kind),
                start,
                end,
                level: 0,
                dir: if kind == House { 0 } else { 3 },
                selected: Some([6, 0]),
                options: Default::default(),
            }
            .apply(&mut overland)
            .expect("clear tavern site");
        }
        for section in &mut overland.sections {
            section.tiles.roof = art::PLANKS;
        }
        overland.water.push(super::water::Basin::new([-3, 7], 36));
        overland.refill().expect("starter river");
        overland
    }
}
