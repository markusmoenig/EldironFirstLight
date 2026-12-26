use super::*;
use crate::terrain::Patch;

// Clay Fine tiles without the dark west border painted into Clay Rough.
const PATH_CLAY: BrushId = 67;

impl Map {
    pub(super) fn start_camera(&self) -> Camera {
        let mut camera = self.arrival.camera();
        // Look gently down the approach when an outdoor spawn faces downhill.
        let [dx, dz] = camera.forward();
        let patch = self.ground(camera.level, camera.point());
        let delta = patch.at(dx * 0.5, dz * 0.5) - patch.at(-dx * 0.5, -dz * 0.5);
        camera.pitch = (delta * 0.6).clamp(-0.24, 0.24);
        camera
    }
    pub(super) fn ground(&self, level: Level, p: Point) -> Patch {
        if level == 0 && self.visual.outdoors && !self.terrain.is_empty() {
            self.terrain.patch(p)
        } else {
            Patch([0.; 4])
        }
    }
    pub(super) fn floor_art(&self, level: Level, p: Point, c: Cell) -> BrushId {
        if !c.painted_floor && !self.ground(level, p).walkable() {
            109
        } else {
            c.floor
        }
    }
    pub(super) fn floor_at(&self, l: Level, p: Point, c: Cell, dx: f32, dz: f32) -> f32 {
        c.surface.at(l, dx, dz) + self.ground(l, p).at(dx, dz)
    }
    pub(super) fn low(&self, l: Level, p: Point, c: Cell) -> f32 {
        c.surface.base(l) + self.ground(l, p).min()
    }
    pub(super) fn high(&self, l: Level, p: Point, c: Cell) -> f32 {
        c.surface.peak(l) + self.ground(l, p).max()
    }

