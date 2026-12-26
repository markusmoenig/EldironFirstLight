use super::*;

impl Map {
    // Explicit barriers belong to one side of the shared edge. Inspect from either side.
    pub(super) fn barrier(&self, level: Level, from: Point, to: Point) -> bool {
        let cells = self.layer(level);
        let blocked = |p: Point, d: usize| {
            let [dx, dz] = DIRECTIONS[d];
            let q = [p[0] + dx, p[1] + dz];
            let a = opening::anchor(cells, p);
            let b = opening::anchor(cells, q);
            // Block the outside jambs, never the seam between two leaves.
            let jamb = |host| {
                cells.get(&host).is_some_and(|c| {
                    c.facade.entrance.frame()
                        && opening::horizontal(cells, host, c.facade) == (dx != 0)
                })
            };
            cells.get(&p).is_some_and(|c| c.edges[d].kind().solid())
                || cells
                    .get(&q)
                    .is_some_and(|c| c.edges[(d + 2) % 4].kind().solid())
                || (a != b && (jamb(a) || jamb(b)))
        };
        if from == to {
            return false;
        }
        let dx = (to[0] - from[0]).signum();
        let dz = (to[1] - from[1]).signum();
        let x = if dx > 0 { 1 } else { 3 };
        let z = if dz > 0 { 2 } else { 0 };
        (dx != 0 && (blocked(from, x) || (dz != 0 && blocked([from[0], to[1]], x))))
            || (dz != 0 && (blocked(from, z) || (dx != 0 && blocked([to[0], from[1]], z))))
    }

    pub fn layers(&self) -> impl Iterator<Item = (Level, &Cells)> {
        std::iter::once((0, &self.cells))
            .chain(self.storeys.iter().map(|(&level, s)| (level, &s.cells)))
    }
    pub fn has_level(&self, level: Level) -> bool {
        level == 0 || self.storeys.contains_key(&level)
    }
    pub fn layer(&self, level: Level) -> &Cells {
        static EMPTY: Cells = BTreeMap::new();
        if level == 0 {
            &self.cells
        } else {
            self.storeys.get(&level).map_or(&EMPTY, |s| &s.cells)
        }
    }
    pub fn layer_mut(&mut self, level: Level) -> &mut Cells {
        if level == 0 {
            &mut self.cells
        } else {
            &mut self
                .storeys
                .entry(level)
                .or_insert_with(|| Storey {
                    cells: Cells::new(),
                })
                .cells
        }
    }

