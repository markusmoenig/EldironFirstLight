//! Plan handles for rectangular sections. The first section of a group is
//! its main house. Moving it carries all wings, moving a wing keeps its joins.
use super::*;
use construction::{Kind, Options, Section};

#[derive(Clone, Copy)]
pub(super) struct HouseDrag {
    anchor: Point,
    origin: [f32; 2],
    // Per axis: minimum edge, no edge, maximum edge. [0,0] moves the body.
    grip: Point,
    blend: i32,
}

impl HouseDrag {
    pub fn placement(
        self,
        map: &Map,
        plan: Plan,
        mouse: [f32; 2],
    ) -> Option<construction::Placement> {
        if !plan.area.has(mouse) {
            return None;
        }
        let s = map.section(self.anchor)?;
        let moving = self.grip == [0, 0];
        let (mut start, mut end) = (s.min, s.max);
        for i in 0..2 {
            let delta = ((mouse[i] - self.origin[i]) / plan.tile).round() as i32;
            if moving || self.grip[i] < 0 {
                start[i] += delta;
            }
            if moving || self.grip[i] > 0 {
                end[i] += delta;
            }
            // Do not flip a dragged edge past the opposite edge.
            if start[i] > end[i] {
                if self.grip[i] < 0 {
                    start[i] = end[i];
                } else {
                    end[i] = start[i];
                }
            }
        }
        if (start, end) == (s.min, s.max) {
            return None;
        }
        Some(construction::Placement {
            tool: Build::Site(if moving {
                Kind::MoveHouse
            } else {
                Kind::Resize
            }),
            start,
            end,
            selected: Some(self.anchor),
            level: 0,
            dir: 0,
            options: Options {
                blend: self.blend,
                ..Default::default()
            },
        })
    }
}

impl Section {
    pub fn plan_bounds(&self, g: Plan) -> Rect {
        let [x, z] = g.xy(self.min[0] as f32 - 0.5, self.min[1] as f32 - 0.5);
        rect(
            x,
            z,
            (self.max[0] - self.min[0] + 1) as f32 * g.tile,
            (self.max[1] - self.min[1] + 1) as f32 * g.tile,
        )
    }
    pub fn handles(&self, g: Plan) -> [(Point, Rect); 8] {
        let r = self.plan_bounds(g);
        let size = (g.tile * 0.7).clamp(5., 13.);
        let short = (size * 0.62).max(3.);
        [
            [-1, -1],
            [1, -1],
            [1, 1],
            [-1, 1],
            [0, -1],
            [1, 0],
            [0, 1],
            [-1, 0],
        ]
        .map(|[x, z]| {
            let w = if z == 0 { short } else { size };
            let h = if x == 0 { short } else { size };
            (
                [x, z],
                rect(
                    r.cx() + (x as f32 * r.w - w) * 0.5,
                    r.cy() + (z as f32 * r.h - h) * 0.5,
                    w,
                    h,
                ),
            )
        })
    }
    pub fn grip_at(&self, g: Plan, mouse: [f32; 2]) -> Option<Point> {
        let r = self.plan_bounds(g);
        let hit = (g.tile * 0.36).clamp(2., 7.);
        if !r.inset(-hit).has(mouse) {
            return None;
        }
        let mut grip = [0, 0];
        for (i, (low, high)) in [(r.x, r.right()), (r.y, r.bottom())]
            .into_iter()
            .enumerate()
        {
            if (mouse[i] - low).abs() <= hit {
                grip[i] = -1;
            } else if (mouse[i] - high).abs() <= hit {
                grip[i] = 1;
            }
        }
        Some(grip)
    }
    pub fn touches(&self, other: &Self) -> bool {
        (0..2).any(|i| {
            let j = 1 - i;
            (self.max[i] + 1 == other.min[i] || other.max[i] + 1 == self.min[i])
                && self.min[j] <= other.max[j]
                && other.min[j] <= self.max[j]
        })
    }
}

impl Editor {
    pub(super) fn grab_house(&mut self, p: Point) {
        let current = self.selected.and_then(|p| self.map().section(p));
        let grip = current.and_then(|s| s.grip_at(self.plan, self.mouse).map(|g| (s.min, g)));
        let Some((anchor, grip)) = grip.or_else(|| self.map().section(p).map(|s| (s.min, [0, 0])))
        else {
            self.site_action(construction::Edit::Pick);
            return;
        };
        if grip == [0, 0] {
            self.select(p);
        }
        self.materials.clear_focus();
        self.drag = Some(Drag::Structure(construction::PlanDrag::House(HouseDrag {
            anchor,
            grip,
            origin: self.mouse,
            blend: self.site.blend,
        })));
    }
}

impl Map {
    pub(super) fn main_section(&self, s: &Section) -> bool {
        self.sections.iter().find(|other| other.group == s.group) == Some(s)
    }

