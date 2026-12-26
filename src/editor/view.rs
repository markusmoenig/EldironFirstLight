use super::*;
mod masonry;
mod projection;
pub(super) mod props;
mod structure;
mod terrain;
mod timber;

impl Editor {
    pub(super) fn passable(&self, p: Point) -> bool {
        self.passable_at(self.camera.level, p)
    }
    pub(super) fn interact(&mut self) {
        if let Some(p) = self.interaction_ahead() {
            let cell = self.cells()[&p];
            if let Some(loose) = cell.loose
                && self.playing.is_some()
            {
                self.pickup(p, loose);
                return;
            }
            if cell.fixture.sealed {
                self.message("Sealed");
                return;
            }
            if self.fixture_action(p, false, false) {
                return;
            }
            if let Some(g) = cell.gate {
                self.travel(g);
            } else if let Some(b) = cell.binding
                && self.playing.is_some()
            {
                self.run_behavior(p, b);
            } else {
                self.toggle_door(p);
            }
        }
    }
    pub(super) fn toggle_door(&mut self, p: Point) {
        if p != opening::anchor(self.cells(), self.camera.point())
            && !self.opened.insert((self.camera.level, p))
        {
            self.opened.remove(&(self.camera.level, p));
        }
    }
    pub(super) fn interaction_ahead(&self) -> Option<Point> {
        self.ray_target(2)
    }
    pub(super) fn ray_target(&self, range: u32) -> Option<Point> {
        let [dx, dy] = self.camera.forward();
        let mut prev = self.camera.point();
        for i in 1..=range.clamp(1, 32) * 4 {
            let r = i as f32 / 4.;
            let p = [
                (self.camera.x + r * dx).round() as i32,
                (self.camera.y + r * dy).round() as i32,
            ];
            if self.map().barrier(self.camera.level, prev, p)
                || !self.cells().contains_key(&p)
                || (self
                    .map()
                    .floor_at(self.camera.level, p, self.cells()[&p], 0., 0.)
                    - self.map().elevation(self.camera))
                .abs()
                    > 0.8
            {
                break;
            }
            prev = p;
            let host = opening::anchor(self.cells(), p);
            if host != p
                && self.cells()[&host]
                    .object
                    .is_some_and(|id| self.lib.is_door(id))
            {
                return Some(host);
            }
            let cell = self.cells()[&p];
            if self.playing.is_some()
                && p != self.camera.point()
                && (cell.fixture.kind != setup::Type::None || cell.loose.is_some())
            {
                return Some(p);
            }
            if cell.wall.is_some() {
                break;
            }
            if (cell.binding.is_some() && self.playing.is_some() && p != self.camera.point())
                || cell.object.is_some_and(|id| self.lib.is_door(id))
            {
                return Some(p);
            }
            if !self.passable(p) {
                break;
            }
        }
        None
    }
    pub(super) fn advance(&mut self, [f, s, t]: [f32; 3]) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.06);
        self.last = now;
        if self.searching() || self.playing.as_ref().is_some_and(Session::modal) {
            return;
        }
        if let Some(session) = self.playing.as_ref() {
            let minute = session.clock.minute_at(self.now_ms()) as u16;
            if session.adventure.minute != Some(minute) {
                let elapsed = self
                    .now_ms()
                    .saturating_sub(session.clock.start_ms)
                    .checked_div(session.clock.ms_per_minute as u64)
                    .unwrap_or(0) as u32;
                let a = &mut self.playing.as_mut().unwrap().adventure;
                a.elapsed_minutes = a
                    .elapsed_minutes
                    .saturating_add(elapsed.saturating_sub(a.clock_elapsed));
                a.clock_elapsed = elapsed;
                self.refresh_crops();
                self.playing.as_mut().unwrap().adventure.minute = Some(minute);
                self.process_events();
                if self.playing.as_ref().is_some_and(Session::modal) {
                    return;
                }
            }
        }
        if !self.walking() {
            self.center[0] += s * dt * 10.;
            self.center[1] -= f * dt * 10.;
            return;
        }
        self.camera.yaw += t * dt * 2.;
        let [dx, dy] = self.camera.forward();
        let d = dt * 3. * self.wade_speed() / f.hypot(s).max(1.);
        let x = self.camera.x + (dx * f - dy * s) * d;
        let y = self.camera.y + (dy * f + dx * s) * d;
        let map = self.state.map;
        self.walk_to(x, self.camera.y);
        if map == self.state.map && !self.playing.as_ref().is_some_and(Session::modal) {
            self.walk_to(self.camera.x, y);
        }
    }
}

pub(super) fn plan_for(extent: [i32; 4], area: Rect, center: [f32; 2], zoom: f32) -> Plan {
    let [l, t, r, b] = extent;
    let tile = (area.w / (r - l + 6) as f32)
        .min(area.h / (b - t + 6) as f32)
        .clamp(5., 54.)
        * zoom;
    Plan { area, center, tile }
}
pub(super) fn thumbnail(c: &mut Canvas, m: &Map, r: Rect, lib: &Library) {
    let [l, t, right, b] = m.bounds();
    let k = (r.w / (right - l + 3) as f32).min(r.h / (b - t + 3) as f32);
    let grid = Plan {
        area: r,
        center: [(l + right) as f32 / 2., (t + b) as f32 / 2.],
        tile: k,
    };
    let tile = |x, y| {
        let [u, v] = grid.xy(x as f32, y as f32);
        rect(u - k / 2., v - k / 2., k, k)
    };
    let mut walls = BTreeSet::new();
    for (&[x, y], cell) in &m.cells {
        let a = tile(x, y);
        let id = cell.wall.unwrap_or(cell.floor);
        c.world_sprite(
            a,
            lib.uv(id, 0),
            if cell.wall.is_some() {
                WHITE
            } else {
                floor_tint(id)
            },
        );
        if let Some(id) = cell.object {
            c.world_sprite(a, lib.uv(id, 0), WHITE);
        }
        if let Some(light) = cell.light {
            let [r, g, b] = TINTS[light.tint];
            c.fill(rect(a.cx() - 1., a.cy() - 1., 2., 2.), [r, g, b, 1.]);
        }
        for i in -1..=1 {
            for j in -1..=1 {
                if !m.visual.outdoors && !m.cells.contains_key(&[x + i, y + j]) {
                    walls.insert([x + i, y + j]);
                }
            }
        }
    }
    for [x, y] in walls {
        c.world_sprite(tile(x, y), lib.uv(WALL, 0), [1.28, 1.22, 1.18, 1.]);
    }
}