    // All heights are absolute. A slab above clips the space below, including
    // the underside of a balcony. Empty columns in a gallery stay open.
    pub fn cap(&self, level: Level, p: Point, c: Cell) -> f32 {
        let ceiling = self.ceiling_at(c);
        let top = if ceiling.finish.open {
            f32::INFINITY
        } else {
            self.low(level, p, c) + f32::from(ceiling.height) * 0.25
        };
        self.layers()
            .filter(|(l, _)| *l > level)
            .filter_map(|(l, cells)| cells.get(&p).map(|above| self.low(l, p, *above) - 0.25))
            .fold(top, f32::min)
    }
    pub fn span(&self, level: Level, p: Point, x: f32, z: f32) -> Option<Span> {
        let c = *self.layer(level).get(&p)?;
        if c.wall.is_some() {
            return None;
        }
        Some(Span {
            level,
            floor: self.floor_at(level, p, c, x - p[0] as f32, z - p[1] as f32),
            top: self.cap(level, p, c),
        })
    }
    pub fn clearance_ok(&self) -> bool {
        self.layers().all(|(level, cells)| {
            cells.iter().all(|(&p, &c)| {
                c.wall.is_some() || self.cap(level, p, c) - self.high(level, p, c) >= HEADROOM
            })
        })
    }
    pub fn elevation(&self, camera: Camera) -> f32 {
        self.span(camera.level, camera.point(), camera.x, camera.y)
            .map_or(f32::from(camera.level) * STOREY, |s| s.floor)
    }
    pub fn place_flight(
        &mut self,
        level: Level,
        p: Point,
        dir: u8,
        stairs: bool,
    ) -> Result<(), String> {
        if level >= LIMIT {
            return Err("Highest floor reached".into());
        }
        let [dx, dz] = DIRECTIONS[dir as usize];
        let at = |n: i32| [p[0] + n * dx, p[1] + n * dz];
        let landing = at(STEPS as i32);
        let clear = |c: &Cell| {
            !c.occupied() && c.wall.is_none() && c.surface.incline.is_none() && c.surface.lift == 0
        };
        let datum = if level == 0 {
            self.ground(0, p).min()
        } else if level == -1 {
            self.ground(0, landing).min()
        } else {
            f32::from(
                self.layer(level)
                    .get(&p)
                    .copied()
                    .unwrap_or_else(|| self.building_cell(level, p))
                    .surface
                    .foundation,
            ) / 16.
        };
        let foundation = (datum * 16.) as i16;
        let offset = |l| if l == 0 { 0 } else { foundation };
        for n in 0..STEPS as i32 {
            let q = at(n);
            if (level == 0 || level == -1) && self.ground(0, q).0 != [datum; 4] {
                return Err(format!("Level the flight at {}, {}", q[0], q[1]));
            }
            for l in [level, level + 1] {
                if let Some(c) = self.layer(l).get(&q)
                    && (!clear(c) || c.surface.foundation != offset(l))
                {
                    let reason = if c.tile.is_some() || c.ground.is_some() || c.binding.is_some() {
                        "Event"
                    } else {
                        "Conflict"
                    };
                    return Err(format!("{reason} on floor {l:+} at {}, {}", q[0], q[1]));
                }
            }
        }
        if self
            .layer(level + 1)
            .get(&landing)
            .is_some_and(|c| !clear(c) || c.surface.foundation != offset(level + 1))
            || (level == -1 && self.ground(0, landing).0 != [datum; 4])
        {
            return Err(format!(
                "Clear the landing at {}, {}",
                landing[0], landing[1]
            ));
        }
        for n in 0..STEPS {
            let q = at(n as i32);
            self.layer_mut(level + 1).remove(&q);
            let c = self.layer_mut(level).entry(q).or_default();
            c.edges = Default::default();
            c.surface = Surface::flight(n, dir, stairs);
            c.surface.foundation = offset(level);
            c.ceiling = None;
            if stairs {
                c.floor = art::PLANKS;
            }
        }
        self.layer_mut(level + 1)
            .entry(landing)
            .or_default()
            .surface
            .foundation = offset(level + 1);
        Ok(())
    }
}