    // The riverbed goes under a storey-one deck. Each abutment meets the
    // ground at height 3, with a full three tiles of descent to the bed.
    pub(super) fn sculpt_valley(&mut self) {
        self.arrival.point = [0, 16];
        let [gx, gz] = CRYPT_GATE;
        let hill = |x: f32, z: f32, r: f32| (1. - (x * x + z * z) / (r * r)).max(0.).powi(2);
        for i in -15..=16 {
            for j in -13..=22 {
                let x = i as f32 - 0.5;
                let z = j as f32 - 0.5;
                let valley =
                    3. + (z - 10.5).clamp(0., 6.) * 0.375 + (-z - 0.5).clamp(0., 4.) * 0.25;
                let mut h = valley
                    + 4.2 * hill(x + 9., z + 7., 6.)
                    + 2.5 * hill(x - 7., z - 15., 5.)
                    + 3.2 * hill(x + 9., z - 12., 6.)
                    + 4. * hill(x + 3., z + 10., 4.)
                    + 3. * hill(x - 8., z + 6., 5.);
                // The stream meanders away from the crossing.
                let centre = 7. + (x.abs() - 2.).clamp(0., 3.) * 0.37 * (x * 0.53).sin();
                let bank = ((z - centre).abs() - 1.5).max(0.);
                let width = 1. + (x.abs() - 2.).clamp(0., 4.) * 0.75;
                h *= (bank / width).min(1.);
                // Flare the channel on both sides of the narrow bridgeheads.
                let flare = ((x.abs() - 1.5) / 2.).clamp(0., 1.);
                let shore = ((z - 7.25).abs() - 2.5).clamp(0., 1.5) / 1.5;
                if (6..=10).contains(&j) {
                    h *= 1. - 0.5 * flare * (1. - shore);
                }
                if (2..=11).contains(&i) && (-4..=5).contains(&j) {
                    h = 3.;
                } else if (gx - 3..=gx + 4).contains(&i) && (gz - 2..=gz + 1).contains(&j) {
                    h = 4.;
                }
                self.terrain.set([i, j], h);
            }
        }
        let path = |z| match z {
            11..=12 => 1,
            14..=15 => -1,
            _ => 0,
        };
        for x in -15i32..=15 {
            for z in -13i32..=21 {
                let p = [x, z];
                let n = (x * 137 + z * 53 + 13 * x * z + 3 * x * x + 7 * z * z).rem_euclid(101);
                let c = self.cells.entry(p).or_default();
                let patch = self.terrain.patch(p);
                // Keep trees off the approach and out of the isometric foreground.
                let clearing = (gx - 4..=1).contains(&x) && (gz..=4).contains(&z);
                c.floor = [49, 62, 63, 76][n as usize % 4];
                if patch.max() <= 0.75 {
                    c.floor = if n < 68 { 110 } else { 111 };
                    if x.abs() > 2 && n < 21 {
                        c.object = Some(22);
                    }
                } else if z >= 10 && (x - path(z)).abs() <= 1 {
                    // Carry the previous row into each bend so the dirt
                    // connects along an edge instead of only at a corner.
                    c.floor = if x == path(z) || x == path(z - 1) {
                        PATH_CLAY
                    } else {
                        87
                    };
                } else if !patch.walkable() {
                    c.floor = 109;
                } else if x.abs() >= 13
                    || z >= 20
                    || z <= -10
                    || (!clearing && x.abs() >= 4 && n < 19)
                {
                    c.object = Some(if n < 50 { 26 } else { 25 });
                } else if n < 40 {
                    c.object = Some([37, 38, 40, 42][n as usize % 4]);
                }
            }
        }
        for p in [[-5, 13], [6, 12], [-5, 10], [3, 17], [-4, 18]] {
            self.cells.get_mut(&p).unwrap().object = Some(26);
        }
        for p in [[-2, 11], [-3, 12], [2, 11]] {
            self.cells.get_mut(&p).unwrap().object = None;
        }
        // The west fork bends uphill to the cemetery. The east fork
        // continues straight across the courtyard to the tavern.
        for z in gz..=4 {
            let centre = (z - 3).clamp(gx, 0);
            for x in centre - 1..=centre + 1 {
                let c = self.cells.get_mut(&[x, z]).unwrap();
                c.object = None;
                c.floor = match x - centre {
                    -1 => 69,
                    1 => 72,
                    _ if z % 3 == 0 => 71,
                    _ => 70,
                };
            }
        }
        for x in 0..=6 {
            let c = self.cells.get_mut(&[x, 2]).unwrap();
            c.floor = 70;
            c.object = None;
        }
        for z in gz - 2..=gz {
            for x in gx - 2..=gx + 2 {
                let c = self.cells.get_mut(&[x, z]).unwrap();
                c.object = None;
                if [x, z] == CRYPT_GATE {
                    c.object = Some(art::OAK_DOOR);
                } else {
                    c.wall = Some(WALL);
                }
            }
        }
        for p in [[gx - 2, gz + 2], [gx + 2, gz + 2], [-5, 0], [-1, 0]] {
            self.cells.get_mut(&p).unwrap().object = Some(312);
        }
        for p in [[-1, -3], [0, -6]] {
            self.cells.get_mut(&p).unwrap().object = Some(26);
        }
        // Keep the tree on the canyon lip below the cemetery sightline.
        self.cells.get_mut(&[-5, 2]).unwrap().object = Some(art::SMALL_TREE);
        self.cells.get_mut(&[1, 1]).unwrap().object = Some(28);
        self.place_bridge(
            [0, 10],
            [0, 4],
            construction::BridgeBrush {
                half_width: 1,
                ..Default::default()
            },
            None,
        )
        .expect("starter bridge");
        // Clear the tavern pad and branch the cobbled approach to the cask room.
        for x in 2..=10 {
            for z in -4..=4 {
                let c = self.cells.get_mut(&[x, z]).unwrap();
                c.object = None;
                if x == 4 && (-1..=2).contains(&z) {
                    c.floor = 70;
                }
            }
        }
        self.cells.get_mut(&[3, 0]).unwrap().object = Some(708);
        self.cells.get_mut(&[5, 0]).unwrap().object = Some(469);
        self.cells.get_mut(&[5, 4]).unwrap().object = Some(469);
        for p in [
            [5, 3],
            [2, 0],
            [-2, 4],
            [2, 4],
            [gx - 1, gz + 1],
            [gx + 1, gz + 1],
        ] {
            let c = self.cells.get_mut(&p).unwrap();
            c.object = Some(TORCH);
            c.light = Some(Light::default());
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Water,
    Pad,
    Tiles(BrushId),
    Corner,
    Raise,
    Lower,
    Smooth,
    Flatten,
    Cliff,
    Path,
}
impl Shape {
    pub fn label(self) -> &'static str {
        match self {
            Self::Water => "Water",
            Self::Pad => "Level pad",
            Self::Tiles(_) => "Paint tiles",
            Self::Corner => "Corner height",
            Self::Raise => "Raise",
            Self::Lower => "Lower",
            Self::Smooth => "Smooth",
            Self::Flatten => "Flatten",
            Self::Cliff => "Cliff",
            Self::Path => "Path",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Adjust {
    Radius,
    Strength,
    Falloff,
    Contours,
    AutoRock,
}
#[derive(Clone, Copy)]
pub(super) struct Sculpt {
    pub radius: i32,
    pub strength: f32,
    pub falloff: f32,
    pub contours: bool,
    pub auto_rock: bool,
}
impl Default for Sculpt {
    fn default() -> Self {
        Self {
            radius: 3,
            strength: 0.5,
            falloff: 0.8,
            contours: true,
            auto_rock: false,
        }
    }
}
impl Editor {
    pub(super) fn terrain_settings(&self) -> Sculpt {
        if matches!(self.tool, Tool::Sculpt(Shape::Tiles(_))) {
            Sculpt {
                radius: self.paint_radius,
                contours: false,
                ..self.sculpt
            }
        } else {
            self.sculpt
        }
    }
    pub(super) fn terrain_slider(&mut self, r: Rect, a: Adjust) {
        let t = ((self.mouse[0] - r.x) / r.w).clamp(0., 1.);
        match a {
            Adjust::Radius => {
                let radius = 1 + (t * 9.).round() as i32;
                if matches!(self.tool, Tool::Sculpt(Shape::Tiles(_))) {
                    self.paint_radius = radius;
                } else {
                    self.sculpt.radius = radius;
                }
            }
            Adjust::Strength => self.sculpt.strength = (1. + (t * 15.).round()) / 16.,
            Adjust::Falloff => self.sculpt.falloff = (t * 20.).round() / 20.,
            Adjust::Contours => self.sculpt.contours = !self.sculpt.contours,
            Adjust::AutoRock => self.sculpt.auto_rock = !self.sculpt.auto_rock,
        }
    }
    pub(super) fn terrain_stroke(&mut self, last: Option<Point>, target: f32, brush: Shape) {
        if !self.plan.area.has(self.mouse) {
            self.drag = Some(Drag::Sculpt(None, target, brush));
            return;
        }
        let q = self.plan.at(self.mouse);
        if last == Some(q) {
            return;
        }
        let start = last.unwrap_or(q);
        let n = (start[0] - q[0]).abs().max((start[1] - q[1]).abs()).max(1);
        let settings = self.terrain_settings();
        let old = &self.before.as_ref().unwrap().project.maps[self.state.map];
        let map = &mut self.state.project.maps[self.state.map];
        for i in 1..=n {
            let p = std::array::from_fn(|j| {
                start[j] + ((q[j] - start[j]) as f32 * i as f32 / n as f32).round() as i32
            });
            map.stamp(old, p, target, brush, settings);
        }
        self.drag = Some(Drag::Sculpt(Some(q), target, brush));
    }
}

impl Map {
    // Every dab reads the undisturbed surface. Keep the strongest influence
    // per corner so backtracking or a higher pointer event rate adds no spikes.
    fn stamp(&mut self, old: &Map, [x, z]: Point, target: f32, brush: Shape, settings: Sculpt) {
        let r = settings.radius;
        if let Shape::Tiles(id) = brush {
            self.paint_ground([x, z], r, id, settings.auto_rock);
            return;
        }
        let radius = r as f32;
        let strength = settings.strength;
        for i in x - r + 1..=x + r {
            for j in z - r + 1..=z + r {
                let q = [i, j];
                let d = ((i - x) as f32 - 0.5).hypot((j - z) as f32 - 0.5);
                if d > radius {
                    continue;
                }
                if !old.editable_corner(q) {
                    continue;
                }
                let t = ((radius - d) / ((radius - 0.71).max(0.01) * settings.falloff).max(0.001))
                    .clamp(0., 1.);
                let w = t * t * (3. - 2. * t);
                let initial = old.terrain.get(q);
                let delta = match brush {
                    Shape::Water | Shape::Pad | Shape::Tiles(_) | Shape::Corner => unreachable!(),
                    Shape::Raise => strength * w,
                    Shape::Lower => -strength * w,
                    Shape::Smooth | Shape::Path => {
                        (old.terrain.average(q, |v| old.has_corner(v)) - initial) * strength * w
                    }
                    Shape::Flatten => (target - initial) * strength * w,
                    Shape::Cliff => strength * 3. * w.sqrt(),
                };
                if delta.abs() > (self.terrain.get(q) - initial).abs() {
                    self.terrain.set(q, initial + delta);
                }
            }
        }
        if brush == Shape::Path {
            self.paint_ground([x, z], r, PATH_CLAY, false);
        }
    }

    pub(super) fn has_corner(&self, [x, z]: Point) -> bool {
        [[x, z], [x - 1, z], [x, z - 1], [x - 1, z - 1]]
            .iter()
            .any(|p| self.cells.contains_key(p))
    }

    pub(super) fn editable_corner(&self, [i, j]: Point) -> bool {
        let mut touches = false;
        let locked = [[i - 1, j - 1], [i, j - 1], [i - 1, j], [i, j]]
            .iter()
            .any(|p| {
                if let Some(c) = self.cells.get(p) {
                    touches = true;
                    c.wall.is_some()
                        || c.gate.is_some()
                        || c.surface.incline.is_some()
                        || c.wing.is_some()
                        || c.facade.entrance.frame()
                        || self.section(*p).is_some()
                        || self.bridge_at(*p).is_some_and(|b| b.bank(*p))
                } else {
                    self.layer(1).contains_key(p)
                }
            });
        touches && !locked
    }
    pub(super) fn paintable_ground(&self, p: Point) -> bool {
        self.cells
            .get(&p)
            .is_some_and(|c| c.wall.is_none() && c.gate.is_none() && c.surface.incline.is_none())
    }

    fn paint_ground(&mut self, point: Point, r: i32, id: BrushId, auto_rock: bool) {
        for p in paint_disk(point, r) {
            if self.paintable_ground(p)
                && let Some(cell) = self.cells.get_mut(&p)
            {
                if cell.floor != id {
                    cell.ground = None;
                }
                cell.floor = id;
                cell.painted_floor = !auto_rock;
            }
        }
    }
}

/// Share the footprint between the plan preview and the actual stroke.
pub(super) fn paint_disk([x, z]: Point, r: i32) -> impl Iterator<Item = Point> {
    (1 - r..r).flat_map(move |i| {
        (1 - r..r).filter_map(move |j| {
            (4 * (i * i + j * j) <= (2 * r - 1).pow(2)).then_some([x + i, z + j])
        })
    })
}

impl Editor {
    pub(super) fn generate_valley(&mut self) {
        if !self.map().cells.is_empty()
            || !self.map().storeys.is_empty()
            || !self.map().terrain.is_empty()
        {
            self.message("Add an empty map for the valley");
            return;
        }
        let mut valley = Map::valley();
        valley.id = self.map().id;
        valley.name = self.map().name.clone();
        valley.visual = self.map().visual;
        valley.perspective = self.map().perspective;
        valley.visual.outdoors = true;
        self.begin();
        *self.map_mut() = valley;
        self.switch_map(self.state.map);
        self.mode = Mode::Plan;
        self.tool = Tool::Select;
        self.commit();
        self.message("Valley ready. Link the three local doors in Map.");
    }
}