    pub(super) fn check_house_doors(
        &self,
        original: &Map,
        project: &Project,
        lib: &Library,
    ) -> Result<(), String> {
        // Explicit return points belong to the other map. Leave them in place
        // and reject a change that would put a wall over a working landing.
        let clear = |map: &Map, l: Level, p: Point| {
            map.layer(l).get(&p).is_some_and(|c| {
                c.wall.is_none()
                    && c.gate.is_none()
                    && !lib.tile_blocked(project, c)
                    && map.ground(l, p).walkable()
            })
        };
        for other in project.maps.iter().filter(|m| m.id != self.id) {
            for (_, cells) in other.layers() {
                for c in cells.values() {
                    if let Some(gate) = c.gate
                        && gate.map == self.id
                        && let Some(a) = gate.arrival
                        && clear(original, a.level, a.point)
                        && !clear(self, a.level, a.point)
                    {
                        return Err(format!(
                            "Keep the return point at {}, {} clear",
                            a.point[0], a.point[1]
                        ));
                    }
                }
            }
        }
        for s in &self.sections {
            for p in s.points() {
                let c = self.cells[&p];
                if c.facade.entrance.frame() || !c.object.is_some_and(|id| lib.is_door(id)) {
                    continue;
                }
                let Some(side) = s.side(p) else {
                    continue;
                };
                let [dx, dz] = DIRECTIONS[c.facade.facing.unwrap_or(side) as usize];
                let outside = [p[0] + dx, p[1] + dz];
                if original.cells.get(&p) == Some(&c)
                    && original.cells.get(&outside) == self.cells.get(&outside)
                    && original.ground(0, outside) == self.ground(0, outside)
                {
                    continue;
                }
                if self.section(outside).is_some() || !clear(self, 0, outside) {
                    return Err(format!("Keep the entrance at {}, {} clear", p[0], p[1]));
                }
            }
        }
        Ok(())
    }

    pub(super) fn move_house(
        &mut self,
        anchor: Point,
        to: Point,
        blend: i32,
    ) -> Result<String, String> {
        let s = *self.section(anchor).ok_or("Select a house")?;
        let whole = self.main_section(&s);
        let delta = [to[0] - s.min[0], to[1] - s.min[1]];
        let shift = |p: Point| [p[0] + delta[0], p[1] + delta[1]];
        let moving = |other: &Section| other.group == s.group && (whole || *other == s);
        let mut parts = Vec::new();
        let mut source = BTreeSet::new();
        for (idx, part) in self
            .sections
            .iter()
            .enumerate()
            .filter(|(_, part)| moving(part))
        {
            let next = Section {
                min: shift(part.min),
                max: shift(part.max),
                ..*part
            };
            if next
                .min
                .iter()
                .chain(&next.max)
                .any(|v| v.unsigned_abs() > 99990)
            {
                return Err("Outside map limits".into());
            }
            if !whole
                && self
                    .sections
                    .iter()
                    .any(|n| n.group == s.group && part.touches(n) && !next.touches(n))
            {
                return Err("Keep the wing against its adjoining wall".into());
            }
            source.extend(part.points());
            parts.push((idx, next));
        }
        for &p in &source {
            let q = shift(p);
            if source.contains(&q) {
                continue;
            }
            if self.section(q).is_some()
                || self.bridge_at(q).is_some()
                || self.cells.get(&q).is_none_or(|c| {
                    *c != Cell {
                        floor: c.floor,
                        painted_floor: c.painted_floor,
                        ..Default::default()
                    }
                })
                || self.storeys.values().any(|l| l.cells.contains_key(&q))
            {
                return Err(format!("Need clear ground at {}, {}", q[0], q[1]));
            }
        }
        // A flight and its upper landing must travel as a unit.
        for (level, cells) in self.layers() {
            for (&p, c) in cells {
                let Some(incline) = c.surface.incline else {
                    continue;
                };
                if c.surface.lift != 0 {
                    continue;
                }
                let [dx, dz] = DIRECTIONS[incline.direction as usize];
                let moves = level >= 0 && source.contains(&p);
                for i in 1..=STEPS as i32 {
                    let landing = i == STEPS as i32;
                    let q = [p[0] + dx * i, p[1] + dz * i];
                    if moves != ((level >= 0 || (level == -1 && landing)) && source.contains(&q)) {
                        return Err("Keep the stairs and landing together".into());
                    }
                }
            }
        }
        // Read the whole footprint before writing any destination. Most drags
        // overlap the previous site, including moves across a shared wall.
        let mut contents = Vec::new();
        for &p in &source {
            let c = self.cells[&p];
            let floor = self.house_floors.remove(&p);
            let (tile, painted) = floor.unwrap_or((c.floor, c.painted_floor));
            self.cells.insert(
                p,
                Cell {
                    floor: tile,
                    painted_floor: painted,
                    ..Default::default()
                },
            );
            contents.push((p, c, floor.is_some()));
        }
        for (idx, part) in parts {
            self.level_pad(part.min, part.max, f32::from(part.foundation) / 16., blend)?;
            self.sections[idx] = part;
        }
        for (p, mut c, interior) in contents {
            let q = shift(p);
            let ground = self.cells[&q];
            if interior {
                self.house_floors
                    .insert(q, (ground.floor, ground.painted_floor));
            } else {
                c.floor = ground.floor;
                c.painted_floor = ground.painted_floor;
            }
            if let Some(w) = &mut c.wing {
                w.host = shift(w.host);
            }
            self.cells.insert(q, c);
        }
        for (&l, storey) in &mut self.storeys {
            if l < 0 {
                continue;
            }
            let upper: Vec<_> = source
                .iter()
                .filter_map(|&p| storey.cells.remove(&p).map(|c| (shift(p), c)))
                .collect();
            for (p, mut c) in upper {
                if let Some(w) = &mut c.wing {
                    w.host = shift(w.host);
                }
                storey.cells.insert(p, c);
            }
        }
        if self.arrival.level >= 0
            && source.contains(&self.arrival.point)
            && self
                .layer(self.arrival.level)
                .get(&shift(self.arrival.point))
                .is_some_and(|c| c.wall.is_none())
        {
            self.arrival.point = shift(self.arrival.point);
        }
        let label = if whole { "Move house" } else { "Move wing" };
        Ok(format!("{label} · {}, {}", to[0], to[1]))
    }
}
