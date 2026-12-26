//! Water is a horizontal surface, independent of the painted ground below.
//! Only the source and absolute level are authored. Rebuild the wet triangles
//! on load and after edits, never during drawing or movement.
use super::*;
use std::collections::BTreeMap;

const WADE: f32 = 0.75;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Basin {
    pub seed: Point,
    pub height: i16,
    #[serde(skip)]
    pub wet: BTreeMap<Point, u8>,
    #[serde(skip)]
    pub open: bool,
}

impl Basin {
    pub fn new(seed: Point, height: i16) -> Self {
        Self {
            seed,
            height,
            wet: Default::default(),
            open: false,
        }
    }
    // Signed depths interpolate along the same diagonal in Plan and 3D.
    // A dry diagonal can isolate the opposite corner even below the surface.
    pub fn depths(&self, p: Point, ground: [f32; 4], base: f32) -> [f32; 4] {
        let mut depths = ground.map(|h| self.level() - base - h);
        match self.wet[&p] {
            1 => depths[3] = 0.,
            2 => depths[0] = 0.,
            _ => {}
        }
        depths
    }
    pub fn level(&self) -> f32 {
        f32::from(self.height) / 16.
    }
}

impl Map {
    fn bed(&self, p: Point) -> Option<[f32; 4]> {
        let c = self.cells.get(&p)?;
        if !self.visual.outdoors
            || c.wall.is_some()
            || c.gate.is_some()
            || c.surface.incline.is_some()
            || self.section(p).is_some()
        {
            return None;
        }
        Some(self.ground(0, p).0.map(|h| h + c.surface.base(0)))
    }

