//! Compound construction commands. Each runs on a draft map, including the
//! preview, so a failed clearance check or occupied tile never leaves half a cut.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Pad,
    House,
    Wing,
    Resize,
    MoveHouse,
    Bridge,
    ResizeBridge,
    Door,
    MoveDoor,
    MoveFlight,
    RemoveFlight,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pad => "Level pad",
            Self::House => "Draw house",
            Self::Wing => "Add wing",
            Self::Resize => "Resize",
            Self::MoveHouse => "Move house",
            Self::Bridge => "Draw bridge",
            Self::ResizeBridge => "Edit bridge",
            Self::Door => "Add door",
            Self::MoveDoor => "Move door",
            Self::MoveFlight => "Move flight",
            Self::RemoveFlight => "Remove flight",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edit {
    Start(Kind),
    Sample,
    Blend(i32),
    Width(i32),
    Railings(Boundary),
    BridgeHeight(i16),
    DeleteBridge,
    Hollow,
    Roof,
    Rise(i8),
    Rotate,
    Detach,
    Pick,
    Upper,
}

#[derive(Default, Clone, Copy, PartialEq)]
pub(super) struct Options {
    pub height: Option<f32>,
    pub blend: i32,
    pub bridge: BridgeBrush,
    pub hollow: bool,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct BridgeBrush {
    pub lift: i16,
    pub half_width: i32,
    pub deck: BrushId,
    pub railing: Boundary,
    pub tiles: EdgeTiles,
}
impl Default for BridgeBrush {
    fn default() -> Self {
        Self {
            lift: 0,
            half_width: 0,
            deck: art::PLANKS,
            railing: Boundary::Auto,
            tiles: Boundary::Auto.tiles(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub min: Point,
    pub max: Point,
    pub group: u32,
    pub hollow: bool,
    pub foundation: i16,
    pub front: u8,
    pub roof: Roof,
    pub rise: i8,
    pub tiles: HouseTiles,
}

impl Section {
    pub fn contains(&self, p: Point) -> bool {
        (0..2).all(|i| self.min[i] <= p[i] && p[i] <= self.max[i])
    }
    pub fn points(&self) -> impl Iterator<Item = Point> {
        let [x, z] = self.min;
        let [u, v] = self.max;
        (x..=u).flat_map(move |i| (z..=v).map(move |j| [i, j]))
    }
    // A full-width wing flush with one end leaves a square where the two
    // ridges meet. Signs are relative to the hall's cross and ridge axes.
    fn elbow(&self, wing: &Self) -> Option<(i32, i32)> {
        let a = usize::from(self.front % 2 != 0);
        let b = 1 - a;
        let width = self.max[a] - self.min[a];
        if self.group != wing.group
            || self.foundation != wing.foundation
            || self.max[b] - self.min[b] <= width
            || wing.max[b] - wing.min[b] != width
        {
            return None;
        }
        let side = if wing.max[a] + 1 == self.min[a] {
            -1
        } else if wing.min[a] == self.max[a] + 1 {
            1
        } else {
            return None;
        };
        let end = if wing.min[b] == self.min[b] {
            -1
        } else if wing.max[b] == self.max[b] {
            1
        } else {
            return None;
        };
        Some((side, end))
    }
    pub(super) fn side(&self, p: Point) -> Option<u8> {
        DIRECTIONS
            .iter()
            .position(|[dx, dz]| !self.contains([p[0] + dx, p[1] + dz]))
            .map(|i| i as u8)
    }
}

#[derive(Clone, Copy)]
pub(super) struct RoofJoint {
    pub hall: usize,
    pub wing: usize,
    pub side: i32,
    pub end: i32,
}

impl Map {
    pub(super) fn roof_level(&self, s: &Section) -> Level {
        self.storeys
            .iter()
            .rev()
            .find(|(l, storey)| **l > 0 && s.points().any(|q| storey.cells.contains_key(&q)))
            .map_or(0, |(&l, _)| l)
    }

    // Derive the connection from the footprints so rotating, detaching or
    // resizing a section cannot leave a stale reference to another roof.
    pub(super) fn roof_joints(&self) -> Vec<RoofJoint> {
        let mut joints: Vec<RoofJoint> = Vec::new();
        for (hall, s) in self.sections.iter().enumerate() {
            if s.roof != Roof::Gable {
                continue;
            }
            for (wing, w) in self.sections.iter().enumerate() {
                if w.roof != Roof::Gable || s.front % 2 == w.front % 2 || s.rise != w.rise {
                    continue;
                }
                if let Some((side, end)) = s.elbow(w)
                    && self.roof_level(s) == self.roof_level(w)
                    && !joints
                        .iter()
                        .any(|j| [j.hall, j.wing].iter().any(|&i| i == hall || i == wing))
                {
                    joints.push(RoofJoint {
                        hall,
                        wing,
                        side,
                        end,
                    });
                }
            }
        }
        joints
    }

    pub(super) fn roof_partner(&self, idx: usize) -> Option<usize> {
        self.roof_joints().into_iter().find_map(|j| {
            if j.hall == idx {
                Some(j.wing)
            } else if j.wing == idx {
                Some(j.hall)
            } else {
                None
            }
        })
    }

    pub(super) fn section(&self, p: Point) -> Option<&Section> {
        self.sections.iter().find(|s| s.contains(p))
    }
    pub(super) fn valid_sections(&self, valid: impl Fn(BrushId) -> bool + Copy) -> bool {
        let mut seen = BTreeSet::new();
        self.house_floors.iter().all(|(&p, &(floor, _))| {
            p.iter().all(|v| v.unsigned_abs() <= 100000)
                && valid(floor)
                && self
                    .section(p)
                    .is_some_and(|s| s.hollow && s.side(p).is_none())
        }) && self.sections.iter().all(|s| {
            s.front < 4
                && (-2..=8).contains(&s.rise)
                && s.tiles.valid(valid)
                && s.group > 0
                && s.group < u32::MAX
                && s.foundation.unsigned_abs() <= 1024
                && (0..2).all(|i| {
                    s.min[i].unsigned_abs() <= 100000
                        && s.max[i].unsigned_abs() <= 100000
                        && (2..=63).contains(&(s.max[i] - s.min[i]))
                })
                && s.points().all(|p| {
                    seen.insert(p)
                        && self.cells.contains_key(&p)
                        && self.terrain.patch(p).0 == [f32::from(s.foundation) / 16.; 4]
                })
        })
    }
    pub(super) fn building_cell(&self, level: Level, p: Point) -> Cell {
        let mut c = Cell::default();
        if level != 0
            && let Some(s) = self.section(p)
        {
            c.surface.foundation = s.foundation;
        }
        c
    }

    // Existing stairs may already own a landing. Fill only missing tiles,
    // preserving that landing and the cut above every incline.
    fn upper_room(&mut self, s: Section) -> Result<(), String> {
        for q in s.points() {
            let lower = self.cells[&q];
            if lower.surface.incline.is_some() {
                continue;
            }
            if let Some(c) = self.layer(1).get(&q) {
                if c.surface.foundation != s.foundation || (s.side(q).is_some() && c.wall.is_none())
                {
                    return Err(format!("Conflicting upper floor at {}, {}", q[0], q[1]));
                }
                continue;
            }
            let mut c = self.building_cell(1, q);
            c.floor = art::PLANKS;
            if s.side(q).is_some() {
                c.wall = Some(lower.wall.unwrap_or(TIMBER));
            } else {
                c.ceiling = Some(self.ceiling.finish);
            }
            self.layer_mut(1).insert(q, c);
        }
        Ok(())
    }

    fn resize_section(
        &mut self,
        p: Point,
        lo: Point,
        hi: Point,
        blend: i32,
    ) -> Result<String, String> {
        let idx = self
            .sections
            .iter()
            .position(|s| s.contains(p))
            .ok_or("Select a section")?;
        let old = self.sections[idx];
        let new = Section {
            min: lo,
            max: hi,
            ..old
        };
        if !old.points().any(|q| new.contains(q)) {
            return Err("Include part of the selected section".into());
        }
        if self
            .sections
            .iter()
            .any(|n| n.group == old.group && old.touches(n) && !new.touches(n))
        {
            return Err("Keep the shared wall with the adjoining section".into());
        }
        // A single exterior door follows its wall without sliding along it.
        // A framed opening or separately scripted cell needs an explicit edit.
        let mut doors = Vec::new();
        for q in old.points() {
            let c = self.cells[&q];
            let Some(side) = c.facade.facing else {
                continue;
            };
            if old.side(q) != Some(side)
                || c.object.is_none()
                || !(c.facade.entrance == Entrance::Timber || c.gate.is_some())
            {
                continue;
            }
            let axis = 1 - usize::from(side % 2);
            let mut dest = q;
            dest[axis] = if side == 0 || side == 3 {
                lo[axis]
            } else {
                hi[axis]
            };
            if dest[1 - axis] <= lo[1 - axis] || dest[1 - axis] >= hi[1 - axis] {
                return Err("Keep the door away from the corner".into());
            }
            if dest == q {
                continue;
            }
            if c.facade.entrance.frame()
                || c.tile.is_some()
                || c.ground.is_some()
                || c.light.is_some()
                || c.edges != [CellEdge::default(); 4]
                || c.wing.is_some()
            {
                return Err("Clear the changed doorway first".into());
            }
            doors.push((dest, c));
            self.cells.insert(
                q,
                Cell {
                    wall: Some(TIMBER),
                    floor: c.floor,
                    painted_floor: c.painted_floor,
                    ..Default::default()
                },
            );
        }
        // The old pad already matches this elevation. Grade the extension
        // while the new corners are still free of walls.
        self.level_pad(lo, hi, f32::from(old.foundation) / 16., blend)?;
        for q in old
            .points()
            .chain(new.points().filter(|q| !old.contains(*q)))
        {
            let inside = old.contains(q);
            let stays = new.contains(q);
            if inside && stays && old.side(q) == new.side(q) {
                continue;
            }
            let conflict = || format!("Clear the changed wall or floor at {}, {}", q[0], q[1]);
            if self.storeys.values().any(|l| l.cells.contains_key(&q)) {
                return Err(format!(
                    "Another floor at {}, {} blocks resizing",
                    q[0], q[1]
                ));
            }
            if !inside && self.section(q).is_some() {
                return Err(conflict());
            }
            let c = self.cells.get_mut(&q).ok_or_else(conflict)?;
            if c.occupied()
                || c.surface.incline.is_some()
                || c.surface.lift != 0
                || (!inside && (c.wall.is_some() || c.ceiling.is_some()))
            {
                return Err(conflict());
            }
            if let Some((tile, painted)) = self.house_floors.remove(&q) {
                c.floor = tile;
                c.painted_floor = painted;
            }
            if stays && (!new.hollow || new.side(q).is_some()) {
                c.wall = Some(c.wall.unwrap_or(TIMBER));
                c.ceiling = None;
            } else {
                c.wall = None;
                c.ceiling = stays.then_some(self.ceiling.finish);
                if stays {
                    self.house_floors.insert(q, (c.floor, c.painted_floor));
                    c.floor = art::PLANKS;
                }
            }
        }
        for (q, mut door) in doors {
            let wall = self.cells[&q];
            if wall.occupied() || wall.wall.is_none() {
                return Err("Clear the new doorway first".into());
            }
            door.floor = wall.floor;
            door.painted_floor = wall.painted_floor;
            self.cells.insert(q, door);
        }
        self.sections[idx] = new;
        Ok(format!(
            "Resize · {} × {}",
            hi[0] - lo[0] + 1,
            hi[1] - lo[1] + 1
        ))
    }

    pub(super) fn level_pad(
        &mut self,
        lo: Point,
        hi: Point,
        h: f32,
        blend: i32,
    ) -> Result<(), String> {
        for x in lo[0] - blend..=hi[0] + 1 + blend {
            for z in lo[1] - blend..=hi[1] + 1 + blend {
                let q = [x, z];
                let d = (lo[0] - x)
                    .max(x - hi[0] - 1)
                    .max(lo[1] - z)
                    .max(z - hi[1] - 1)
                    .max(0);
                let old = self.terrain.get(q);
                if old == h {
                    continue;
                }
                if !self.editable_corner(q) {
                    if d == 0 {
                        return Err(format!("Protected corner at {x}, {z}"));
                    }
                    continue;
                }
                let t = d as f32 / (blend + 1) as f32;
                self.terrain.set(q, h + (old - h) * t * t * (3. - 2. * t));
            }
        }
        Ok(())
    }

    fn house_door(&mut self, p: Point, source: Option<Point>) -> Result<String, String> {
        let s = *self.section(p).ok_or("Select an outside house wall")?;
        let side = s.side(p).ok_or("Choose the perimeter")?;
        let [dx, dz] = DIRECTIONS[side as usize];
        let outside = [p[0] + dx, p[1] + dz];
        if self.section(outside).is_some()
            || self.cells.get(&outside).is_none_or(|c| c.wall.is_some())
            || self.cells[&p].wall.is_none()
            || self.cells[&p].occupied()
            || (p[0] == s.min[0] || p[0] == s.max[0]) && (p[1] == s.min[1] || p[1] == s.max[1])
        {
            return Err("Choose a clear outer wall away from corners".into());
        }
        let mut door = self.cells[&p];
        let wall = door.wall.take();
        if let Some(old) = source {
            if self.section(old).is_none_or(|other| other.group != s.group)
                || opening::width(&self.cells, old) > 1
            {
                return Err("Choose a single door in the same house".into());
            }
            let was = self.cells[&old];
            if was.object.is_none()
                || was.tile.is_some()
                || was.ground.is_some()
                || was.light.is_some()
                || was.wing.is_some()
            {
                return Err("Choose a door without separate tile events".into());
            }
            // Move only the door's own state. Each site keeps its floor,
            // edge overrides and ceiling.
            let src = self.cells.get_mut(&old).unwrap();
            door.object = src.object.take();
            door.gate = src.gate.take();
            door.facade = std::mem::take(&mut src.facade);
            door.binding = src.binding.take();
            door.fixture = std::mem::take(&mut src.fixture);
            door.heading = std::mem::replace(&mut src.heading, 4);
            src.wall = wall;
        } else {
            door.object = Some(art::OAK_DOOR);
            door.facade.entrance = Entrance::Timber;
        }
        door.facade.facing = Some(side);
        self.cells.insert(p, door);
        Ok("Door ready · use Map to set a destination".into())
    }

    pub(super) fn flight_start(&self, l: Level, p: Point) -> Option<(Point, u8, bool)> {
        let surface = self.layer(l).get(&p)?.surface;
        let incline = surface.incline?;
        let [dx, dz] = DIRECTIONS[incline.direction as usize];
        let n = i32::from(surface.lift) / 3;
        let foot = [p[0] - dx * n, p[1] - dz * n];
        (0..STEPS)
            .all(|i| {
                self.layer(l)
                    .get(&[foot[0] + dx * i as i32, foot[1] + dz * i as i32])
                    .is_some_and(|c| {
                        c.surface.incline == Some(incline) && c.surface.lift == 3 * i as i16
                    })
            })
            .then_some((foot, incline.direction, incline.stairs))
    }

    fn remove_flight(&mut self, l: Level, p: Point) -> Result<bool, String> {
        let (foot, d, stairs) = self.flight_start(l, p).ok_or("Select an intact flight")?;
        let [dx, dz] = DIRECTIONS[d as usize];
        for i in 0..STEPS as i32 {
            let c = self
                .layer_mut(l)
                .get_mut(&[foot[0] + i * dx, foot[1] + i * dz])
                .unwrap();
            if c.occupied() {
                return Err("Clear the flight first".into());
            }
            c.surface = Surface {
                foundation: c.surface.foundation,
                ..Surface::default()
            };
        }
        Ok(stairs)
    }
}

#[derive(Clone, Copy)]
pub(super) enum PlanDrag {
    Bridge(bridge::BridgeDrag),
    House(house::HouseDrag),
}

impl PlanDrag {
    pub fn placement(self, map: &Map, plan: Plan, mouse: [f32; 2]) -> Option<Placement> {
        match self {
            Self::Bridge(grab) => grab.placement(map, plan, mouse),
            Self::House(grab) => grab.placement(map, plan, mouse),
        }
    }
}

// Keep expensive draft creation off the render loop for a stationary pointer.
pub(super) struct Preview {
    pub place: Placement,
    pub revision: u64,
    pub result: Result<(Map, String), String>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Placement {
    pub tool: Build,
    pub start: Point,
    pub end: Point,
    pub level: Level,
    pub dir: u8,
    pub selected: Option<Point>,
    pub options: Options,
}
impl Placement {
    pub fn bounds(self) -> (Point, Point) {
        let mut a = self.start;
        let mut b = self.end;
        if matches!(self.tool, Build::Site(Kind::Door | Kind::MoveDoor)) {
            b = a;
        } else if self.tool.flight() || self.tool == Build::Site(Kind::MoveFlight) {
            let [dx, dz] = DIRECTIONS[self.dir as usize];
            b = [a[0] + dx * STEPS as i32, a[1] + dz * STEPS as i32];
        } else if matches!(self.tool, Build::Site(Kind::Bridge | Kind::ResizeBridge)) {
            let axis = usize::from(a[1] == b[1]);
            a[axis] -= self.options.bridge.half_width;
            b[axis] += self.options.bridge.half_width;
        }
        (
            std::array::from_fn(|i| a[i].min(b[i])),
            std::array::from_fn(|i| a[i].max(b[i])),
        )
    }
    pub fn apply(self, map: &mut Map) -> Result<String, String> {
        let Self {
            tool,
            start: p,
            end,
            level,
            dir,
            selected,
            options: o,
        } = self;
        if p.iter().chain(end.iter()).any(|x| x.unsigned_abs() > 99990)
            || (0..2).any(|i| p[i].abs_diff(end[i]) >= 128)
        {
            return Err("Draw up to 128 × 128 within the map limits".into());
        }
        if tool.flight() || tool == Build::Site(Kind::MoveFlight) {
            let stairs = if tool.flight() {
                tool == Build::Stairs
            } else {
                map.remove_flight(level, selected.ok_or("Select a flight")?)?
            };
            map.place_flight(level, p, dir, stairs)?;
            let h = map.low(level, p, map.layer(level)[&p]);
            return Ok(format!(
                "{} · {h:+.2} to {:+.2}",
                if stairs { "Stairs" } else { "Ramp" },
                h + STOREY
            ));
        }
        let Build::Site(kind) = tool else {
            return Err("Choose a construction tool".into());
        };
        if level != 0 || !map.visual.outdoors {
            return Err("Use outdoor Ground".into());
        }
        if matches!(kind, Kind::Bridge | Kind::ResizeBridge) {
            let replace = if kind == Kind::ResizeBridge {
                Some(selected.ok_or("Select a bridge first")?)
            } else {
                None
            };
            return map.place_bridge(p, end, o.bridge, replace);
        }
        if matches!(kind, Kind::Door | Kind::MoveDoor) {
            return map.house_door(
                p,
                if kind == Kind::MoveDoor {
                    Some(selected.ok_or("Select a door")?)
                } else {
                    None
                },
            );
        }
        let (lo, hi) = self.bounds();
        let size = [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1];
        if kind != Kind::Pad && size.iter().any(|v| !(3..=64).contains(v)) {
            return Err("Draw a house 3 to 64 tiles each way".into());
        }
        if kind == Kind::MoveHouse {
            return map.move_house(selected.ok_or("Select a house")?, lo, o.blend);
        }
        if kind == Kind::Resize {
            return map.resize_section(selected.ok_or("Select a section")?, lo, hi, o.blend);
        }
        let wing = if kind == Kind::Wing {
            Some(
                *selected
                    .and_then(|q| map.section(q))
                    .ok_or("Select the main house first")?,
            )
        } else {
            None
        };
        let h = wing.map_or_else(
            || {
                o.height
                    .unwrap_or_else(|| (map.ground(0, p).at(0., 0.) * 16.).round() / 16.)
            },
            |s| f32::from(s.foundation) / 16.,
        );
        let mut section = Section {
            min: lo,
            max: hi,
            foundation: (h * 16.) as i16,
            front: dir,
            roof: Roof::Gable,
            rise: 0,
            hollow: o.hollow,
            group: 1,
            tiles: HouseTiles::default(),
        };
        if let Some(s) = wing {
            section.group = s.group;
            section.tiles = s.tiles;
            section.hollow = s.hollow;
            if s.roof == Roof::Gable
                && let Some((side, _)) = s.elbow(&section)
            {
                section.front = match (s.front % 2, side) {
                    (0, -1) => 3,
                    (0, _) => 1,
                    (_, -1) => 0,
                    _ => 2,
                };
                section.rise = s.rise;
            }
            if !section.points().any(|q| {
                DIRECTIONS.iter().any(|[dx, dz]| {
                    map.section([q[0] + dx, q[1] + dz])
                        .is_some_and(|n| n.group == s.group)
                })
            }) {
                return Err("Place a wing against an existing house wall".into());
            }
        } else {
            section.group = map
                .sections
                .iter()
                .map(|s| s.group)
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .filter(|n| *n < u32::MAX)
                .ok_or("Too many houses")?;
        }
        for q in section.points() {
            if map.section(q).is_some()
                || map.cells.get(&q).is_none_or(|c| {
                    c.wall.is_some()
                        || c.gate.is_some()
                        || c.facade.entrance.frame()
                        || c.wing.is_some()
                        || c.surface.incline.is_some()
                        || c.surface.lift != 0
                        || (kind != Kind::Pad && (c.occupied() || c.ceiling.is_some()))
                })
                || (kind != Kind::Pad
                    && map
                        .layers()
                        .any(|(l, cells)| l > 0 && cells.contains_key(&q)))
            {
                return Err(format!("Need clear ground at {}, {}", q[0], q[1]));
            }
        }
        map.level_pad(lo, hi, h, o.blend)?;
        if kind != Kind::Pad {
            for q in section.points() {
                for [dx, dz] in DIRECTIONS {
                    let neighbor = [q[0] + dx, q[1] + dz];
                    if !section.contains(neighbor)
                        && map.section(neighbor).is_some()
                        && map.cells[&neighbor].object.is_some()
                    {
                        return Err(format!(
                            "Keep the entrance at {}, {} clear",
                            neighbor[0], neighbor[1]
                        ));
                    }
                }
            }
            for q in section.points() {
                let c = map.cells.get_mut(&q).unwrap();
                if !section.hollow || section.side(q).is_some() {
                    c.wall = Some(TIMBER);
                } else {
                    map.house_floors.insert(q, (c.floor, c.painted_floor));
                    c.floor = art::PLANKS;
                    c.ceiling = Some(map.ceiling.finish);
                    c.surface.height = 10;
                }
            }
            map.sections.push(section);
            if kind == Kind::Wing && map.roof_partner(map.sections.len() - 1).is_some() {
                return Ok(format!(
                    "Add wing · {} × {} · L-shaped roof",
                    size[0], size[1]
                ));
            }
        }
        Ok(format!(
            "{} · {} × {} at {h:+.2}",
            kind.name(),
            size[0],
            size[1]
        ))
    }
}

impl Editor {
    pub(super) fn placement(&self, tool: Build, start: Point, end: Point) -> Placement {
        Placement {
            tool,
            start,
            end,
            level: self.camera.level,
            dir: self.direction,
            selected: self.selected,
            options: self.site,
        }
    }
    pub(super) fn build_draft(
        state: &Snapshot,
        lib: &Library,
        place: Placement,
    ) -> Result<(Map, String), String> {
        let map = &state.project.maps[state.map];
        if place.tool == Build::Site(Kind::MoveDoor)
            && !place
                .selected
                .and_then(|p| map.cells.get(&p)?.object)
                .is_some_and(|id| lib.is_door(id))
        {
            return Err("Select a door first".into());
        }
        let mut draft = map.clone();
        let label = place.apply(&mut draft)?;
        if matches!(place.tool, Build::Site(Kind::Resize | Kind::MoveHouse)) {
            if !draft.valid_openings(|_| true) {
                return Err("Keep the whole framed passage together".into());
            }
            draft.check_house_doors(map, &state.project, lib)?;
        }
        if !draft.valid_sections(|_| true) {
            return Err("Cannot cut through a house foundation".into());
        }
        if !draft.valid_bridges(|_| true) {
            return Err("Keep the bridge deck and banks intact".into());
        }
        if !draft.clearance_ok() {
            return Err("Too little headroom between floors".into());
        }
        draft.refill()?;
        draft.check_landings(&state.project)?;
        Ok((draft, label))
    }
    pub(super) fn construct(&mut self, tool: Build, start: Point, end: Point) {
        self.construct_placement(self.placement(tool, start, end));
    }
    pub(super) fn construct_placement(&mut self, place: Placement) {
        let Placement { tool, start, .. } = place;
        let result = match self.site_preview.take() {
            Some(preview) if preview.place == place && preview.revision == self.state.revision => {
                preview.result
            }
            _ => Self::build_draft(&self.state, &self.lib, place),
        };
        match result {
            Err(reason) => self.message(reason),
            Ok((map, label)) => {
                self.begin();
                *self.map_mut() = map;
                if matches!(tool, Build::Site(Kind::Bridge | Kind::ResizeBridge)) {
                    self.tool = Tool::Select;
                    self.site.bridge = place.options.bridge;
                    self.selected = self.map().bridge_at(start).map(bridge::Bridge::anchor);
                } else if let Build::Site(kind) = tool
                    && kind != Kind::Pad
                {
                    self.tool = Tool::Select;
                    self.selected = Some(start);
                }
                self.message(label);
            }
        }
    }
    pub(super) fn site_action(&mut self, edit: Edit) {
        use Edit::*;
        match edit {
            Sample => self.site.height = None,
            Width(d) => self.edit_bridge(|b| b.half_width = (b.half_width + d).clamp(0, 3)),
            BridgeHeight(d) => self.edit_bridge(|b| b.lift = (b.lift + d).clamp(-1, 1)),
            DeleteBridge => {
                let Some(p) = self.selected else { return };
                let mut draft = self.map().clone();
                if let Err(msg) = draft.delete_bridge(p) {
                    self.message(msg);
                    return;
                }
                self.begin();
                *self.map_mut() = draft;
                self.commit();
                self.site_action(Pick);
            }
            Railings(kind) => {
                self.edit_bridge(|b| b.railing = kind);
                self.materials.clear_focus();
            }
            Blend(d) => self.site.blend = (self.site.blend + d).clamp(0, 8),
            Hollow => self.site.hollow = !self.site.hollow,
            Pick => {
                self.tool = Tool::Select;
                self.selected = None;
                self.materials.clear_focus();
            }
            Upper => {
                let Some(s) = self
                    .selected
                    .and_then(|p| self.map().section(p))
                    .copied()
                    .filter(|s| s.hollow)
                else {
                    return;
                };
                let mut m = self.map().clone();
                if let Err(err) = m.upper_room(s) {
                    self.message(err);
                    return;
                }
                self.begin();
                *self.map_mut() = m;
                self.commit();
                if self.map().has_level(1) {
                    self.floor_action(FloorAction::Switch(1));
                    self.floor_action(FloorAction::Page(building::FloorPage::Floors));
                }
            }
            Start(Kind::RemoveFlight) => {
                if let Some(p) = self.selected {
                    let l = self.camera.level;
                    let mut m = self.map().clone();
                    match m.remove_flight(l, p) {
                        Ok(_) => {
                            self.begin();
                            *self.map_mut() = m;
                            self.commit();
                            self.selected = None;
                            self.tool = Tool::Select;
                        }
                        Err(err) => self.message(err),
                    }
                }
            }
            Start(k) => {
                self.materials.clear_focus();
                self.tool = Tool::Build(Build::Site(k));
                if matches!(k, Kind::House | Kind::Bridge) {
                    self.selected = None;
                }
                if self.mode == Mode::Three {
                    self.mode = Mode::Mixed;
                }
            }
            _ => {
                let Some(idx) = self
                    .selected
                    .and_then(|p| self.map().sections.iter().position(|s| s.contains(p)))
                else {
                    return;
                };
                self.begin();
                let partner = self.map().roof_partner(idx);
                let section = &mut self.map_mut().sections[idx];
                match edit {
                    Roof => {
                        section.roof = library::next(
                            &[world::Roof::Gable, world::Roof::Flat, world::Roof::None],
                            section.roof,
                            1,
                        )
                    }
                    Rise(d) => {
                        let rise = (section.rise + d).clamp(-2, 8);
                        section.rise = rise;
                        if let Some(other) = partner {
                            self.map_mut().sections[other].rise = rise;
                        }
                    }
                    Rotate => section.front = (section.front + 1) % 4,
                    Detach => {
                        let s = self.map_mut().sections.remove(idx);
                        for p in s.points() {
                            self.map_mut().house_floors.remove(&p);
                            if self.map().cells[&p]
                                .object
                                .is_some_and(|id| self.lib.is_door(id))
                            {
                                let c = self.map_mut().cells.get_mut(&p).unwrap();
                                if matches!(c.facade.entrance, Entrance::Auto | Entrance::Timber) {
                                    c.facade.entrance = Entrance::Plain;
                                }
                            }
                        }
                        self.materials.clear_focus();
                        self.tool = Tool::Select;
                    }
                    _ => unreachable!(),
                }
                self.commit();
            }
        }
    }
}