fn floor_tint(id: BrushId) -> Color {
    let [r, g, b] = match id {
        FLOOR | 178 | 182 | 183 | 184 => [0.43, 0.42, 0.43],
        70 | 246 | 392 => [0.61, 0.6, 0.58],
        _ => [0.83, 0.82, 0.79],
    };
    [r, g, b, 1.]
}

pub(super) struct View<'a> {
    pub angle: Perspective,
    pub zoom: f32,
    pub lib: &'a Library,
    pub map: &'a Map,
    pub rules: &'a crate::rpg_rules::encounter::Rules,
    pub camera: Camera,
    pub time: f32,
    pub opened: &'a Doors,
    pub preview: Option<(Point, BrushId, usize)>,
}
impl View<'_> {
    fn tile_uv(&self, point: Point, id: BrushId) -> Rect {
        if let Some((p, brush, frame)) = self.preview
            && p == point
            && brush == id
        {
            return self.lib.uv(id, frame);
        }
        if let Some(c) = self.map.layer(self.camera.level).get(&point)
            && c.object == Some(id)
        {
            let item = c.loose.map(|l| l.item).or_else(|| {
                match self.rules.behaviors.get(&c.binding?.behavior)?.owner {
                    Some(crate::rpg_rules::encounter::Owner::Item(i)) => Some(i),
                    _ => None,
                }
            });
            if let Some(i) = item.and_then(|i| self.rules.items.get(&i))
                && !i.goods.animated
            {
                return self.lib.uv(id, 0);
            }
        }
        self.lib.animated(id, self.time)
    }
    pub fn plan(&self, c: &mut Canvas, g: Plan, selected: Option<Point>, mouse: Option<[f32; 2]>) {
        let r = g.area;
        let k = g.tile;
        c.clip = r;
        c.slate(r, 0.44, 0.30);
        let [l, t] = g.at([r.x, r.y]);
        let [right, b] = g.at([r.right(), r.bottom()]);
        let [ox, oy] = g.xy(l as f32 - 0.5, t as f32 - 0.5);
        let line = if k < 14. {
            rgb(0x151e25)
        } else {
            rgb(0x1c262e)
        };
        for x in 0..=right - l + 1 {
            c.fill(rect(ox + x as f32 * k, r.y, 1., r.h), line);
        }
        for y in 0..=b - t + 1 {
            c.fill(rect(r.x, oy + y as f32 * k, r.w, 1.), line);
        }
        let tile = |[x, y]: Point| {
            let [u, v] = g.xy(x as f32, y as f32);
            rect(u - k / 2., v - k / 2., k, k)
        };
        let map = self.map;
        let level = self.camera.level;
        let cells = map.layer(level);
        let ghost = map.layer(if level > 0 { level - 1 } else { level + 1 });
        for (&p, cell) in ghost {
            if !cells.contains_key(&p) {
                c.world_sprite(tile(p), self.lib.uv(cell.floor, 0), [0.44, 0.55, 0.65, 0.5]);
                c.edge(tile(p), 0.6, EDGE);
            }
        }
        let mut walls = BTreeSet::new();
        for (&p @ [x, y], cell) in cells {
            let a = tile(p);
            if a.right() < r.x - k
                || a.x > r.right() + k
                || a.bottom() < r.y - k
                || a.y > r.bottom() + k
            {
                continue;
            }
            for i in -1..=1 {
                for j in -1..=1 {
                    let q = [x + i, y + j];
                    if !map.visual.outdoors && !cells.contains_key(&q) && !ghost.contains_key(&q) {
                        walls.insert(q);
                    }
                }
            }
            if cell.wall.is_some() {
                walls.insert(p);
            }
            let floor = map.floor_art(level, p, *cell);
            c.world_sprite(a, self.lib.animated(floor, self.time), floor_tint(floor));
            if let Some(b) = map.water_at(level, p) {
                let depths = b.depths(p, map.ground(0, p).0, cell.surface.base(0));
                c.quad(a, rect(0., 0., 1., 1.), depths, depths, 21);
            }
            if let Some(incline) = cell.surface.incline {
                let [dx, dz] = DIRECTIONS[incline.direction as usize].map(|n| n as f32);
                let at = |u: f32, v: f32| {
                    [
                        a.cx() + k * (dx * v - dz * u),
                        a.cy() + k * (dz * v + dx * u),
                    ]
                };
                c.fill(a, [0.05, 0.04, 0.02, 0.52]);
                if incline.stairs {
                    for i in 0..4 {
                        let [x, y] = at(0., i as f32 / 4. - 0.375);
                        c.fill(
                            rect(
                                x - dz.abs() * k * 0.43,
                                y - dx.abs() * k * 0.43,
                                1. + dz.abs() * k * 0.86,
                                1. + dx.abs() * k * 0.86,
                            ),
                            MUTED,
                        );
                    }
                }
                if r.inset(k).has([a.cx(), a.cy()]) {
                    c.tri([at(-0.2, -0.2), at(0.2, -0.2), at(0., 0.27)], GOLD);
                }
            } else if cell.surface.lift != 0 {
                c.edge(
                    a.inset(1.),
                    1.4,
                    if cell.surface.lift > 0 { GOLD } else { MUTED },
                );
            }
            c.edge(a, 0.52, [0., 0., 0., 0.28]);
            for (dir, edge) in cell.edges.iter().enumerate() {
                let color = match edge.kind() {
                    Boundary::Auto if *edge != CellEdge::default() => GOLD,
                    Boundary::Auto => continue,
                    Boundary::Open => rgb(0x76d7c8),
                    Boundary::Rail => GOLD,
                    Boundary::Fence => rgb(0xd98d54),
                    Boundary::LowWall => rgb(0xd0d7db),
                };
                let t = (k * 0.12).clamp(1., 4.);
                c.fill(
                    [
                        rect(a.x, a.y, k, t),
                        rect(a.right() - t, a.y, t, k),
                        rect(a.x, a.bottom() - t, k, t),
                        rect(a.x, a.y, t, k),
                    ][dir],
                    color,
                );
            }
        }
        for &p in &walls {
            let a = tile(p);
            let id = cells.get(&p).and_then(|s| s.wall).unwrap_or(WALL);
            c.world_sprite(a, self.lib.animated(id, self.time), WHITE);
            c.edge(a, 0.7, INK);
        }
        if level == 0 && map.visual.outdoors {
            for (&p, deck) in map.layer(1) {
                if deck.wall.is_none() && deck.floor == art::PLANKS {
                    let a = tile(p);
                    c.world_sprite(a, self.lib.uv(deck.floor, 0), [1.3, 1.15, 1., 0.77]);
                    c.edge(a, 0.7, GOLD);
                }
            }
        }
        let [u, v] = g.xy(self.camera.x, self.camera.y);
        let yaw = self.camera.yaw;
        let at = |dx: f32, d: f32| {
            [
                u + k * (yaw.cos() * dx + yaw.sin() * d),
                v + k * (yaw.sin() * dx - yaw.cos() * d),
            ]
        };
        let cone = [[u, v], at(-1.4, 2.8), at(1.4, 2.8)];
        if cells.contains_key(&self.camera.point()) && cone.iter().all(|&p| r.has(p)) {
            c.tri(cone, [0.61, 0.86, 0.72, 0.12]);
        }
        for (&p, cell) in cells {
            if cell.facade.entrance.frame() {
                let across = opening::horizontal(cells, p, cell.facade);
                let span = opening::width(cells, p);
                let mut a = tile(p);
                if across {
                    if span == 3 {
                        a.x -= k;
                    }
                    a.w = k * span as f32;
                } else {
                    if span == 3 {
                        a.y -= k;
                    }
                    a.h = k * span as f32;
                }
                let t = (k * 0.14).max(1.);
                for far in [false, true] {
                    let block = if across {
                        rect(if far { a.right() - t } else { a.x }, a.y, t, k)
                    } else {
                        rect(a.x, if far { a.bottom() - t } else { a.y }, k, t)
                    };
                    c.fill(block, GOLD);
                }
                if cell.object.is_some_and(|id| self.lib.is_door(id))
                    && !self.opened.contains(&(level, p))
                {
                    c.fill(
                        if across {
                            rect(a.x, a.cy() - t * 0.5, a.w, t)
                        } else {
                            rect(a.cx() - t * 0.5, a.y, t, a.h)
                        },
                        GOLD,
                    );
                }
            }
            let Some(id) = cell.object else { continue };
            let a = tile(p);
            let uv = self.tile_uv(p, id);
            if self.lib.is_door(id) {
                let a = if self.opened.contains(&(self.camera.level, p)) {
                    rect(a.x, a.y, a.w * 0.23, a.h)
                } else {
                    a
                };
                c.world_sprite(a, uv, WHITE);
                c.edge(a, 1.8, INK);
            } else {
                // One centered symbol per cell. Keep the plan independent
                // of the height, lighting and billboard size of the 3D art.
                let uv = self.lib.symbol(id, uv);
                let bounds = a.fit(uv.w, uv.h);
                c.world_sprite(bounds, uv, WHITE);
                if self.lib.views(id) > 1 && selected != Some(p) && k >= 28. {
                    let (sx, sz) = (cell.heading as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    let tip = |forward: f32, side: f32| {
                        [
                            a.cx() + (sx * forward + sz * side) * k,
                            a.cy() + (-sz * forward + sx * side) * k,
                        ]
                    };
                    c.tri([tip(0.5, 0.), tip(0.29, -0.13), tip(0.29, 0.13)], GOLD);
                }
            }
        }
        if cells.contains_key(&self.camera.point()) && r.inset(k).has([u, v]) {
            c.tri([at(-0.52, -0.47), at(0.52, -0.47), at(0., 0.66)], INK);
            c.tri(
                [at(-0.4, -0.35), at(0., -0.17), at(0., 0.49)],
                rgb(0xb9ebce),
            );
            c.tri([at(0., -0.17), at(0.4, -0.35), at(0., 0.49)], rgb(0x5bb899));
        }
        if let Some(p) = selected {
            let a = tile(p);
            for x in [a.x, a.right() - k * 0.55] {
                for y in [a.y, a.bottom() - 3.] {
                    for line in [
                        rect(x, y, k * 0.55, 3.),
                        rect(
                            if x == a.x { x } else { a.right() - 3. },
                            if y == a.y { y } else { a.bottom() - k * 0.55 },
                            3.,
                            k * 0.55,
                        ),
                    ] {
                        c.edge(line.inset(-1.), 1., INK);
                        c.fill(line, GOLD);
                    }
                }
            }
            // Put the selected object's facing outside its gold border.
            if let Some(cell) = cells.get(&p)
                && cell
                    .object
                    .is_some_and(|id| self.lib.rotatable_prop(id) || self.lib.views(id) > 1)
            {
                let (sx, sz) = (cell.heading as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let tip = |forward: f32, side: f32| {
                    let d = k * 0.5 / sx.abs().max(sz.abs()) + forward;
                    [a.cx() + sx * d + sz * side, a.cy() - sz * d + sx * side]
                };
                let size = (k * 0.29).clamp(5., 15.);
                c.tri([tip(size + 3., 0.), tip(-1., -size), tip(-1., size)], INK);
                c.tri(
                    [
                        tip(size + 1., 0.),
                        tip(0., -size * 0.72),
                        tip(0., size * 0.72),
                    ],
                    GOLD,
                );
            }
        }
        if let Some(p) = mouse.filter(|&p| r.has(p)) {
            let a = tile(g.at(p));
            c.edge(a, 1.8, GOLD);
            c.fill(a, [1., 0.7, 0., 0.14]);
        }
        c.clip = c.screen;
    }
}

// Scene modes share the vertex layout with the UI. The color slot holds
// world position and surface brightness. Keep the values in sync with ui.wgsl.
#[derive(Clone, Copy)]
enum Material {
    Floor,
    Terrain([u8; 4]),
    Water([f32; 4]),
    Solid,
    Lid([f32; 2], [f32; 2]),
    Ceiling,
    WallX,
    WallZ,
    Door,
    Actor,
    Prop,
    Emitter,
    Flame,
    Outline,
}

impl Material {
    fn mode(self) -> u32 {
        match self {
            Self::Floor | Self::Terrain(_) => 3,
            Self::Ceiling => 4,
            Self::WallX => 5,
            Self::WallZ => 6,
            Self::Door => 7,
            Self::Actor => 8,
            Self::Prop => 9,
            Self::Emitter | Self::Flame => 10,
            Self::Outline => 11,
            Self::Water(..) => 12,
            Self::Solid | Self::Lid(..) => 13,
        }
    }
}

const CEILING: f32 = 1.5;
const ACTOR_HEIGHT: f32 = 1.85;
type Quad = [[f32; 3]; 4];

type DrawFace<'a> = dyn FnMut(Quad, BrushId, Material, f32) -> [[f32; 4]; 2] + 'a;

// Build the cemetery entrance in local coordinates. Six courses flank
// the recessed door. Each stone has a return so it also reads in profile.
fn portal(
    x: f32,
    z: f32,
    horizontal: bool,
    compact: bool,
    draw: &mut dyn FnMut(Quad, Material, f32),
) {
    let at = |u: f32, y: f32, d: f32| {
        let (u, y, d) = if compact {
            (u * 0.83, (y + 1.) * 0.9 - 1., d * 0.42)
        } else {
            (u, y, d)
        };
        if horizontal {
            [x + u, y, z + d]
        } else {
            [x + d, y, z + u]
        }
    };
    let (front, side) = if horizontal {
        (Material::WallZ, Material::WallX)
    } else {
        (Material::WallX, Material::WallZ)
    };
    let mut stone = |center: f32, y: f32, width: f32, depth: f32| {
        let l = center - width / 2.;
        let r = center + width / 2.;
        let h = y + 1. / 3.;
        for d in [-depth, depth] {
            draw(
                [at(l, h, d), at(r, h, d), at(l, y, d), at(r, y, d)],
                front,
                1.05,
            );
            for u in [l, r] {
                draw(
                    [at(u, h, d), at(u, h, 0.), at(u, y, d), at(u, y, 0.)],
                    side,
                    0.76,
                );
            }
        }
        draw(
            [
                at(l, y, -depth),
                at(r, y, -depth),
                at(l, y, depth),
                at(r, y, depth),
            ],
            Material::Ceiling,
            0.6,
        );
        draw(
            [
                at(l, h, -depth),
                at(r, h, -depth),
                at(l, h, depth),
                at(r, h, depth),
            ],
            Material::Floor,
            0.98,
        );
    };
    for row in 0..6 {
        for sign in [-1., 1.] {
            stone(
                sign * 0.725,
                -1. + row as f32 / 3.,
                0.5,
                if row == 0 || row == 5 { 0.71 } else { 0.61 },
            );
        }
    }
    for (row, count) in [5, 4, 3, 2].into_iter().enumerate() {
        // A single lintel course keeps the passage visible from above.
        if compact && row > 0 {
            break;
        }
        for i in 0..count {
            stone(
                (i as f32 - (count - 1) as f32 / 2.) * 0.5,
                1. + row as f32 / 3.,
                0.5,
                0.74 - 0.08 * row as f32,
            );
        }
    }
}

// Project world vertices in homogeneous coordinates. The GPU clips the near
// plane and interpolates UVs and world coordinates in perspective.
impl View<'_> {
    pub fn scene(&self, c: &mut Canvas, r: Rect, selected: Option<Point>, asset: &styles::Asset) {
        self.scene_with_inset(c, r, selected, asset, None);
    }
    pub(super) fn scene_with_inset(
        &self,
        c: &mut Canvas,
        r: Rect,
        selected: Option<Point>,
        asset: &styles::Asset,
        inset: Option<Rect>,
    ) {
        let style = asset.technique;
        let camera = self.camera;
        let mut lens = self.projection(r);
        if let Some(plan) = inset
            && lens.ortho
        {
            lens.avoid(plan, r);
        }
        let ortho = lens.ortho;
        let top_down = self.angle == Perspective::TopDown;
        let [dx, dz] = if top_down { [0., -1.] } else { lens.axis };
        let sprite_scale = if top_down {
            projection::SPRITE_SCALE
        } else if ortho {
            lens.cos
        } else {
            1.
        };
        let focus = lens.focus;
        c.lighting = Some(lighting::Lighting::new(
            self,
            style,
            asset.settings(),
            r.w * c.scale,
            &mut c.spaces,
        ));
        let outdoors = self.map.visual.outdoors;
        // A negative sky flag draws the sky through a shaft without
        // applying outdoor ambient light to the surrounding interior.
        let sky = outdoors
            || self.map.ceiling.finish.open
            || self
                .map
                .layers()
                .any(|(_, cells)| cells.values().any(|c| c.ceiling.is_some_and(|f| f.open)));
        if sky {
            let sun = crate::rpg_visual::daylight(c.minute);
            c.lighting.as_mut().unwrap().sky = [
                if outdoors { 1. } else { -1. },
                sun,
                c.minute * std::f32::consts::TAU / 1440.,
                camera.yaw,
            ];
        }
        let corner = |[x, world_y, z]: [f32; 3],
                      uv: [f32; 2],
                      material: Material,
                      brightness: f32,
                      base: f32| {
            let sprite = matches!(
                material,
                Material::Actor | Material::Prop | Material::Emitter
            );
            let pos = lens.clip([x, world_y, z], c.screen, sprite.then_some(base - 1.));
            Vertex {
                pos,
                uv,
                color: [x, world_y, z, brightness],
                base,
                mode: material.mode(),
                terrain: match material {
                    Material::Terrain(edges) => edges,
                    _ => [0; 4],
                },
            }
        };
        let mut highlight = None;
        let owner = std::cell::Cell::new(None);
        let mut emit = |p: Quad, uv: Rect, mat: Material, f: f32, base: f32| {
            let a = uv.inset(0.01);
            let mut vs = [
                corner(p[0], [a.x, a.y], mat, f, base),
                corner(p[1], [a.right(), a.y], mat, f, base),
                corner(p[2], [a.x, a.bottom()], mat, f, base),
                corner(p[3], [a.right(), a.bottom()], mat, f, base),
            ];
            if let Material::Lid(left, right) = mat {
                // Triangular fan, with the last two vertices at the hub.
                for (v, [u, w]) in vs.iter_mut().zip([left, right, [0.; 2], [0.; 2]]) {
                    v.uv = [a.cx() + u * a.w * 0.5, a.cy() + w * a.h * 0.5];
                }
            }
            if let Material::Water(depths) = mat {
                for (vertex, depth) in vs.iter_mut().zip(depths) {
                    vertex.base = f;
                    vertex.color[3] = depth;
                }
            }
            // Keep the local player legible behind narrow scenery such as
            // a door jamb, while retaining the actor's world-space lighting.
            if ortho && owner.get().is_none() {
                for v in &mut vs {
                    v.pos[2] = 0.01;
                }
            }
            const QUAD: [usize; 6] = [0, 1, 2, 1, 2, 3];
            // Stamp the same cutout behind the sprite. Keeping the offsets in
            // clip space avoids sampling adjacent frames from the atlas.
            if matches!(style, Style::Storybook | Style::Woodcut | Style::Classic)
                && asset.settings().get(styles::Control::Outline) > 0
                && matches!(
                    mat,
                    Material::Actor | Material::Emitter | Material::Flame | Material::Prop
                )
            {
                let stroke = (r.w / 660.).clamp(1., 3.)
                    * f32::from(asset.settings().get(styles::Control::Outline))
                    / 100.;
                for (dx, dy) in [(stroke, 0.), (-stroke, 0.), (0., stroke), (0., -stroke)] {
                    for i in QUAD {
                        let mut v = vs[i];
                        v.mode = Material::Outline.mode();
                        v.pos[0] += 2. * dx / c.screen.w * v.pos[3];
                        v.pos[1] += 2. * dy / c.screen.h * v.pos[3];
                        v.pos[2] += 0.0001 * v.pos[3];
                        c.vertices.push(v);
                    }
                }
            }
            if ortho && let Some((level, point)) = owner.get() {
                c.ortho_hits.push((c.vertices.len(), level, point));
            }
            c.vertices.extend(QUAD.map(|i| vs[i]));
            [vs[0].pos, vs[3].pos]
        };
        if outdoors {
            let joints = self.map.roof_joints();
            for (i, s) in self.map.sections.iter().enumerate() {
                if ortho
                    && self
                        .map
                        .section(camera.point())
                        .is_some_and(|here| here.group == s.group)
                {
                    continue;
                }
                let top = self.map.roof_level(s);
                let joint = joints.iter().find(|j| j.hall == i || j.wing == i);
                let base = f32::from(s.foundation) / 16. + f32::from(top) * STOREY;
                for p in s.points() {
                    let [x, z] = p.map(|a| a as f32);
                    if (x - camera.x).hypot(z - camera.y) > 38.
                        || (ortho && lens.obstructs(x, z, base - 1., base + 4.))
                    {
                        continue;
                    }
                    owner.set(Some((0, p)));
                    if top > 0 && s.hollow {
                        timber::upper_walls(self.map, s, p, top, &mut |q, id, mat, f| {
                            emit(
                                q.map(|[x, y, z]| [x, y + base, z]),
                                self.lib.uv(id, 0),
                                mat,
                                f,
                                base,
                            )
                        });
                    }
                    if s.roof == Roof::None {
                        continue;
                    }
                    timber::roof_tile(self.map, s, p, joint, &mut |q, id, mat, f| {
                        emit(
                            q.map(|[x, y, z]| [x, y + base, z]),
                            self.lib.uv(id, 0),
                            mat,
                            f,
                            base,
                        )
                    });
                }
            }
        }
        for (level, cells) in self.map.layers() {
            if !self.visible_level(level) {
                continue;
            }
            for (&p @ [i, j], cell) in cells {
                owner.set(Some((level, p)));
                let x = i as f32;
                let z = j as f32;
                if ortho
                    && lens.outside_column(
                        x,
                        z,
                        r,
                        cell.facade.entrance != Entrance::Plain
                            && cell.object.is_some_and(|id| self.lib.is_door(id)),
                    )
                {
                    continue;
                }
                if (x - camera.x).hypot(z - camera.y) > if outdoors { 38. } else { 22. } {
                    continue;
                }
                // Show a descending flight through its opening without exposing
                // the rest of the basement outside the active room.
                if top_down && !outdoors && level < camera.level && cell.surface.incline.is_none() {
                    continue;
                }
                if let Some(wall) = cell.wall {
                    if ortho && outdoors {
                        let low = self.map.low(level, p, *cell) - 1.;
                        if !lens.obstructs(x, z, low, low + 2.5) {
                            let y = low + 2.5;
                            emit(
                                [
                                    [x - 0.5, y, z - 0.5],
                                    [x + 0.5, y, z - 0.5],
                                    [x - 0.5, y, z + 0.5],
                                    [x + 0.5, y, z + 0.5],
                                ],
                                self.lib.uv(if wall == WALL { FLOOR } else { wall }, 0),
                                Material::Floor,
                                0.81,
                                low + 1.,
                            );
                        }
                    }
                    continue;
                }
                let base = self.map.floor_at(level, p, *cell, 0., 0.);
                // Cut the column over the player as well as the diagonal
                // sightline. At high clearances these are different tiles.
                if ortho
                    && level > camera.level
                    && (camera.point() == p || lens.obstructs(x, z, base - 1.25, base + 1.5))
                {
                    continue;
                }
                self.structure(&lens, p, level, *cell, &mut |q, uv, mat, f| {
                    if ortho && matches!(mat, Material::WallX | Material::WallZ) {
                        let neighbor = [
                            (q[0][0] + q[1][0] - x).round() as i32,
                            (q[0][2] + q[1][2] - z).round() as i32,
                        ];
                        if cells.get(&neighbor).is_some_and(|n| n.wall.is_some()) {
                            owner.set(Some((level, neighbor)));
                        }
                    }
                    emit(q, uv, mat, f, base);
                    owner.set(Some((level, p)));
                });
                let trim = cell.facade.entrance;
                let is_door = cell.object.is_some_and(|id| self.lib.is_door(id));
                let framed = trim.frame() || (is_door && !outdoors && trim == Entrance::Auto);
                if framed {
                    let cut = ortho && (!outdoors || lens.obstructs(x, z, base - 1., base + 1.5));
                    let frame = masonry::Opening::new(self, level, p, base, cut);
                    let mut draw = |q: Quad, uv, mat, f| {
                        emit(q.map(|[x, y, z]| [x, y + base, z]), uv, mat, f, base);
                    };
                    frame.draw(self.lib, cell.facade.tiles, &mut draw);
                    if let Some(id) = cell.object.filter(|_| is_door) {
                        let uv = if level == camera.level {
                            self.tile_uv(p, id)
                        } else {
                            self.lib.animated(id, self.time)
                        };
                        frame.door(uv, self.opened.contains(&(level, p)), &mut draw);
                        if level == camera.level && selected == Some(p) {
                            let [a, b] = frame
                                .bounds()
                                .map(|[x, y, z]| lens.clip([x, y + base, z], c.screen, None));
                            if a[3] > 0.2 && b[3] > 0.2 {
                                highlight = Some((a, b, id));
                            }
                        }
                    }
                }
                let mut face = |mut quad: Quad, id, mat, f| {
                    for v in &mut quad {
                        v[1] += base;
                    }
                    emit(quad, self.lib.uv(id, 0), mat, f, base)
                };
                let visitor = (level == camera.level)
                    .then(|| c.visitors.get(&p).copied())
                    .flatten();
                let (heading, motion) =
                    visitor.map_or((cell.heading, cell.motion), |v| (v.heading, v.motion));
                let outfit = if let Some(v) = visitor {
                    v.costume
                } else if let Some(b) = cell.binding {
                    self.rules
                        .behaviors
                        .get(&b.behavior)
                        .and_then(|e| e.speaker)
                        .filter(|a| cell.object == Some(self.rules.actors[a].icon))
                        .and_then(|a| self.lib.costume(self.rules, a, None))
                } else {
                    motion.and_then(|m| m.fallen)
                };
                let visitor = visitor.map(|v| v.icon);
                let motion = motion.filter(|m| m.live());
                let falling = motion
                    .filter(|m| m.action == direction::Act::Fall)
                    .map(|m| m.brush);
                let Some(id) = visitor
                    .or(cell.object.filter(|_| !(framed && is_door)))
                    .or(falling)
                    .or_else(|| {
                        cell.field.map(|m| match m {
                            crate::rpg_rules::encounter::Magic::Fire => 610,
                            crate::rpg_rules::encounter::Magic::Barrier => 171,
                            _ => 503,
                        })
                    })
                else {
                    continue;
                };
                if self.lib.props == PropMode::Objects
                    && visitor.is_none()
                    && cell.object == Some(id)
                    && let Some(mesh) = self.lib.meshes.get(&id)
                {
                    let selected = selected == Some(p) && level == camera.level;
                    let mut lo = [f32::INFINITY; 2];
                    let mut hi = [f32::NEG_INFINITY; 2];
                    let rock = matches!(id, 22 | 42);
                    let mut draw = |mut q: Quad, uv, mat, light| {
                        // Bury the lower rock ring in the terrain at each
                        // vertex, including the downhill side of a slope.
                        if rock {
                            for v in &mut q {
                                if v[1] < base - 1. {
                                    v[1] = v[1].min(
                                        self.map.floor_at(level, p, *cell, v[0] - x, v[2] - z)
                                            - 1.025,
                                    );
                                }
                            }
                        }
                        if selected {
                            for pos in q {
                                let clip = lens.clip(pos, c.screen, None);
                                if clip[3] > 0.2 {
                                    for i in 0..2 {
                                        let v = clip[i] / clip[3];
                                        lo[i] = lo[i].min(v);
                                        hi[i] = hi[i].max(v);
                                    }
                                }
                            }
                        }
                        emit(q, uv, mat, light, base);
                    };
                    let facing = if rock {
                        (i * 13 + j * 7).rem_euclid(8) as u8
                    } else {
                        heading
                    };
                    let local_x = mesh.draw([x, base - 1., z], facing, &mut draw);
                    if let Some((uv, bottom, width, height)) = self.flame(id, cell.light.is_some())
                    {
                        let side = if id == FIREPLACE { local_x } else { [-dz, dx] };
                        let at = |u: f32, h: f32| {
                            [
                                x + side[0] * u * width,
                                base - 1. + bottom + h,
                                z + side[1] * u * width,
                            ]
                        };
                        draw(
                            [at(-0.5, height), at(0.5, height), at(-0.5, 0.), at(0.5, 0.)],
                            uv,
                            Material::Flame,
                            1.,
                        );
                    }
                    if selected && lo[0].is_finite() {
                        highlight = Some(([lo[0], hi[1], 0., 1.], [hi[0], lo[1], 0., 1.], id));
                    }
                    continue;
                }
                let door = self.lib.is_door(id);
                if outdoors && id == TORCH {
                    // Outdoor torches have a wooden stake below the flame.
                    let post = |u: f32, h: f32| [x + dx * 0.03 - dz * u, h, z + dz * 0.03 + dx * u];
                    face(
                        [
                            post(-0.055, 0.09),
                            post(0.055, 0.09),
                            post(-0.065, -1.08),
                            post(0.065, -1.08),
                        ],
                        211,
                        Material::Prop,
                        0.85,
                    );
                }
                let actor = self.lib.brush(id).sheet == "actors";
                let (bottom, h) = if !self.lib.classic && id == 760 && outfit.is_none() {
                    (-1., 2.3)
                } else if id == 813 && self.lib.classic {
                    (-1., 0.34)
                } else if door {
                    (-1., if ortho && !outdoors { 1.8 } else { 2. })
                } else if matches!(id, 25..=27) {
                    (-1., 3.4 + ((i * 7 + j * 3).rem_euclid(10) as f32) * 0.18)
                } else if outdoors && id == art::SMALL_TREE {
                    (-1., 2.)
                } else if id == FIREPLACE {
                    (-1., if ortho { 1.54 } else { 1.25 })
                } else if id == 37 {
                    (-1., 0.32)
                } else if actor {
                    (-1., if ortho { ACTOR_HEIGHT } else { 1.65 })
                } else if id == TORCH {
                    (if top_down && !outdoors { -0.67 } else { -0.2 }, 1.18)
                } else {
                    (-1., if ortho { 1.07 } else { 0.8 })
                };
                if ortho
                    && (matches!(id, 25..=27) || outdoors && id == art::SMALL_TREE)
                    && lens.obstructs(x, z, base + bottom, base + bottom + h)
                {
                    continue;
                }
                let actor_uv = if actor {
                    let sight = if ortho {
                        [dx, dz]
                    } else {
                        [x - camera.x, z - camera.y]
                    };
                    let facing = heading as f32 * std::f32::consts::FRAC_PI_4;
                    let mut outfit = outfit;
                    let body = if outfit.is_some() {
                        direction::HUMAN
                    } else {
                        id
                    };
                    let mut row = direction::row(facing, sight, self.lib.views(body));
                    let mut frame = motion
                        .filter(|m| m.brush == id)
                        .map(|m| m.for_body(outfit.is_some()).frame(self.lib))
                        .or_else(|| self.lib.animation_frame(body, self.time))
                        .unwrap_or(0);
                    if level == camera.level
                        && let Some((q, b, d)) = c.poses.preview
                        && q == p
                        && b == id
                    {
                        row = d;
                        outfit = None;
                        if let Some((_, _, f)) = self.preview {
                            frame = f;
                        }
                    }
                    Some(
                        c.poses
                            .actor_uv(self.lib, c.mapping.as_ref(), id, frame, row, outfit),
                    )
                } else {
                    None
                };
                let (sx, sz) = if door {
                    if opening::horizontal(cells, p, cell.facade) {
                        (0.50, 0.)
                    } else {
                        (0., 0.50)
                    }
                } else {
                    let uv = self.lib.uv(id, 0);
                    let w = 0.5 * h * uv.w / uv.h * sprite_scale;
                    (-dz * w, dx * w)
                };
                let compact = ortho && !outdoors && trim == Entrance::Auto;
                if door
                    && outdoors
                    && level == 0
                    && matches!(trim, Entrance::Timber | Entrance::Auto)
                    && let Some(s) = self.map.section(p)
                {
                    timber::doorway(p, cells, sx != 0., cell.facade, s, &mut face);
                } else if door
                    && trim != Entrance::Plain
                    && (compact
                        || matches!(trim, Entrance::Stone | Entrance::Timber)
                        || (outdoors && cell.gate.is_some()))
                    && (compact
                        || trim == Entrance::Stone
                        || !timber::entrance(p, cells, sx != 0., cell.facade, &mut face))
                {
                    // One complete block per face, taken from the top course.
                    let wall = self.lib.uv(cell.facade.tiles.stone, 0);
                    let block = rect(wall.x, wall.y, wall.w / 2., wall.h / 4.);
                    portal(x, z, sx != 0., compact, &mut |q, m, f| {
                        emit(
                            q.map(|[x, y, z]| [x, y + base, z]),
                            block,
                            m,
                            if compact { f * 1.33 } else { f },
                            base,
                        );
                    });
                }
                let mut face = |mut quad: Quad, id, mat, f| {
                    for v in &mut quad {
                        v[1] += base;
                    }
                    let uv = if let Some(uv) = actor_uv {
                        uv
                    } else if level == camera.level {
                        self.tile_uv(p, id)
                    } else {
                        self.lib.animated(id, self.time)
                    };
                    emit(quad, uv, mat, f, base)
                };
                // Keep the leaf in the exterior frame when looking along
                // the wall. A door at the cell centre disappears behind the jamb.
                let (x, z) = if door
                    && level == 0
                    && cell.gate.is_some()
                    && let Some(s) = self.map.section(p)
                    && !s.hollow
                    && trim == Entrance::Timber
                {
                    let [dx, dz] = DIRECTIONS[cell.facade.facing.unwrap_or(s.front) as usize];
                    (x + 0.49 * dx as f32, z + 0.49 * dz as f32)
                } else {
                    (x, z)
                };
                let (x, z, sx, sz) = if door && self.opened.contains(&(level, p)) {
                    (
                        x + 0.76 * sx + sz,
                        z + 0.76 * sz - sx,
                        -sz + 0.24 * sx,
                        sx + 0.24 * sz,
                    )
                } else {
                    (x, z, sx, sz)
                };
                let [a, b] = face(
                    [
                        [x - sx, bottom + h, z - sz],
                        [x + sx, bottom + h, z + sz],
                        [x - sx, bottom, z - sz],
                        [x + sx, bottom, z + sz],
                    ],
                    id,
                    if door {
                        Material::Door
                    } else if actor {
                        Material::Actor
                    } else if cell.light.is_some() {
                        Material::Emitter
                    } else {
                        Material::Prop
                    },
                    1.,
                );
                if id == FIREPLACE && cell.light.is_some() {
                    let flame =
                        |u: f32, h: f32| [x - dx * 0.025 - dz * u, h - 1., z - dz * 0.025 + dx * u];
                    face(
                        [
                            flame(-0.3, 0.63),
                            flame(0.3, 0.63),
                            flame(-0.3, 0.03),
                            flame(0.3, 0.03),
                        ],
                        LOG_FIRE,
                        Material::Emitter,
                        1.,
                    );
                }
                if level == camera.level && selected == Some(p) && a[3] > 0.2 && b[3] > 0.2 {
                    highlight = Some((a, b, id));
                }
            }
        }
        if ortho
            && let Some(hero) = self.rules.actors.get(&self.rules.player)
            && self
                .map
                .span(camera.level, camera.point(), camera.x, camera.y)
                .is_some()
        {
            owner.set(None);
            let outfit = c
                .poses
                .worn
                .or_else(|| self.lib.costume(self.rules, self.rules.player, None));
            let body = if outfit.is_some() {
                direction::HUMAN
            } else {
                hero.icon
            };
            let row = direction::row(camera.yaw, [dx, dz], self.lib.views(body));
            let frame = c
                .poses
                .hero
                .filter(|m| m.brush == hero.icon)
                .map(|m| m.for_body(outfit.is_some()).frame(self.lib))
                .or_else(|| self.lib.animation_frame(body, self.time))
                .unwrap_or(0);
            let uv = c
                .poses
                .actor_uv(self.lib, c.mapping.as_ref(), hero.icon, frame, row, outfit);
            let height = ACTOR_HEIGHT;
            let half = 0.5 * height * uv.w / uv.h * sprite_scale;
            let base = self.map.elevation(camera);
            let at = |u: f32, h: f32| [camera.x - dz * u, base - 1. + h, camera.y + dx * u];
            let player = [
                at(-half, height),
                at(half, height),
                at(-half, 0.),
                at(half, 0.),
            ];
            emit(player, uv, Material::Actor, 1.2, base);
            lens.facing(c, camera);
        }
        // Fill uncovered pixels at the far plane before editor overlays.
        if ortho || sky || c.colors.output[0] != 0 {
            let start = c.vertices.len();
            let background = if ortho {
                rgb(0x090d14)
            } else {
                [0.025, 0.065, 0.1, 1.]
            };
            c.quad(
                r,
                rect(
                    -r.w * 0.5 / focus,
                    -r.h * 0.5 / focus,
                    r.w / focus,
                    r.h / focus,
                ),
                background,
                background,
                19,
            );
            for v in &mut c.vertices[start..] {
                v.pos[2] = 1.;
            }
        }
        if let Some((a, b, id)) = highlight {
            let x = (1. + a[0] / a[3]) * c.screen.w * 0.5;
            let y = (1. - a[1] / a[3]) * c.screen.h * 0.5;
            let w = (1. + b[0] / b[3]) * c.screen.w * 0.5 - x;
            let h = (1. - b[1] / b[3]) * c.screen.h * 0.5 - y;
            let pad = if id == TORCH { w * 0.22 } else { 0. };
            let area = rect(x + pad, y, w - 2. * pad, h).inset(-7.);
            if w > 0. && h > 0. && r.has([area.cx(), area.cy()]) {
                c.clip = r;
                for (u, sign) in [(area.x, 1.), (area.right(), -1.)] {
                    for (v, dir) in [(area.y, 1.), (area.bottom(), -1.)] {
                        for edge in [
                            rect(u.min(u + 19. * sign), v - 1.5, 19., 3.),
                            rect(u - 1.5, v.min(v + 19. * dir), 3., 19.),
                        ] {
                            c.fill(edge.inset(-1.), INK);
                            c.fill(edge, GOLD);
                        }
                    }
                }
                c.clip = c.screen;
            }
        }
    }
}

