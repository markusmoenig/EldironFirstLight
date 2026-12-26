//! A bridge owns a rectangular deck on Floor +1 and the Ground tiles cut
//! at its ends. All edits run on a draft, including restoration of old cuts.
use super::*;
use construction::BridgeBrush;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Bridge {
    pub start: Point,
    pub end: Point,
    pub brush: BridgeBrush,
    cuts: Vec<(Point, Cell)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Handle {
    Start,
    End,
    Side(i32),
    Deck,
}

#[derive(Clone, Copy)]
pub(super) struct BridgeDrag {
    handle: Handle,
    origin: [f32; 2],
    anchor: Point,
}

impl BridgeDrag {
    // Work from the original grab point on every frame. This keeps the deck
    // under the cursor and makes a click (or dragging back) a no-op.
    pub fn placement(
        self,
        map: &Map,
        plan: Plan,
        mouse: [f32; 2],
    ) -> Option<construction::Placement> {
        if !plan.area.has(mouse) {
            return None;
        }
        let b = map.bridge_at(self.anchor)?;
        let mut start = b.start;
        let mut end = b.end;
        let mut brush = b.brush;
        let delta: Point =
            std::array::from_fn(|i| ((mouse[i] - self.origin[i]) / plan.tile).round() as i32);
        let axis = b.axis();
        match self.handle {
            Handle::Start => start[axis] += delta[axis],
            Handle::End => end[axis] += delta[axis],
            Handle::Side(sign) => {
                brush.half_width = (brush.half_width + sign * delta[1 - axis]).clamp(0, 3)
            }
            Handle::Deck => {
                for i in 0..2 {
                    start[i] += delta[i];
                    end[i] += delta[i];
                }
            }
        }
        if (start, end, brush) == (b.start, b.end, b.brush) {
            return None;
        }
        Some(construction::Placement {
            tool: Build::Site(construction::Kind::ResizeBridge),
            start,
            end,
            level: 0,
            dir: 0,
            selected: Some(self.anchor),
            options: construction::Options {
                bridge: brush,
                ..Default::default()
            },
        })
    }
}

impl Bridge {
    pub fn handles(&self, plan: Plan) -> [(Handle, Rect); 4] {
        let [sx, sy] = plan.xy(self.start[0] as f32, self.start[1] as f32);
        let [ex, ey] = plan.xy(self.end[0] as f32, self.end[1] as f32);
        let size = (plan.tile * 0.72).clamp(5., 14.);
        let endpoint = |x, y| rect(x - size / 2., y - size / 2., size, size);
        let side = |sign| {
            let offset = sign * (self.brush.half_width as f32 + 0.5) * plan.tile;
            let (x, y) = ((sx + ex) * 0.5, (sy + ey) * 0.5);
            let thickness = (plan.tile * 0.45).clamp(2., 9.);
            if self.axis() == 1 {
                rect(x + offset - thickness / 2., y - size / 2., thickness, size)
            } else {
                rect(x - size / 2., y + offset - thickness / 2., size, thickness)
            }
        };
        [
            (Handle::Start, endpoint(sx, sy)),
            (Handle::End, endpoint(ex, ey)),
            (Handle::Side(-1), side(-1.)),
            (Handle::Side(1), side(1.)),
        ]
    }

    pub fn handle_at(&self, plan: Plan, mouse: [f32; 2]) -> Option<Handle> {
        let a = self.axis();
        let cross = 1 - a;
        let p = plan.at(mouse);
        for (handle, r) in self.handles(plan) {
            match handle {
                Handle::Deck => continue,
                Handle::Side(_) => {
                    // Keep the middle of even a single-tile deck available to move.
                    let centre = [r.cx(), r.cy()];
                    let on_edge =
                        (mouse[cross] - centre[cross]).abs() <= (plan.tile * 0.28).min(7.);
                    let along = (mouse[a] - centre[a]).abs()
                        <= self.start[a].abs_diff(self.end[a]) as f32 * 0.5 * plan.tile;
                    if on_edge && along {
                        return Some(handle);
                    }
                }
                Handle::Start | Handle::End => {
                    let centre = [r.cx(), r.cy()];
                    let radius = (plan.tile * 0.5).max(8.).min(plan.tile * 0.8);
                    if (0..2).all(|i| (centre[i] - mouse[i]).abs() <= radius) {
                        return Some(handle);
                    }
                }
            }
        }
        self.contains(p).then_some(Handle::Deck)
    }

    fn axis(&self) -> usize {
        usize::from(self.start[0] == self.end[0])
    }
    fn valid_shape(&self) -> bool {
        let a = self.axis();
        self.start
            .iter()
            .chain(&self.end)
            .all(|x| x.unsigned_abs() <= 99990)
            && self.start[1 - a] == self.end[1 - a]
            && (3..128).contains(&self.start[a].abs_diff(self.end[a]))
            && (0..=3).contains(&self.brush.half_width)
            && (-1..=1).contains(&self.brush.lift)
            && matches!(
                self.brush.railing,
                Boundary::Auto | Boundary::Open | Boundary::Rail
            )
    }
    pub fn bounds(&self) -> (Point, Point) {
        let a = 1 - self.axis();
        let mut lo = std::array::from_fn(|i| self.start[i].min(self.end[i]));
        let mut hi = std::array::from_fn(|i| self.start[i].max(self.end[i]));
        lo[a] -= self.brush.half_width;
        hi[a] += self.brush.half_width;
        (lo, hi)
    }
    pub(super) fn points(&self) -> impl Iterator<Item = Point> {
        let ([x, z], [u, v]) = self.bounds();
        (x..=u).flat_map(move |i| (z..=v).map(move |j| [i, j]))
    }
    pub fn bank(&self, p: Point) -> bool {
        let a = self.axis();
        p[a] == self.start[a] || p[a] == self.end[a]
    }
    // A cut may include a run of level approach tiles, then one tile
    // dropping to the channel. Never tunnel through a mid-span obstruction.
    fn bank_cuts(&self, map: &Map, height: f32) -> bool {
        let a = self.axis();
        let step = (self.end[a] - self.start[a]).signum();
        let mut remaining: BTreeSet<_> = self.cuts.iter().map(|&(p, _)| p).collect();
        if remaining.len() != self.cuts.len() {
            return false;
        }
        for offset in -self.brush.half_width..=self.brush.half_width {
            let mut count = 0;
            for (mut p, dir) in [(self.start, step), (self.end, -step)] {
                p[1 - a] += offset;
                loop {
                    p[a] += dir;
                    if !remaining.remove(&p) {
                        break;
                    }
                    count += 1;
                    if map.ground(0, p).0 != [height; 4] {
                        break;
                    }
                }
            }
            if count > 2 && count == self.length() {
                return false;
            }
        }
        remaining.is_empty()
    }
    pub fn contains(&self, p: Point) -> bool {
        let (lo, hi) = self.bounds();
        (0..2).all(|i| lo[i] <= p[i] && p[i] <= hi[i])
    }
    pub fn anchor(&self) -> Point {
        std::array::from_fn(|i| self.start[i] + (self.end[i] - self.start[i]).signum())
    }
    fn deck(&self, p: Point, bank: f32) -> Cell {
        let mut c = Cell {
            floor: self.brush.deck,
            ..Default::default()
        };
        c.surface.foundation = ((bank - STOREY) * 16.) as i16;
        c.surface.lift = self.brush.lift;
        let rail = CellEdge::new(self.brush.railing, self.brush.tiles);
        let cross = 1 - self.axis();
        let (low, high) = if cross == 0 { (3, 1) } else { (0, 2) };
        let offset = p[cross] - self.start[cross];
        if offset == -self.brush.half_width {
            c.edges[low] = rail;
        }
        if offset == self.brush.half_width {
            c.edges[high] = rail;
        }
        c
    }
    pub fn height(&self, map: &Map) -> f32 {
        map.ground(0, self.start).min() + f32::from(self.brush.lift) * 0.25
    }
    pub fn clearance(&self, map: &Map) -> String {
        let h = self.height(map) - 0.25;
        let space = self
            .points()
            .filter(|&p| !self.bank(p))
            .filter_map(|p| {
                let ground = map.high(0, p, *map.cells.get(&p)?);
                Some(h - map.water_at(0, p).map_or(ground, |b| ground.max(b.level())))
            })
            .reduce(f32::min);
        space.map_or_else(|| "Open below".into(), |n| format!("{n:.2} clear"))
    }
    pub fn length(&self) -> u32 {
        let a = self.axis();
        self.start[a].abs_diff(self.end[a]) - 1
    }
}

// Only plain ground is eligible for a reversible cut. Never hide a binding,
// object, custom edge or other authored feature inside a bridge record.
fn cuttable(c: Cell) -> bool {
    c.surface.incline.is_none()
        && c.surface.valid()
        && c == Cell {
            floor: c.floor,
            painted_floor: c.painted_floor,
            surface: c.surface,
            ..Default::default()
        }
}

impl Map {
    pub(super) fn bridge_at(&self, p: Point) -> Option<&Bridge> {
        self.bridges.iter().find(|b| b.contains(p))
    }
    pub(super) fn valid_bridges(&self, valid: impl Fn(BrushId) -> bool) -> bool {
        let mut seen = BTreeSet::new();
        self.bridges.iter().all(|b| {
            if !b.valid_shape()
                || !valid(b.brush.deck)
                || !valid(b.brush.tiles.boards)
                || !valid(b.brush.tiles.posts)
            {
                return false;
            }
            let height = self.ground(0, b.start).min();
            b.bank_cuts(self, height)
                && b.cuts.iter().all(|&(p, c)| {
                    b.contains(p)
                        && !b.bank(p)
                        && !self.cells.contains_key(&p)
                        && cuttable(c)
                        && valid(c.floor)
                })
                && b.points().all(|p| {
                    if !seen.insert(p) || self.section(p).is_some() {
                        return false;
                    }
                    if b.bank(p) {
                        self.ground(0, p).0 == [height; 4]
                            && self.cells.get(&p).is_some_and(|c| {
                                c.wall.is_none()
                                    && c.surface.base(0) == 0.
                                    && c.surface.incline.is_none()
                            })
                    } else {
                        self.layer(1).get(&p).is_some_and(|c| {
                            c.wall.is_none()
                                && c.surface.incline.is_none()
                                && c.surface.base(1) == b.height(self)
                        })
                    }
                })
        })
    }

    // Keep local artwork and attached content on tiles shared by both spans.
    // Dropping a tile carrying an event or object requires clearing it first.
    fn take_bridge(
        &mut self,
        at: Point,
        next: Option<&Bridge>,
    ) -> Result<(usize, Bridge, BTreeMap<Point, Cell>), String> {
        let i = self
            .bridges
            .iter()
            .position(|b| b.contains(at))
            .ok_or("Select a bridge first")?;
        let old = self.bridges.remove(i);
        let mut kept = BTreeMap::new();
        for p in old.points().filter(|&p| !old.bank(p)) {
            let c = self.layer_mut(1).remove(&p).ok_or("Missing deck tile")?;
            if next.is_some_and(|b| b.contains(p) && !b.bank(p)) {
                kept.insert(p, c);
            } else if c
                != (Cell {
                    floor: c.floor,
                    painted_floor: c.painted_floor,
                    edges: c.edges,
                    surface: c.surface,
                    ..Default::default()
                })
            {
                return Err(format!("Clear Floor +1 at {}, {} first", p[0], p[1]));
            }
        }
        for &(p, c) in &old.cuts {
            if self.cells.insert(p, c).is_some() {
                return Err("Occupied bank cut".into());
            }
        }
        Ok((i, old, kept))
    }
    pub(super) fn delete_bridge(&mut self, at: Point) -> Result<(), String> {
        self.take_bridge(at, None)?;
        Ok(())
    }
    pub(super) fn place_bridge(
        &mut self,
        start: Point,
        end: Point,
        brush: BridgeBrush,
        replace: Option<Point>,
    ) -> Result<String, String> {
        let mut b = Bridge {
            start,
            end,
            brush,
            cuts: Vec::new(),
        };
        if !b.valid_shape() {
            return Err("Drag straight between banks, 3 to 127 tiles apart".into());
        }
        let prior = replace.map(|p| self.take_bridge(p, Some(&b))).transpose()?;
        let bank = self.ground(0, start).min();
        let h = b.height(self);
        let mut cuts = Vec::new();
        for p in b.points() {
            let err = |why: &str| format!("{why} at {}, {}", p[0], p[1]);
            if self.section(p).is_some()
                || self.bridge_at(p).is_some()
                || self.layer(1).contains_key(&p)
            {
                return Err(err("Occupied span"));
            }
            let ground = self.cells.get(&p).copied();
            if b.bank(p) {
                if self.ground(0, p).0 != [bank; 4]
                    || ground.is_none_or(|c| {
                        c.wall.is_some()
                            || c.surface.base(0) != 0.
                            || c.surface.incline.is_some()
                            || (c.occupied()
                                && !prior
                                    .as_ref()
                                    .is_some_and(|(_, old, _)| old.contains(p) && old.bank(p)))
                    })
                {
                    return Err(err("Need clear, level banks at equal height"));
                }
                continue;
            }
            if let Some(c) = ground {
                if c.wall.is_some() || c.surface.incline.is_some() {
                    return Err(err("Blocked crossing"));
                }
                if h - 0.25 - self.high(0, p, c) < HEADROOM {
                    let a = b.axis();
                    if prior.is_none() && p[a].abs_diff(start[a]) > 1 && p[a].abs_diff(end[a]) > 1 {
                        return Err(err("Too little space below deck"));
                    }
                    if !cuttable(c) {
                        return Err(err("Clear the bank cut"));
                    }
                    self.cells.remove(&p);
                    cuts.push((p, c));
                }
            }
            let mut deck = b.deck(p, bank);
            if let Some((_, old, kept)) = &prior
                && let Some(&c) = kept.get(&p)
            {
                let previous = old.deck(p, bank);
                if old.brush.deck == brush.deck {
                    deck.floor = c.floor;
                    deck.painted_floor = c.painted_floor;
                }
                for d in 0..4 {
                    if previous.edges[d] == deck.edges[d] {
                        deck.edges[d] = c.edges[d];
                    }
                }
                deck.surface.height = c.surface.height;
                deck = Cell {
                    floor: deck.floor,
                    painted_floor: deck.painted_floor,
                    edges: deck.edges,
                    surface: deck.surface,
                    ..c
                };
            }
            self.layer_mut(1).insert(p, deck);
        }
        b.cuts = cuts;
        if !b.bank_cuts(self, bank) {
            return Err("Keep the channel clear under the deck".into());
        }
        let label = format!(
            "{} × {} at {h:+.2} · {} · {} cuts",
            b.length(),
            2 * brush.half_width + 1,
            b.clearance(self),
            b.cuts.len()
        );
        self.bridges
            .insert(prior.map_or(self.bridges.len(), |v| v.0), b);
        Ok(label)
    }
}

impl Editor {
    pub(super) fn grab_bridge(&mut self, p: Point) {
        let current = self.selected.and_then(|q| self.map().bridge_at(q));
        let grab =
            current.and_then(|b| b.handle_at(self.plan, self.mouse).map(|h| (b.anchor(), h)));
        let Some((anchor, handle)) =
            grab.or_else(|| self.map().bridge_at(p).map(|b| (b.anchor(), Handle::Deck)))
        else {
            self.select(p);
            return;
        };
        self.select(anchor);
        self.drag = Some(Drag::Structure(construction::PlanDrag::Bridge(
            BridgeDrag {
                handle,
                origin: self.mouse,
                anchor,
            },
        )));
    }

    pub(super) fn edit_bridge(&mut self, edit: impl FnOnce(&mut BridgeBrush)) {
        let selected = self.selected.and_then(|p| self.map().bridge_at(p));
        let Some(b) = selected else {
            edit(&mut self.site.bridge);
            return;
        };
        let (start, end) = (b.start, b.end);
        self.site.bridge = b.brush;
        edit(&mut self.site.bridge);
        self.construct(Build::Site(construction::Kind::ResizeBridge), start, end);
        self.commit();
        // Resync the controls after a refused width or height change.
        self.site.bridge = self.map().bridge_at(start).unwrap().brush;
    }
}