impl Editor {
    pub(super) fn cells(&self) -> &Cells {
        self.map().layer(self.camera.level)
    }
    pub(super) fn cells_mut(&mut self) -> &mut Cells {
        let level = self.camera.level;
        self.map_mut().layer_mut(level)
    }
    pub(super) fn passable_at(&self, level: Level, p: Point) -> bool {
        let cells = self.map().layer(level);
        let host = opening::anchor(cells, p);
        if host != p && !self.passable_at(level, host) {
            return false;
        }
        cells.get(&p).is_some_and(|c| {
            c.wall.is_none()
                && c.field != Some(crate::rpg_rules::encounter::Magic::Barrier)
                && c.gate.is_none()
                && self.map().ground(level, p).walkable()
                && !self.map().too_deep(level, p)
                && self.map().cap(level, p, *c) - self.map().high(level, p, *c) >= HEADROOM
                && [c.tile, c.binding, c.ground]
                    .into_iter()
                    .flatten()
                    .find_map(|b| self.playing.as_ref()?.fixtures.blocking.get(&b.placement))
                    .map_or_else(
                        || {
                            !self.lib.tile_blocked(&self.state.project, c)
                                && c.object.is_none_or(|id| {
                                    !self.lib.is_door(id) || self.opened.contains(&(level, p))
                                })
                        },
                        |blocked| !*blocked,
                    )
        })
    }
    // Match the supporting floor at the new centre, then check the footprint
    // against that floor. This also works while straddling a landing seam.
    pub(super) fn walk_to(&mut self, x: f32, z: f32) {
        let map = self.map();
        let Some(old) = map.span(
            self.camera.level,
            self.camera.point(),
            self.camera.x,
            self.camera.y,
        ) else {
            return;
        };
        // Trigger at the leading edge of the player's footprint.
        if self.playing.is_some()
            && self.entry.is_none()
            && (x != self.camera.x || z != self.camera.y)
        {
            let dx = x - self.camera.x;
            let dz = z - self.camera.y;
            let lead = |d: f32| if d == 0. { 0. } else { 0.18 * d.signum() };
            let q = [(x + lead(dx)).round() as i32, (z + lead(dz)).round() as i32];
            if let Some(g) = self
                .cells()
                .get(&opening::anchor(self.cells(), q))
                .and_then(|c| c.gate)
                && g.walk_in
                && q != self.camera.point()
                && !map.barrier(old.level, self.camera.point(), q)
                && map
                    .span(old.level, q, x, z)
                    .is_some_and(|s| old.connects(s))
            {
                self.travel(g);
                return;
            }
        }
        let support = |from: Span, x: f32, z: f32| {
            let p = [x.round() as i32, z.round() as i32];
            map.layers()
                .filter_map(|(l, _)| map.span(l, p, x, z))
                .find(|&s| {
                    from.connects(s)
                        && self.passable_at(s.level, p)
                        && map.can_wade(s.level, p, s.floor)
                        && !map.barrier(old.level, self.camera.point(), p)
                        && (s.level == old.level || !map.barrier(s.level, self.camera.point(), p))
                })
        };
        let Some(next) = crate::architecture::walk_step(old, x, z, support) else {
            return;
        };
        if next.level != self.camera.level && self.playing.is_none() {
            if matches!(self.tool, Tool::Sculpt(_)) {
                self.tool = Tool::Select;
            }
            self.selected = None;
        }
        let stepped = self.camera.level != next.level
            || self.camera.point() != [x.round() as i32, z.round() as i32];
        if (self.camera.x != x || self.camera.y != z)
            && let Some(s) = self.playing.as_mut()
        {
            let id = self.state.project.rules.actors[&s.player.actor].icon;
            if s.adventure.motion.is_none_or(|m| !m.live()) {
                s.adventure.motion = Some(direction::Motion::new(id, direction::Act::Walk));
            }
        }
        self.camera.level = next.level;
        self.camera.x = x;
        self.camera.y = z;
        if stepped && self.playing.is_some() {
            self.world_step();
        }
    }
}