impl Editor {
    // Ray through a viewport pixel in the same basis as scene(). Stop at
    // the first occupied cell or floor instead of painting through a wall.
    pub(super) fn pick_scene(&self, r: Rect) -> Option<Point> {
        if self.view_angle().orthographic() {
            return self.pick_orthographic();
        }
        let camera = self.camera;
        let [dx, dz] = camera.forward();
        let (s, c) = camera.pitch.sin_cos();
        let f = r.w.min(r.h * 1.6) * 0.61;
        let u = (self.mouse[0] - r.cx()) / f;
        let v = (r.cy() - self.mouse[1]) / f;
        let forward = c - v * s;
        let mut previous = None;
        let eye = self.map().elevation(camera);
        for i in 1..=440 {
            let d = i as f32 * 0.05;
            let world_y = eye + (s + v * c) * d;
            let x = camera.x + d * (forward * dx - u * dz);
            let z = camera.y + d * (forward * dz + u * dx);
            let p = [x.round() as i32, z.round() as i32];
            // A ray into a different storey must never paint a hidden floor.
            if !self.map().storeys.is_empty()
                && self.map().layers().any(|(level, _)| {
                    level != camera.level
                        && self
                            .map()
                            .span(level, p, x, z)
                            .is_some_and(|s| (s.floor - 1. ..s.top - 1.).contains(&world_y))
                })
            {
                return None;
            }
            let Some(cell) = self.cells().get(&p) else {
                return if self.tool == Tool::Paint
                    && (self.lib.is_door(self.brush)
                        || matches!(self.lib.rules.get(&self.brush), Some(Placement::Wall)))
                {
                    Some(p)
                } else {
                    previous
                };
            };
            let y = world_y
                - self
                    .map()
                    .floor_at(camera.level, p, *cell, x - p[0] as f32, z - p[1] as f32);
            if self.map().visual.outdoors && y >= CEILING {
                if matches!(cell.object, Some(25..=27)) && y < 3. {
                    return Some(p);
                }
                continue;
            }
            if cell.wall.is_some()
                || y < -1.
                || world_y >= self.map().cap(camera.level, p, *cell) - 1.
            {
                return Some(p);
            }
            let host = opening::anchor(self.cells(), p);
            if host != p
                && self.cells()[&host]
                    .object
                    .is_some_and(|id| self.lib.is_door(id))
                && !self.opened.contains(&(camera.level, host))
            {
                return Some(host);
            }
            if let Some(id) = cell.object
                && !self.opened.contains(&(self.camera.level, p))
            {
                let actor = self.lib.brush(id).sheet == "actors";
                if self.lib.is_door(id)
                    || matches!(id, 25..=27)
                    || self.map().visual.outdoors && id == art::SMALL_TREE && y < 1.
                    || actor && y < 0.65
                    || id == TORCH && (-0.2..0.98).contains(&y)
                    || self.lib.props == PropMode::Objects
                        && ((id == 551 && y < 0.01) || (id == FIREPLACE && y < 0.195))
                    || y < -0.2
                {
                    return Some(p);
                }
            }
            previous = Some(p);
        }
        None
    }
}
