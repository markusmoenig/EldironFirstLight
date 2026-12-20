use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Beams {
    None,
    #[default]
    Parallel,
    Crossed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finish {
    pub tile: BrushId,
    pub beam_tile: BrushId,
    pub beams: Beams,
    pub east_west: bool,
    pub spacing: u8,
    pub open: bool,
}
impl Default for Finish {
    fn default() -> Self {
        Self {
            tile: art::PLANKS,
            beam_tile: art::PLANKS,
            beams: Beams::Parallel,
            east_west: false,
            spacing: 2,
            open: false,
        }
    }
}
impl Finish {
    pub fn valid(self, valid: impl Fn(BrushId) -> bool) -> bool {
        valid(self.tile) && valid(self.beam_tile) && (1..=8).contains(&self.spacing)
    }
    // Align beams on the world grid across strokes, including negative coordinates.
    pub fn runs(self, p: Point, east_west: bool) -> bool {
        !self.open
            && self.beams != Beams::None
            && (self.beams == Beams::Crossed || self.east_west == east_west)
            && (p[east_west as usize] - 1).rem_euclid(i32::from(self.spacing)) == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ceiling {
    pub height: u8,
    pub finish: Finish,
}
impl Default for Ceiling {
    fn default() -> Self {
        Self {
            height: Surface::default().height,
            finish: Finish::default(),
        }
    }
}
impl Map {
    pub fn ceiling_at(&self, c: Cell) -> Ceiling {
        let mut ceiling = self.ceiling;
        if let Some(finish) = c.ceiling {
            ceiling.finish = finish;
        } else if self.visual.outdoors {
            ceiling.finish.open = true;
        }
        // Flights have a continuous top. A stamped finish stores its exact
        // headroom on the same surface as the Height tools.
        if c.ceiling.is_some()
            || c.surface.incline.is_some()
            || c.surface.height != Surface::default().height
        {
            ceiling.height = c.surface.height;
        }
        ceiling
    }
}
#[derive(Default)]
pub(super) struct Brush {
    pub settings: Ceiling,
    pub beam: bool,
    pub sampling: bool,
}
impl Brush {
    pub fn new(map: &Map) -> Self {
        Self {
            settings: map.ceiling,
            ..Default::default()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edit {
    Slot(bool),
    Tile(BrushId),
    Pattern(i32),
    Direction,
    Spacing(i32),
    Height(i32),
    Open,
    Sample,
    Defaults,
    Room,
}

impl Editor {
    pub(super) fn editing_ceiling(&self) -> bool {
        (self.floor_panel && self.floor_page == building::FloorPage::Ceilings)
            || (self.map_panel && self.map_page == travel::Page::Ceilings)
    }
    pub(super) fn sample_ceiling(&mut self, p: Point) {
        if let Some(&cell) = self.cells().get(&p)
            && cell.wall.is_none()
        {
            self.ceiling_brush.settings = self.map().ceiling_at(cell);
            self.ceiling_brush.sampling = false;
            self.ceiling_brush.beam = false;
            self.tool = Tool::Build(Build::Ceiling);
        }
    }
    pub(super) fn ceiling_action(&mut self, edit: Edit) {
        use Edit::*;
        let map = self.map_panel;
        let mut next = if map {
            self.map().ceiling
        } else {
            self.ceiling_brush.settings
        };
        let f = &mut next.finish;
        match edit {
            Slot(beam) => {
                self.ceiling_brush.beam = beam;
            }
            Tile(id) => {
                if self.ceiling_brush.beam {
                    f.beam_tile = id
                } else {
                    f.tile = id;
                    f.open = false;
                }
            }
            Pattern(d) => {
                f.beams = library::next(&[Beams::None, Beams::Parallel, Beams::Crossed], f.beams, d)
            }
            Direction => f.east_west = !f.east_west,
            Spacing(d) => f.spacing = (i32::from(f.spacing) + d).clamp(1, 8) as u8,
            Height(d) => next.height = (i32::from(next.height) + d).clamp(7, 32) as u8,
            Open => f.open = !f.open,
            Sample => {
                self.ceiling_brush.sampling = true;
                self.tool = Tool::Select;
                return;
            }
            Defaults => {
                self.close_floors();
                self.map_panel = true;
                self.map_action(MapAction::Page(travel::Page::Ceilings), Rect::default());
                return;
            }
            Room => {
                self.map_panel = false;
                self.floor_panel = true;
                self.floor_action(FloorAction::Page(building::FloorPage::Ceilings));
                return;
            }
        }
        if f.open || f.beams == Beams::None {
            self.ceiling_brush.beam = false;
        }
        if map {
            if self.map().ceiling != next {
                self.begin();
                self.map_mut().ceiling = next;
                self.commit();
            }
        } else {
            self.ceiling_brush.settings = next;
            self.ceiling_brush.sampling = false;
            self.tool = Tool::Build(Build::Ceiling);
            if self.mode == Mode::Three {
                self.mode = Mode::Mixed;
            }
        }
    }
    pub(super) fn paint_ceiling(&mut self, p: Point, tool: Build) {
        let stamp = self.ceiling_brush.settings;
        let default = self.map().ceiling;
        let Some(c) = self.cells_mut().get_mut(&p) else {
            return;
        };
        if c.wall.is_some() || c.surface.incline.is_some() {
            return;
        }
        let standard = Surface::default().height;
        match tool {
            Build::Ceiling => {
                c.ceiling = Some(stamp.finish);
                c.surface.height = stamp.height;
            }
            Build::InheritCeiling => {
                c.ceiling = None;
                c.surface.height = standard;
            }
            _ => {
                let h = if c.ceiling.is_none() && c.surface.height == standard {
                    default.height
                } else {
                    c.surface.height
                };
                c.surface.height = match tool {
                    Build::CeilingDown => (h - 1).max(7),
                    Build::CeilingUp => (h + 1).min(32),
                    Build::Hall => 22,
                    _ => unreachable!(),
                };
                if c.surface.height == standard && default.height != standard {
                    c.ceiling.get_or_insert(default.finish);
                }
            }
        }
    }
}