impl Map {
    pub(super) fn tavern() -> Self {
        let mut m = Self::new("Tavern");
        m.id = 5;
        m.arrival.point = [0, 4];
        m.room(-6, -6, 6, 5);
        for (&[x, z], cell) in &mut m.cells {
            cell.floor = if x.abs() <= 1 && (-4..=3).contains(&z) {
                392
            } else {
                art::PLANKS
            };
            cell.surface.height = 22;
        }
        // A low, timber-lined cask room opens onto the west side of the hall.
        for x in -12..=-7 {
            for z in 0..=4 {
                if x != -7 || z == 4 {
                    m.cells.insert(
                        [x, z],
                        Cell {
                            floor: art::PLANKS,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        for x in -6..=6 {
            for z in -6..=5 {
                if z <= -4 || x >= 4 {
                    m.layer_mut(1).insert(
                        [x, z],
                        Cell {
                            floor: art::PLANKS,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        for x in [-4, -3] {
            m.place_flight(0, [x, 0], 0, true).unwrap();
        }
        for x in 2..=6 {
            for z in 1..=7 {
                m.layer_mut(-1).insert([x, z], Cell::default());
            }
        }
        m.place_flight(-1, [5, 4], 0, false).unwrap();

        for (level, x, z, id) in [
            (0, -12, 0, 708),
            (0, -11, 0, 469),
            (0, -10, 0, TORCH),
            (0, -9, 0, 708),
            (0, -8, 0, 469),
            (0, -12, 2, 469),
            (0, -12, 3, 708),
            (0, -8, 2, TORCH),
            (0, 0, -5, FIREPLACE),
            (0, -1, -6, 469),
            (0, 1, -6, 469),
            (0, -5, -4, TORCH),
            (0, 4, -3, TORCH),
            (0, -6, 2, TORCH),
            (0, 6, -1, TORCH),
            (0, 2, 0, 475),
            (0, -2, -1, TORCH),
            (0, -5, -1, TORCH),
            (0, 3, 1, 363),
            (0, -2, 2, 438),
            (0, -5, 3, 708),
            (0, 3, -5, 551),
            (0, 4, -5, 551),
            (0, 4, -4, 469),
            (1, -2, -6, TORCH),
            (1, 2, -6, TORCH),
            (1, 6, 2, TORCH),
            (1, 5, -5, 712),
            (1, 5, 3, 475),
            (1, 5, 4, 553),
            (1, 0, -6, 551),
            (1, 1, -6, 551),
            (-1, 3, 6, TORCH),
            (-1, 6, 2, TORCH),
            (-1, 2, 3, 712),
            (-1, 2, 4, 469),
            (-1, 2, 5, 469),
        ] {
            let c = m.layer_mut(level).get_mut(&[x, z]).unwrap();
            c.object = Some(id);
            if id == 553 {
                c.heading = 0;
            } // Face the gallery table.
            if matches!(id, TORCH | FIREPLACE) {
                c.light = Some(Light {
                    radius: 6.,
                    intensity: if id == FIREPLACE { 1.7 } else { 1. },
                    ..Light::default()
                });
            }
        }
        m
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Build {
    Site(construction::Kind),
    Ceiling,
    InheritCeiling,
    Wall,
    Paving,
    Edge(Boundary),
    Raise,
    Lower,
    CeilingUp,
    CeilingDown,
    Hall,
    Reset,
    Stairs,
    Ramp,
    Deck,
    Opening,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum FloorAction {
    Site(construction::Edit),
    Ceiling(ceiling::Edit),
    Page(FloorPage),
    Appearance(Detail, i32),
    Frame(Entrance),
    Width(i32),
    Material(materials::Slot),
    ResetTiles,
    PaneLight,
    SampleEdge,
    Toggle,
    Switch(Level),
    Add(Level),
    Direction(u8),
    Paint(Build),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FloorPage {
    Tools,
    Houses,
    Bridges,
    Stairs,
    Ceilings,
    Floors,
    Edges,
    Building,
    Materials,
}
impl FloorPage {
    pub fn outdoor_only(self) -> bool {
        matches!(self, Self::Houses | Self::Bridges)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Detail {
    Entrance,
    Facing,
    Roof,
    Height,
    Windows,
    Sign,
}

impl Build {
    pub fn name(self) -> &'static str {
        match self {
            Self::Site(kind) => kind.name(),
            Self::Wall => "Wall",
            Self::Paving => "Floor",
            Self::Edge(b) => match b {
                Boundary::Auto => "Auto",
                Boundary::Open => "Open",
                Boundary::Rail => "Railing",
                Boundary::Fence => "Fence",
                Boundary::LowWall => "Low wall",
            },
            Self::Raise => "Raise",
            Self::Lower => "Lower",
            Self::Ceiling => "Paint",
            Self::InheritCeiling => "Inherit",
            Self::CeilingUp => "Higher",
            Self::CeilingDown => "Lower",
            Self::Hall => "Double height",
            Self::Reset => "Reset height",
            Self::Stairs => "Stairs",
            Self::Ramp => "Ramp",
            Self::Deck => "Deck",
            Self::Opening => "Opening",
        }
    }
    pub fn flight(self) -> bool {
        matches!(self, Self::Ramp | Self::Stairs)
    }
}
impl Editor {
    pub(super) fn close_floors(&mut self) {
        self.floor_panel = false;
        self.materials.clear_focus();
        self.floor_page = FloorPage::Tools;
        if matches!(self.tool, Tool::Build(_) | Tool::Sculpt(_)) {
            self.tool = Tool::Select;
        }
    }
    pub(super) fn floor_action(&mut self, action: FloorAction) {
        use FloorAction::*;
        self.clear_entry();
        if matches!(action, Page(_) | Paint(_) | Switch(_) | Add(_) | Toggle) {
            self.materials.clear_focus();
        }
        match action {
            Site(edit) => self.site_action(edit),
            Ceiling(edit) => self.ceiling_action(edit),
            Material(slot) => {
                self.materials.sampling = false;
                self.materials.slot = (self.materials.slot != Some(slot)).then_some(slot);
            }
            SampleEdge => {
                self.materials.slot = None;
                self.materials.sampling = !self.materials.sampling;
                self.selected = None;
                self.tool = Tool::Select;
                if self.mode == Mode::Three {
                    self.mode = Mode::Mixed;
                }
            }
            ResetTiles => self.use_material(None),
            PaneLight => self.pane_light(),
            Page(page) => {
                self.floor_page = page;
                self.tool = Tool::Select;
                if page == FloorPage::Bridges {
                    if self.map().bridges.is_empty() {
                        self.site_action(construction::Edit::Start(construction::Kind::Bridge));
                    } else {
                        self.site_action(construction::Edit::Pick);
                    }
                } else if page == FloorPage::Ceilings {
                    self.ceiling_brush = ceiling::Brush::new(self.map());
                    self.tool = Tool::Build(Build::Ceiling);
                    if self.mode == Mode::Three {
                        self.mode = Mode::Mixed;
                    }
                }
                if self.mode == Mode::Three
                    && matches!(
                        page,
                        FloorPage::Edges
                            | FloorPage::Building
                            | FloorPage::Houses
                            | FloorPage::Bridges
                            | FloorPage::Stairs
                    )
                {
                    self.mode = Mode::Mixed;
                }
            }
            Frame(shape) => self.set_frame(shape),
            Width(delta) => self.change_width(delta),
            Appearance(k, d) => {
                let Some(p) = self.selected else { return };
                let Some(c) = self.cells().get(&p) else {
                    return;
                };
                if !c.object.is_some_and(|id| self.lib.is_door(id)) && !c.facade.entrance.frame() {
                    return;
                }
                if matches!(k, Detail::Facing | Detail::Entrance)
                    && opening::width(self.cells(), p) > 1
                {
                    self.message("Narrow the opening to one tile first");
                    return;
                }
                self.begin();
                let f = &mut self.cells_mut().get_mut(&p).unwrap().facade;
                use library::next;
                let features = [Feature::Auto, Feature::On, Feature::Off];
                match k {
                    Detail::Entrance => {
                        f.entrance = next(
                            &[
                                Entrance::Auto,
                                Entrance::Plain,
                                Entrance::Stone,
                                Entrance::Arch,
                                Entrance::Lintel,
                                Entrance::Timber,
                            ],
                            f.entrance,
                            d,
                        )
                    }
                    Detail::Facing => {
                        f.facing = next(&[None, Some(0), Some(1), Some(2), Some(3)], f.facing, d)
                    }
                    Detail::Roof => {
                        f.roof = next(&[Roof::Gable, Roof::Flat, Roof::None], f.roof, d)
                    }
                    Detail::Height => f.rise = (f.rise + d as i8).clamp(-2, 8),
                    Detail::Windows => f.windows = next(&features, f.windows, d),
                    Detail::Sign => f.sign = next(&features, f.sign, d),
                }
                self.commit();
            }
            Toggle => {
                if self.floor_panel {
                    self.close_floors();
                } else {
                    self.map_panel = false;
                    self.floor_panel = true;
                    self.floor_page = FloorPage::Tools;
                    self.tool = Tool::Select;
                }
            }
            Direction(dir) => self.direction = dir,
            Paint(tool) => {
                self.ceiling_brush.sampling = false;
                if matches!(tool, Build::Wall | Build::Paving)
                    && self.lib.brush(self.brush).group != "Surfaces"
                {
                    self.choose(if tool == Build::Wall { WALL } else { FLOOR });
                }
                if self.mode == Mode::Three {
                    self.mode = Mode::Mixed;
                }
                self.tool = Tool::Build(tool);
                self.selected = None;
            }
            Switch(level) | Add(level) => {
                if level.unsigned_abs() > LIMIT as u16 {
                    return;
                }
                let new = !self.map().has_level(level);
                if new {
                    if matches!(action, Switch(_)) {
                        return;
                    }
                    self.begin();
                    self.map_mut().layer_mut(level);
                    self.mode = Mode::Plan;
                    self.tool = Tool::Room;
                }
                if self.floor_panel {
                    match self.floor_page {
                        page if page.outdoor_only() && level != 0 => {
                            self.floor_action(Page(FloorPage::Tools))
                        }
                        FloorPage::Materials => self.floor_action(Page(FloorPage::Building)),
                        FloorPage::Stairs if matches!(self.tool, Tool::Build(Build::Site(_))) => {
                            self.tool = Tool::Select
                        }
                        _ => (),
                    }
                }
                self.camera.level = level;
                self.selected = None;
                self.relocate();
                if new {
                    self.commit();
                }
            }
        }
    }
    pub(super) fn build_region(&mut self, tool: Build, p: Point, end: Point) {
        let level = self.camera.level;
        if matches!(tool, Build::Site(_)) || tool.flight() {
            self.construct(tool, p, end);
            return;
        }
        self.begin();
        let outdoors = self.map().visual.outdoors && level == 0;
        let default_height = self.map().ceiling.height;
        let [x, y] = p;
        let [u, v] = end;
        if (x - u).unsigned_abs() >= 128 || (y - v).unsigned_abs() >= 128 {
            self.message("Draw up to 128 × 128 cells at once");
            return;
        }
        for i in x.min(u)..=x.max(u) {
            for j in y.min(v)..=y.max(v) {
                let q = [i, j];
                if self
                    .cells()
                    .get(&q)
                    .is_some_and(|c| c.wing.is_some() || c.facade.entrance.frame())
                    && !matches!(
                        tool,
                        Build::Paving
                            | Build::Ceiling
                            | Build::InheritCeiling
                            | Build::CeilingDown
                            | Build::CeilingUp
                            | Build::Hall
                    )
                {
                    continue;
                }
                if matches!(
                    tool,
                    Build::Ceiling
                        | Build::InheritCeiling
                        | Build::CeilingDown
                        | Build::CeilingUp
                        | Build::Hall
                ) {
                    self.paint_ceiling(q, tool);
                    continue;
                }
                if let Build::Edge(edge) = tool {
                    let dir = self.direction as usize;
                    // A rectangle draws one continuous run on the chosen perimeter only.
                    if [j != y.min(v), i != x.max(u), j != y.max(v), i != x.min(u)][dir] {
                        continue;
                    }
                    let [dx, dz] = DIRECTIONS[dir];
                    let tiles = self.materials.tiles(edge);
                    let Some(c) = self.cells_mut().get_mut(&q) else {
                        continue;
                    };
                    if c.wall.is_some() || c.surface.incline.is_some() {
                        continue;
                    }
                    c.edges[dir] = CellEdge::new(edge, tiles);
                    if let Some(other) = self.cells_mut().get_mut(&[i + dx, j + dz]) {
                        other.edges[(dir + 2) % 4] = CellEdge::default();
                    }
                    continue;
                }
                if matches!(tool, Build::Wall | Build::Paving) {
                    let id = self.brush;
                    if self.lib.brush(id).group != "Surfaces" {
                        continue;
                    }
                    let default = self.map().building_cell(level, q);
                    let c = self.cells_mut().entry(q).or_insert(default);
                    if c.surface.incline.is_some() {
                        continue;
                    }
                    if tool == Build::Wall {
                        if c.occupied() {
                            continue;
                        }
                        c.edges = Default::default();
                        c.wall = Some(id);
                    } else {
                        c.wall = None;
                        if c.floor != id {
                            c.ground = None;
                        }
                        c.floor = id;
                        c.painted_floor = outdoors;
                    }
                    continue;
                }
                if tool == Build::Opening {
                    if !(level == 0 && self.map().section(q).is_some())
                        && self.cells().get(&q).is_some_and(|c| {
                            !c.occupied() && c.wall.is_none() && c.surface.incline.is_none()
                        })
                    {
                        self.cells_mut().remove(&q);
                    }
                    continue;
                }
                if tool == Build::Deck {
                    let default = self.map().building_cell(level, q);
                    let c = self.cells_mut().entry(q).or_insert(default);
                    if !c.occupied() && c.wall.is_none() && c.surface.incline.is_none() {
                        c.floor = art::PLANKS;
                    }
                    continue;
                }
                let Some(c) = self.cells_mut().get_mut(&q) else {
                    continue;
                };
                let s = &mut c.surface;
                if s.incline.is_some() {
                    continue;
                }
                match tool {
                    Build::Raise => s.lift = (s.lift + 1).min(9),
                    Build::Lower => s.lift = (s.lift - 1).max(-4),
                    Build::Reset => {
                        *s = Surface {
                            foundation: s.foundation,
                            ..Surface::default()
                        };
                        if c.ceiling.is_some() {
                            s.height = default_height;
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