    fn flood(&self, basin: &mut Basin) -> Result<(), &'static str> {
        let level = basin.level();
        if !(-1024..=1024).contains(&basin.height)
            || basin.seed.iter().any(|v| v.unsigned_abs() > 100000)
        {
            return Err("Invalid water source or level");
        }
        let [a, b, c, d] = self.bed(basin.seed).ok_or("Choose open outdoor ground")?;
        if a.min(b).min(c).min(d) >= level {
            return Err("Raise water above the bed");
        }
        // A dry NE–SW diagonal separates two pockets in a saddle.
        let mut pending = vec![(basin.seed, if a.min(b).min(c) < level { 1 } else { 2 })];
        basin.wet.clear();
        basin.open = false;
        while let Some((p @ [x, z], tri)) = pending.pop() {
            let mask = basin.wet.entry(p).or_default();
            if *mask & tri != 0 {
                continue;
            }
            *mask |= tri;
            if level >= self.cap(0, p, self.cells[&p]) {
                return Err("Water would reach a floor above");
            }
            let h = self.bed(p).unwrap();
            if h[1].min(h[2]) < level {
                pending.push((p, 3 - tri));
            }
            let sides = if tri == 1 { [0, 3] } else { [1, 2] };
            for i in sides {
                let [u, v] = [[0, 1], [1, 3], [2, 3], [0, 2]][i];
                if h[u].min(h[v]) >= level {
                    continue;
                }
                let [dx, dz] = DIRECTIONS[i];
                let q = [x + dx, z + dz];
                if self.barrier(0, p, q) {
                    continue;
                }
                if let Some(other) = self.bed(q) {
                    let [j, k] = [[2, 3], [0, 2], [0, 1], [1, 3]][i];
                    if other[j].min(other[k]) < level {
                        pending.push((q, 3 - tri));
                    }
                } else if !self.cells.contains_key(&q) {
                    basin.open = true;
                }
            }
        }
        Ok(())
    }

    pub(super) fn refill(&mut self) -> Result<(), &'static str> {
        let mut water = Vec::with_capacity(self.water.len());
        let mut occupied = std::collections::BTreeSet::new();
        for source in &self.water {
            let mut basin = Basin::new(source.seed, source.height);
            self.flood(&mut basin)?;
            if basin.wet.keys().any(|&p| !occupied.insert(p)) {
                return Err("Water overlaps another basin");
            }
            water.push(basin);
        }
        self.water = water;
        if self.too_deep(self.arrival.level, self.arrival.point) {
            return Err("Water too deep at arrival");
        }
        Ok(())
    }

    pub(super) fn check_landings(&self, project: &Project) -> Result<(), &'static str> {
        if !self.water.is_empty()
            && project
                .maps
                .iter()
                .flat_map(Map::layers)
                .flat_map(|(_, cells)| cells.values())
                .filter_map(|c| c.gate)
                .filter(|gate| gate.map == self.id)
                .filter_map(|gate| gate.arrival)
                .any(|a| self.too_deep(a.level, a.point))
        {
            return Err("Water too deep at a return point");
        }
        Ok(())
    }
    pub(super) fn water_at(&self, level: Level, p: Point) -> Option<&Basin> {
        if level != 0 {
            return None;
        }
        self.water.iter().find(|b| b.wet.contains_key(&p))
    }
    pub(super) fn can_wade(&self, level: Level, p: Point, floor: f32) -> bool {
        self.water_at(level, p)
            .is_none_or(|b| b.level() - floor <= WADE)
    }
    pub(super) fn too_deep(&self, level: Level, p: Point) -> bool {
        self.water_at(level, p)
            .is_some_and(|b| b.level() - self.floor_at(0, p, self.cells[&p], 0., 0.) > WADE)
    }
}
impl Editor {
    pub(super) fn wade_speed(&self) -> f32 {
        let c = self.camera;
        if self.playing.is_some()
            && self
                .map()
                .water_at(c.level, c.point())
                .is_some_and(|b| b.level() > self.map().elevation(c))
        {
            0.55
        } else {
            1.
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Edit {
    Nudge(i16),
    Apply,
    Cancel,
    Remove,
}
pub(super) struct Draft {
    pub index: usize,
    pub seed: Point,
    pub height: i16,
    pub preview: Result<Map, &'static str>,
}

impl Editor {
    pub(super) fn water_click(&mut self, p: Point) {
        if self.camera.level != 0 || !self.map().visual.outdoors {
            self.message("Use Water on outdoor Ground");
            return;
        }
        let map = self.map();
        if let Some(index) = map.water.iter().position(|b| b.wet.contains_key(&p)) {
            let b = &map.water[index];
            self.preview_water(index, b.seed, b.height);
        } else if let Some(h) = map.bed(p) {
            let low = h.into_iter().reduce(f32::min).unwrap();
            self.preview_water(
                map.water.len(),
                p,
                ((low + WADE) * 16.).round().clamp(-1024., 1024.) as i16,
            );
        } else {
            self.message("Choose open ground in the basin");
        }
    }
    fn preview_water(&mut self, index: usize, seed: Point, height: i16) {
        let mut map = self.map().clone();
        let basin = Basin::new(seed, height);
        if index == map.water.len() {
            map.water.push(basin);
        } else {
            map.water[index] = basin;
        }
        let preview = map
            .refill()
            .and_then(|_| map.check_landings(&self.state.project))
            .map(|_| map);
        self.water = Some(Draft {
            index,
            seed,
            height,
            preview,
        });
    }
    pub(super) fn water_level(&mut self, height: i16) {
        if let Some(d) = &self.water {
            self.preview_water(d.index, d.seed, height.clamp(-1024, 1024));
        }
    }
    pub(super) fn edit_water(&mut self, action: Edit) {
        let Some(d) = &self.water else { return };
        match action {
            Edit::Nudge(n) => self.water_level(d.height + n),
            Edit::Cancel => self.water = None,
            Edit::Remove | Edit::Apply => {
                let d = self.water.take().unwrap();
                self.begin();
                if action == Edit::Remove {
                    self.map_mut().water.remove(d.index);
                } else if let Ok(map) = d.preview {
                    self.map_mut().water = map.water;
                }
                self.commit();
            }
        }
    }
}
