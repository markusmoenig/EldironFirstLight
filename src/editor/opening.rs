//! A framed passage occupies ordinary floor cells. Only its anchor owns the
//! frame, and (optionally) a working door. Remember what we cut on each side.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wing {
    pub(super) host: Point,
    wall: Option<BrushId>,
    created: bool,
}

impl Entrance {
    pub fn frame(self) -> bool {
        matches!(self, Self::Arch | Self::Lintel)
    }
}

pub fn anchor(cells: &Cells, p: Point) -> Point {
    cells.get(&p).and_then(|c| c.wing).map_or(p, |w| w.host)
}

pub fn horizontal(cells: &Cells, [x, z]: Point, f: Facade) -> bool {
    f.facing.map_or_else(
        || {
            let open = |p| cells.get(&p).is_some_and(|n| n.wall.is_none());
            open([x, z - 1]) || (!open([x - 1, z]) && !open([x + 1, z]))
        },
        |d| d % 2 == 0,
    )
}

// The second tile extends east/south. A third tile centers the passage.
pub fn sides([x, z]: Point, horizontal: bool) -> [Point; 2] {
    if horizontal {
        [[x + 1, z], [x - 1, z]]
    } else {
        [[x, z + 1], [x, z - 1]]
    }
}

pub fn width(cells: &Cells, p: Point) -> usize {
    let Some(c) = cells.get(&p) else { return 1 };
    if !c.facade.entrance.frame() {
        return 1;
    }
    1 + sides(p, horizontal(cells, p, c.facade))
        .into_iter()
        .take_while(|&q| anchor(cells, q) == p)
        .count()
}

impl Map {
    pub(super) fn valid_openings(&self, valid: impl Fn(BrushId) -> bool) -> bool {
        self.layers().all(|(_, cells)| {
            cells.iter().all(|(&p, c)| {
                let Some(w) = c.wing else { return true };
                if p == w.host
                    || c.wall.is_some()
                    || c.facade.entrance.frame()
                    || !w.wall.is_none_or(&valid)
                {
                    return false;
                }
                let Some(host) = cells.get(&w.host) else {
                    return false;
                };
                if !host.facade.entrance.frame()
                    || host.wing.is_some()
                    || host.wall.is_some()
                    || host.facade.facing.is_none()
                    || w.host.iter().any(|n| n.unsigned_abs() > 100000)
                {
                    return false;
                }
                sides(w.host, horizontal(cells, w.host, host.facade))[..width(cells, w.host) - 1]
                    .contains(&p)
            })
        })
    }

    pub(super) fn resize_opening(
        &mut self,
        level: Level,
        p: Point,
        count: usize,
    ) -> Result<(), &'static str> {
        let cells = self.layer(level);
        let host = cells[&p];
        if !(1..=3).contains(&count) || !host.facade.entrance.frame() {
            return Err("Choose an arch or lintel from one to three tiles wide");
        }
        let across = horizontal(cells, p, host.facade);
        let old = width(cells, p);
        let sides = sides(p, across);
        let base = self.low(level, p, host);
        let mut additions = Vec::new();
        // Validate the entire cut before changing any of the cells.
        for &q in sides.iter().take(count - 1).skip(old - 1) {
            let mut c = cells.get(&q).copied().unwrap_or(Cell {
                floor: host.floor,
                surface: host.surface,
                ceiling: host.ceiling,
                ..Cell::default()
            });
            if c.wing.is_some()
                || c.facade.entrance.frame()
                || c.object.is_some()
                || c.gate.is_some()
                || c.light.is_some()
                || c.tile.is_some()
                || c.binding.is_some()
                || c.ground.is_some()
                || c.loose.is_some()
                || c.field.is_some()
                || c.surface.incline.is_some()
                || c.edges != [CellEdge::default(); 4]
            {
                return Err("Clear the tile beside the opening first");
            }
            if self.cap(level, p, host) - base < HEADROOM
                || self.low(level, q, c) != base
                || self.high(level, q, c) != base
                || self.high(level, p, host) != base
                || self.cap(level, q, c) - base < HEADROOM
                || self.layers().any(|(l, _)| {
                    l < level
                        && self
                            .span(l, q, q[0] as f32, q[1] as f32)
                            .is_some_and(|s| base - 0.25 - s.floor < HEADROOM)
                })
            {
                return Err("The opening needs a level floor and headroom");
            }
            c.wing = Some(Wing {
                host: p,
                wall: c.wall.take(),
                created: !cells.contains_key(&q),
            });
            additions.push((q, c));
        }
        let cells = self.layer_mut(level);
        if count > 1 {
            cells
                .get_mut(&p)
                .unwrap()
                .facade
                .facing
                .get_or_insert(if across { 2 } else { 1 });
        }
        cells.extend(additions);
        for q in sides.into_iter().take(old - 1).skip(count - 1) {
            let c = cells.get_mut(&q).unwrap();
            let old = c.wing.take().unwrap();
            if old.created
                && *c
                    == (Cell {
                        floor: host.floor,
                        surface: host.surface,
                        ceiling: host.ceiling,
                        ..Cell::default()
                    })
            {
                cells.remove(&q);
            } else {
                c.wall = old.wall;
            }
        }
        Ok(())
    }
}
impl Editor {
    pub(super) fn remove_frame(&mut self, p: Point) {
        let level = self.camera.level;
        if self.cells()[&p].facade.entrance.frame() {
            self.map_mut().resize_opening(level, p, 1).unwrap();
        }
        let c = self.cells_mut().get_mut(&p).unwrap();
        if c.object.is_some() {
            c.facade.entrance = Entrance::Plain;
        } else {
            c.facade = Facade::default();
        }
    }
    pub(super) fn set_frame(&mut self, shape: Entrance) {
        let Some(p) = self.selected else { return };
        let Some(c) = self.cells().get(&p).copied() else {
            return;
        };
        if c.surface.incline.is_some()
            || c.wing.is_some()
            || c.object.is_some_and(|id| !self.lib.is_door(id))
        {
            return;
        }
        let level = self.camera.level;
        let map = self.map();
        let base = map.low(level, p, c);
        if shape.frame()
            && !c.facade.entrance.frame()
            && (base != map.high(level, p, c) || map.cap(level, p, c) - base < HEADROOM)
        {
            self.message("The opening needs a level floor and headroom");
            return;
        }
        self.begin();
        if shape.frame() {
            let c = self.cells_mut().get_mut(&p).unwrap();
            if let Some(tile) = c.wall.take() {
                c.facade.tiles.stone = tile;
            }
            c.facade.entrance = shape;
        } else {
            self.remove_frame(p)
        }
        self.commit();
    }
    pub(super) fn change_width(&mut self, d: i32) {
        let Some(p) = self.selected else { return };
        let Some(c) = self.cells().get(&p).copied() else {
            return;
        };
        let level = self.camera.level;
        let n = (width(self.cells(), p) as i32 + d).clamp(1, 3) as usize;
        let automatic = c.facade.entrance == Entrance::Auto
            && !self.map().visual.outdoors
            && c.object.is_some_and(|id| self.lib.is_door(id));
        if !c.facade.entrance.frame() && !automatic {
            return;
        }
        self.begin();
        if automatic {
            self.cells_mut().get_mut(&p).unwrap().facade.entrance = Entrance::Arch;
        }
        if let Err(err) = self.map_mut().resize_opening(level, p, n) {
            if automatic {
                self.cells_mut().get_mut(&p).unwrap().facade.entrance = Entrance::Auto;
            }
            self.message(err);
        }
        self.commit();
    }
}
