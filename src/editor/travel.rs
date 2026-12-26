use super::*;
use crate::rpg_visual::{Timeline, TransitionKind, WorldClock};

const CLOCK_STEP: u16 = 5;
pub(super) const LAST_MINUTE: u16 = 1440 - CLOCK_STEP;

pub(super) fn clock_track(control: Rect) -> Rect {
    rect(control.x + 10., control.y + 26., control.w - 20., 7.)
}

#[derive(Clone)]
pub(super) struct Scene {
    pub map: usize,
    pub camera: Camera,
    pub opened: Doors,
    pub style: styles::StyleId,
}

pub(super) struct Session {
    pub view_zoom: f32,
    pub original: Project,
    pub test: playtest::Test,
    pub adventure: adventure::Adventure,
    pub player: crate::rpg_rules::encounter::Player,
    pub fixtures: crate::rpg_rules::shared::Shared<crate::rpg_rules::encounter::Fixtures>,
    pub editor: Scene,
    pub clock: WorldClock,
    pub doors: BTreeMap<usize, Doors>,
}

pub(super) struct Entry {
    pub timeline: Timeline<u32>,
    pub source: Scene,
    pub captured: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Page {
    Main,
    Manage,
    ConfirmDelete,
    Perspective,
    Ceilings,
    Landing,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum MapAction {
    Page(Page),
    Order(i32),
    Delete,
    Mark,
    UseMark,
    DefaultArrival,
    Landing(usize, i32),
    Valley,
    Toggle,
    Rename,
    Style(i32),
    ProjectStyle(i32),
    ProjectView(Perspective),
    MapView(Option<Perspective>),
    Edit,
    Outdoors(bool),
    Kind(TransitionKind),
    Duration,
    Color(u32),
    Replay,
    Time,
    Rate,
    Link(i32),
    WalkIn,
    SetArrival,
}

impl Editor {
    pub(super) fn previewing_draft(&self) -> bool {
        self.playing
            .as_ref()
            .is_none_or(|s| s.editor.map == self.state.map)
    }
    pub(super) fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
    pub(super) fn scene_state(&self) -> Scene {
        Scene {
            map: self.state.map,
            camera: self.camera,
            opened: self.opened.clone(),
            style: self.preview,
        }
    }
    pub(super) fn play(&mut self) {
        self.toggle_play(PlayMode::Full, Origin::Here)
    }
    pub(super) fn start_play(&mut self, mode: PlayMode, origin: Origin) {
        self.launch = None;
        if self.playing.is_none() {
            self.toggle_play(mode, origin);
        }
    }
    fn toggle_play(&mut self, mode: PlayMode, origin: Origin) {
        self.water = None;
        self.clear_keys();
        self.clear_entry();
        self.notice = None;
        if let Some(session) = self.playing.take() {
            self.state.project = session.original;
            let s = session.editor;
            self.state.map = s.map;
            self.camera = s.camera;
            self.opened = s.opened;
            self.preview = s.style;
        } else {
            let editor = self.scene_state();
            if origin == Origin::Start {
                self.state.map = 0;
                self.camera = self.map().start_camera();
                self.preview = self.resolved();
            }
            self.opened.clear();
            self.relocate();
            if !self.passable(self.camera.point()) {
                self.state.map = editor.map;
                self.camera = editor.camera;
                self.preview = editor.style;
                self.opened = editor.opened;
                self.message("Draw a walkable room before starting Play");
                return;
            }
            let mut clock = self.state.project.clock;
            clock.start_ms = self.now_ms();
            self.playing = Some(Session {
                view_zoom: 1.,
                original: self.state.project.clone(),
                adventure: Default::default(),
                player: self.state.project.rules.spawn().expect("validated player"),
                fixtures: Default::default(),
                editor,
                test: playtest::Test::new(mode),
                clock,
                doors: BTreeMap::new(),
            });
            self.start_events();
        }
    }
    pub(super) fn clear_entry(&mut self) {
        self.entry = None;
        self.canvas.capture = None;
    }
    fn start_entry(&mut self, source: Scene) {
        self.clear_entry();
        let transition = self.map().visual.entry;
        let timeline = Timeline {
            from: self.state.project.maps[source.map].id,
            to: self.map().id,
            start_ms: self.now_ms(),
            transition,
        };
        if !timeline.sample(timeline.start_ms).finished {
            self.entry = Some(Entry {
                timeline,
                source,
                captured: false,
            });
        }
    }
    pub(super) fn travel(&mut self, gate: Gate) {
        let Some(dest) = self.state.project.index(gate.map) else {
            return;
        };
        if self.playing.is_none() {
            self.message(format!(
                "Play to enter {}",
                self.state.project.maps[dest].name
            ));
            return;
        }
        let source = self.scene_state();
        let session = self.playing.as_mut().unwrap();
        session
            .doors
            .insert(source.map, std::mem::take(&mut self.opened));
        self.opened = session.doors.remove(&dest).unwrap_or_default();
        self.state.map = dest;
        session.test.selected = None;
        self.camera = gate
            .arrival
            .map_or_else(|| self.map().start_camera(), Arrival::camera);
        self.relocate();
        if !self.passable(self.camera.point()) {
            self.state.map = source.map;
            self.camera = source.camera;
            self.opened = source.opened;
            self.message("No walkable arrival on that map");
            return;
        }
        self.preview = self.resolved();
        self.start_entry(source);
        self.start_events();
    }
    pub(super) fn resolved(&self) -> styles::StyleId {
        self.map().visual.resolve(self.state.project.styles.active)
    }
    pub(super) fn map_slide(&mut self, r: Rect, action: MapAction) {
        let r = if action == MapAction::Time {
            clock_track(r)
        } else {
            r
        };
        let t = ((self.mouse[0] - r.x) / r.w).clamp(0., 1.);
        match action {
            MapAction::Duration => {
                self.map_mut().visual.entry.duration_ms = 100 + (t * 49.).round() as u32 * 100
            }
            MapAction::Time => {
                self.state.project.clock.minute =
                    (t * f32::from(LAST_MINUTE / CLOCK_STEP)).round() as u16 * CLOCK_STEP
            }
            _ => unreachable!(),
        }
    }
    pub(super) fn map_action(&mut self, action: MapAction, r: Rect) {
        use MapAction::*;
        self.clear_entry();
        match action {
            Page(page) => {
                if page == self::Page::Ceilings {
                    self.ceiling_brush.beam = false;
                    self.tool = Tool::Select;
                }
                self.map_page = page;
                return;
            }
            Order(d) => {
                let i = self.state.map;
                let j = i.saturating_add_signed(d as isize);
                if i == j || j >= self.state.project.maps.len() {
                    return;
                }
                self.begin();
                self.state.project.maps.swap(i, j);
                self.state.map = j;
                self.first_map = self.first_map.min(j).max(j.saturating_sub(2));
                self.previous = None;
                self.commit();
                return;
            }
            Delete => {
                self.remove_map();
                return;
            }
            Mark => {
                if !self.passable(self.camera.point()) {
                    self.message("Mark a walkable tile");
                    return;
                }
                self.landing_mark = Some((self.map().id, self.camera_arrival()));
                self.message("Landing marked. Select the source door.");
                return;
            }
            DefaultArrival | UseMark | Landing(..) => {
                self.edit_landing(action);
                return;
            }
            Valley => {
                self.generate_valley();
                return;
            }
            Toggle => {
                self.map_panel = !self.map_panel;
                return;
            }
            Rename => {
                self.map_name = Some(self.map().name.clone());
                self.focus_field();
                return;
            }
            Edit => {
                self.preview = self.resolved();
                self.style_action(StyleAction::Open, r);
                return;
            }
            Replay => {
                self.preview_view = None;
                self.preview = self.resolved();
                if self.mode == Mode::Plan {
                    self.mode = Mode::Three;
                    self.tool = Tool::Select;
                }
                let source = self.previous.clone().unwrap_or_else(|| {
                    let map = self
                        .state
                        .project
                        .maps
                        .iter()
                        .position(|m| {
                            m.layers()
                                .flat_map(|(_, cells)| cells.values())
                                .any(|c| c.gate.is_some_and(|g| g.map == self.map().id))
                        })
                        .unwrap_or(self.state.map);
                    let style = if map == self.state.map {
                        self.state.project.styles.active
                    } else {
                        self.state.project.maps[map]
                            .visual
                            .resolve(self.state.project.styles.active)
                    };
                    Scene {
                        map,
                        camera: self.state.project.maps[map].arrival.camera(),
                        opened: Default::default(),
                        style,
                    }
                });
                self.start_entry(source);
                if self.entry.is_none() {
                    self.message("Instant entry");
                }
                return;
            }
            Duration | Time => {
                self.begin();
                self.map_slide(r, action);
                self.drag = Some(Drag::Map(r, action));
                return;
            }
            _ => (),
        }
        self.begin();
        let visual = self.map().visual;
        match action {
            Style(delta) => {
                let book = &self.state.project.styles;
                let next = match visual.style {
                    None => Some(if delta > 0 { 0 } else { book.step(0, -1) }),
                    Some(id) if (id == 0 && delta < 0) || (delta > 0 && book.step(id, 1) == 0) => {
                        None
                    }
                    Some(id) => Some(book.step(id, delta)),
                };
                self.map_mut().visual.style = next;
                self.preview = self.resolved();
            }
            ProjectView(mode) => {
                self.preview_view = None;
                self.state.project.perspective = mode;
            }
            MapView(mode) => {
                self.preview_view = None;
                self.map_mut().perspective = mode;
            }
            ProjectStyle(delta) => {
                let book = &mut self.state.project.styles;
                book.active = book.step(book.active, delta);
                self.preview = self.resolved();
            }
            Outdoors(v) => self.map_mut().visual.outdoors = v,
            Kind(kind) => self.map_mut().visual.entry.kind = kind,
            Color(color) => self.map_mut().visual.entry.color = color,
            Rate => {
                let clock = &mut self.state.project.clock;
                clock.ms_per_minute = match clock.ms_per_minute {
                    1000 => 250,
                    250 => 0,
                    0 => 5000,
                    _ => 1000,
                };
            }
            SetArrival => {
                let point = self.camera.point();
                if self.passable(point) {
                    self.map_mut().arrival = self.camera_arrival();
                    self.message(format!("Arrival set at {}, {}", point[0], point[1]));
                } else {
                    self.message("Place the camera on a walkable tile");
                }
            }
            WalkIn => {
                if let Some(p) = self.selected
                    && let Some(g) = self.cells_mut().get_mut(&p).and_then(|c| c.gate.as_mut())
                {
                    g.walk_in = !g.walk_in;
                }
            }
            Link(delta) => {
                if let Some(p) = self.selected
                    && let Some(cell) = self.cells().get(&p)
                    && cell.object.is_some_and(|id| self.lib.is_door(id))
                {
                    let ids: Vec<_> = std::iter::once(None)
                        .chain(
                            self.state
                                .project
                                .maps
                                .iter()
                                .filter(|m| m.id != self.map().id)
                                .map(|m| Some(m.id)),
                        )
                        .collect();
                    let at = ids
                        .iter()
                        .position(|&id| id == cell.gate.map(|g| g.map))
                        .unwrap_or(0);
                    let next = ids[(at as i32 + delta).rem_euclid(ids.len() as i32) as usize];
                    let target = self.cells_mut().get_mut(&p).unwrap();
                    if next.is_some() {
                        target.binding = None;
                    }
                    target.gate = next.map(|map| Gate {
                        map,
                        arrival: None,
                        walk_in: false,
                    });
                    self.opened.remove(&(self.camera.level, p));
                }
            }
            _ => unreachable!(),
        }
        self.commit();
    }
}

impl Editor {
    fn camera_arrival(&self) -> Arrival {
        Arrival {
            point: self.camera.point(),
            level: self.camera.level,
            facing: ((self.camera.yaw / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4)
                as u8,
        }
    }
    fn remove_map(&mut self) {
        use crate::rpg_rules::encounter::{Kind, Step};
        let id = self.map().id;
        let project = &self.state.project;
        if self.map_page != Page::ConfirmDelete || project.maps.len() == 1 {
            self.message("Keep at least one map");
            return;
        }
        if project.maps.iter().any(|m| {
            m.layers()
                .any(|(_, cells)| cells.values().any(|c| c.gate.is_some_and(|g| g.map == id)))
        }) {
            self.message("Unlink incoming doors first");
            return;
        }
        if project
            .rules
            .catalogs
            .locations
            .values()
            .any(|l| l.map == id)
            || project
                .rules
                .behaviors
                .values()
                .flat_map(|b| b.steps())
                .any(|s| matches!(s,Step::Op(op) if op.kind==Kind::Travel && op.value as u32==id))
        {
            self.message("Move named locations or change Travel steps first");
            return;
        }
        self.begin();
        self.state.project.maps.remove(self.state.map);
        self.state.project.rules.catalogs.weather.remove(&id);
        self.previous = None;
        self.landing_mark = None;
        self.switch_map(self.state.map.min(self.state.project.maps.len() - 1));
        self.commit();
    }

    fn edit_landing(&mut self, action: MapAction) {
        let Some(p) = self.selected else { return };
        let Some(gate) = self.cells().get(&p).and_then(|c| c.gate) else {
            return;
        };
        let dest = &self.state.project.maps[self.state.project.index(gate.map).unwrap()];
        let mut a = gate.arrival.unwrap_or(dest.arrival);
        let value = match action {
            MapAction::DefaultArrival => None,
            MapAction::UseMark => {
                let Some((id, mark)) = self.landing_mark else {
                    return;
                };
                if gate.map != id || !dest.has_level(mark.level) {
                    self.message("Mark a landing on the destination map");
                    return;
                }
                Some(mark)
            }
            MapAction::Landing(field, d) => {
                match field {
                    0 | 1 => a.point[field] = (a.point[field] + d).clamp(-100000, 100000),
                    2 => {
                        let mut levels = dest.layers().map(|(l, _)| l).collect::<Vec<_>>();
                        levels.sort_unstable();
                        a.level = library::next(&levels, a.level, d);
                    }
                    3 => a.facing = (i32::from(a.facing) + d).rem_euclid(4) as u8,
                    _ => return,
                }
                Some(a)
            }
            _ => return,
        };
        self.begin();
        self.cells_mut()
            .get_mut(&p)
            .unwrap()
            .gate
            .as_mut()
            .unwrap()
            .arrival = value;
        self.commit();
    }
}
