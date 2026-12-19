mod art;
mod building;
mod landscape;
use building::{Build, FloorAction};
use landscape::{Adjust, Sculpt, Shape};
mod colors;
mod draw;
mod gpu;
mod keyboard;
pub mod menu;
#[cfg(feature = "desktop")]
mod updates;
#[cfg(feature = "desktop")]
use updates::UpdateAction;
mod lighting;
mod lospec;
mod style_editor;
mod styles;
mod travel;
use travel::{Entry, MapAction, Scene, Session};
mod ui;
mod view;
mod world;
use super::{Brush, BrushId, Catalog, Placement};
use art::{CLIPS, SKELETON};
use colors::Colors;
use draw::*;
pub use gpu::Display;
use image::RgbaImage;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use style_editor::{Section, StyleAction, StyleDraft};
use world::*;

pub const TITLE: &str = "Eldiron: First Light";
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    New,
    Open,
    Save,
    SaveAs,
    Copy,
    Paste,
    Undo,
    Redo,
    Quit,
    Guide,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Plan,
    Three,
    Mixed,
}
// Technique IDs are shared with styles.wgsl.
#[derive(
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Debug,
    Default,
    serde::Serialize,
    serde::Deserialize,
)]
#[repr(u32)]
enum Style {
    #[default]
    FirstLight,
    Classic,
    Gothic,
    Storybook,
    Woodcut,
}
impl Style {
    const ALL: [Self; 5] = [
        Self::FirstLight,
        Self::Classic,
        Self::Gothic,
        Self::Storybook,
        Self::Woodcut,
    ];
    fn name(self) -> &'static str {
        match self {
            Self::FirstLight => "First Light",
            Self::Classic => "Classic",
            Self::Gothic => "Gothic",
            Self::Storybook => "Storybook",
            Self::Woodcut => "Woodcut",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tool {
    Sculpt(Shape),
    Build(Build),
    Select,
    Paint,
    Erase,
    Pick,
    Room,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    #[cfg(feature = "desktop")]
    Menu(Option<usize>),
    #[cfg(feature = "desktop")]
    Shortcut(char, bool),
    #[cfg(feature = "desktop")]
    Update(UpdateAction),
    Terrain,
    TerrainSetting(Adjust),
    Floor(FloorAction),
    Host(Command),
    Mode(Mode),
    Style(i32),
    Inspect(StyleAction),
    MapSettings(MapAction),
    Play,
    Tool(Tool),
    Zoom(f32),
    Fit,
    Map(usize),
    Add,
    Brush(BrushId),
    Group(usize),
    More(usize),
    Search,
    Frame(usize),
    Cycle,
    Clip(usize),
    Radius,
    Intensity,
    Tint,
    Flicker,
    Plan,
    Look,
    Walk(f32, f32),
    Interact,
    Frames(i32),
    Maps(i32),
    LightPanel,
    ArtPanel,
}
#[derive(Clone)]
struct Hit {
    rect: Rect,
    action: Action,
    hint: String,
}
struct Group {
    name: String,
    pinned: Vec<BrushId>,
    all: Vec<BrushId>,
    open: bool,
    all_visible: bool,
}

const ART_WIDTH: u32 = 2048;
const ART_HEIGHT: u32 = 704;
struct Library {
    catalog: Catalog,
    indices: BTreeMap<BrushId, usize>,
    rules: BTreeMap<BrushId, Placement>,
    groups: Vec<Group>,
    strips: BTreeMap<BrushId, Rect>,
    original: RgbaImage,
    pixels: RgbaImage,
}
impl Library {
    fn new() -> Self {
        let catalog = Catalog::bundled().expect("Bundled catalog");
        let mut original = RgbaImage::new(ART_WIDTH, ART_HEIGHT);
        let mut end = 0;
        for (x, bytes) in [
            (
                0,
                include_bytes!("../../assets/3DTileset_big_part.png").as_slice(),
            ),
            (
                512,
                include_bytes!("../../assets/NPC_sprite_sheet.png").as_slice(),
            ),
        ] {
            let sheet = image::load_from_memory(bytes).unwrap().into_rgba8();
            end = end.max(x + sheet.width());
            image::imageops::replace(&mut original, &sheet, x.into(), 0);
        }
        let strips = art::pack(&mut original, &catalog, end);
        let indices = catalog
            .entries
            .iter()
            .enumerate()
            .map(|(i, b)| (b.brush_index, i))
            .collect();
        let mut groups = Vec::new();
        let starters: [(&str, &[BrushId]); 4] = [
            (
                "Surfaces",
                &[WALL, 113, 246, 115, art::PLANKS, 392, 70, FLOOR],
            ),
            ("Doors", &[art::OAK_DOOR, 390, 418, 715]),
            ("Props", &[TORCH, 708, 712, 553, 477, 469, 475, 327]),
            ("Characters", &[739, 734, 750, 747, SKELETON]),
        ];
        for (name, pinned) in starters
            .iter()
            .copied()
            .chain(catalog.entries.iter().map(|b| (b.group.as_str(), &[][..])))
        {
            if name == "Interface" || groups.iter().any(|g: &Group| g.name == name) {
                continue;
            }
            let all: Vec<_> = catalog
                .entries
                .iter()
                .filter(|b| b.group == name && (!b.review || b.brush_index == SKELETON))
                .map(|b| b.brush_index)
                .collect();
            if !all.is_empty() {
                groups.push(Group {
                    name: name.into(),
                    pinned: pinned.into(),
                    all,
                    open: !pinned.is_empty(),
                    all_visible: pinned.is_empty(),
                });
            }
        }
        Self {
            catalog,
            indices,
            rules: crate::placement_defaults().unwrap(),
            groups,
            strips,
            pixels: original.clone(),
            original,
        }
    }
    fn ground_brush(&self, id: BrushId) -> bool {
        matches!(self.brush(id).group.as_str(), "Surfaces" | "Water")
            && !matches!(self.rules.get(&id), Some(Placement::Wall))
    }
    fn brush(&self, id: BrushId) -> &Brush {
        &self.catalog.entries[self.indices[&id]]
    }
    fn uv(&self, id: BrushId, frame: usize) -> Rect {
        if let Some(&first) = self.strips.get(&id) {
            return Rect {
                x: first.x + first.w * frame as f32,
                ..first
            };
        }
        self.source_uv(id, frame)
    }
    fn source_uv(&self, id: BrushId, frame: usize) -> Rect {
        let b = self.brush(id);
        let [x, y, w, h] = b.frames[frame];
        rect(
            (x * 16 + if b.sheet == "actors" { 512 } else { 0 }) as f32,
            (y * 16) as f32,
            (w * 16) as f32,
            (h * 16) as f32,
        )
    }
    fn animation_frame(&self, id: BrushId, time: f32) -> Option<usize> {
        if id == SKELETON && self.strips.contains_key(&id) {
            return Some(CLIPS[0].at(time));
        }
        let b = self.brush(id);
        b.frame_ms
            .map(|ms| (time * 1000.).round() as usize / ms as usize % b.frames.len())
    }
    fn animated(&self, id: BrushId, time: f32) -> Rect {
        self.uv(id, self.animation_frame(id, time).unwrap_or(0))
    }
    fn is_door(&self, id: BrushId) -> bool {
        self.brush(id).group == "Doors"
    }
    fn is_light(&self, id: BrushId) -> bool {
        matches!(
            self.rules.get(&id),
            Some(Placement::WallLight | Placement::StandingLight)
        ) || (self.brush(id).group == "Lights" && !self.brush(id).name.ends_with("Out"))
    }
    fn apply(&mut self, project: &Project, c: &mut Canvas) {
        c.mapping = None;
        self.pixels.clone_from(&self.original);
        for a in &project.art {
            let uv = self.uv(a.brush, a.frame);
            let img = RgbaImage::from_raw(uv.w as u32, uv.h as u32, a.pixels.clone()).unwrap();
            image::imageops::replace(&mut self.pixels, &img, uv.x as i64, uv.y as i64);
        }
        c.uploads.push((0, 0, self.pixels.clone()));
    }
}

#[derive(Clone, Copy, Default)]
struct Plan {
    area: Rect,
    center: [f32; 2],
    tile: f32,
}
impl Plan {
    fn xy(self, x: f32, y: f32) -> [f32; 2] {
        [
            self.area.cx() + (x - self.center[0]) * self.tile,
            self.area.cy() + (y - self.center[1]) * self.tile,
        ]
    }
    fn at(self, [x, y]: [f32; 2]) -> Point {
        [
            ((x - self.area.cx()) / self.tile + self.center[0]).round() as i32,
            ((y - self.area.cy()) / self.tile + self.center[1]).round() as i32,
        ]
    }
}
#[derive(Clone)]
struct Snapshot {
    project: Project,
    map: usize,
    level: Level,
    revision: u64,
}
#[derive(Clone, Copy)]
enum Drag {
    Sculpt(Option<Point>, f32, Shape),
    TerrainSetting(Rect, Adjust),
    Build(Build, Point),
    Walk(f32, f32),
    Stroke(Point),
    Room(Point),
    Map(Rect, MapAction),
    Slider(Rect, bool),
    Grade(Rect, Option<usize>),
    Output(Rect, style_editor::OutputField),
    Control(Rect, styles::Control),
    Compare,
    Pan,
    Turn([f32; 2], Rect, bool),
    Player,
    Palette,
}
pub struct Editor {
    desktop_bar: bool,
    #[cfg(feature = "desktop")]
    menu: Option<usize>,
    #[cfg(feature = "desktop")]
    updates: Option<updates::Updates>,
    canvas: Canvas,
    lib: Library,
    state: Snapshot,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    before: Option<Snapshot>,
    serial: u64,
    saved: u64,
    mode: Mode,
    preview: styles::StyleId,
    draft: Option<StyleDraft>,
    playing: Option<Session>,
    floor_panel: bool,
    sculpt: Sculpt,
    paint_radius: i32,
    direction: u8,
    map_panel: bool,
    map_name: Option<String>,
    previous: Option<Scene>,
    entry: Option<Entry>,
    held: BTreeSet<String>,
    camera: Camera,
    opened: Doors,
    tool: Tool,
    brush: BrushId,
    selected: Option<Point>,
    frame: usize,
    clip: usize,
    clip_start: f32,
    animate: bool,
    light: Light,
    plan: Plan,
    center: [f32; 2],
    extent: [i32; 4],
    zoom: f32,
    palette: Rect,
    scroll: f32,
    limit: f32,
    query: String,
    search: bool,
    light_panel: bool,
    art_panel: bool,
    first_map: usize,
    hits: Vec<Hit>,
    mouse: [f32; 2],
    drag: Option<Drag>,
    hover: Instant,
    start: Instant,
    last: Instant,
    notice: Option<(Instant, String)>,
}
impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}
impl Editor {
    pub fn new() -> Self {
        let mut canvas = Canvas::new();
        let lib = Library::new();
        canvas.uploads.push((0, 0, lib.pixels.clone()));
        let now = Instant::now();
        let project = Project::starter();
        let camera = project.maps[0].start_camera();
        let extent = project.maps[0].bounds();
        let [l, t, r, b] = extent;
        Self {
            desktop_bar: false,
            #[cfg(feature = "desktop")]
            menu: None,
            #[cfg(feature = "desktop")]
            updates: None,
            canvas,
            lib,
            state: Snapshot {
                project,
                map: 0,
                level: 0,
                revision: 0,
            },
            undo: vec![],
            redo: vec![],
            before: None,
            serial: 0,
            saved: 0,
            mode: Mode::Plan,
            preview: 0,
            draft: None,
            playing: None,
            camera,
            held: BTreeSet::new(),
            opened: BTreeSet::new(),
            previous: None,
            entry: None,
            floor_panel: false,
            sculpt: Sculpt::default(),
            paint_radius: 1,
            direction: 0,
            map_panel: false,
            map_name: None,
            tool: Tool::Select,
            brush: TORCH,
            selected: None,
            frame: 0,
            clip: 0,
            clip_start: 0.,
            animate: true,
            light: Light::default(),
            plan: Plan::default(),
            center: [(l + r) as f32 / 2., (t + b) as f32 / 2.],
            extent,
            zoom: 1.,
            palette: Rect::default(),
            scroll: 0.,
            limit: 0.,
            query: String::new(),
            search: false,
            light_panel: true,
            art_panel: true,
            first_map: 0,
            hits: vec![],
            mouse: [-1., -1.],
            drag: None,
            hover: now,
            start: now,
            last: now,
            notice: None,
        }
    }
    fn map(&self) -> &Map {
        &self.state.project.maps[self.state.map]
    }
    fn map_mut(&mut self) -> &mut Map {
        &mut self.state.project.maps[self.state.map]
    }
    pub fn dirty(&self) -> bool {
        self.saved != self.state.revision
    }
    pub fn saved(&mut self) {
        self.saved = self.state.revision;
        self.message("Project saved")
    }
    pub fn message(&mut self, s: impl Into<String>) {
        self.notice = Some((Instant::now(), s.into()))
    }
    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(&self.state.project).unwrap()
    }
    pub fn load(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut project: Project = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let valid =
            |id| self.lib.indices.contains_key(&id) && self.lib.brush(id).sheet != "interface";
        if !project.styles.valid(valid) {
            return Err("Invalid project style".into());
        }
        let mut ids = BTreeSet::new();
        if project.maps.is_empty()
            || project.clock.minute >= 1440
            || project.maps.iter().any(|m| {
                m.id == 0
                    || !ids.insert(m.id)
                    || !m.arrival.valid()
                    || !m.visual.entry.valid()
                    || m.visual
                        .style
                        .is_some_and(|id| !project.styles.contains(id))
                    || !m.has_level(m.arrival.level)
                    || !m.clearance_ok()
                    || m.storeys
                        .keys()
                        .any(|l| *l == 0 || l.unsigned_abs() > LIMIT as u16)
                    || m.layers()
                        .flat_map(|(_, cells)| cells.iter())
                        .any(|(p, c)| {
                            !c.surface.valid()
                                || p.iter().any(|v| v.unsigned_abs() > 100000)
                                || c.gate.is_some_and(|g| {
                                    g.map == m.id
                                        || project.index(g.map).is_none()
                                        || g.arrival.is_some_and(|a| {
                                            !a.valid()
                                                || !project.maps[project.index(g.map).unwrap()]
                                                    .has_level(a.level)
                                        })
                                        || !c
                                            .object
                                            .is_some_and(|id| valid(id) && self.lib.is_door(id))
                                })
                                || !valid(c.floor)
                                || c.wall.is_some_and(|i| !valid(i))
                                || c.object.is_some_and(|i| !valid(i))
                                || c.light.is_some_and(|l| {
                                    l.tint >= TINTS.len()
                                        || !(1.0..=10.).contains(&l.radius)
                                        || !(0.0..=2.).contains(&l.intensity)
                                })
                        })
            })
        {
            return Err("Invalid map or brush".into());
        }
        for a in &mut project.art {
            if !valid(a.brush) || a.frame >= self.lib.brush(a.brush).frames.len() {
                return Err("Unknown artwork".into());
            }
            let uv = self.lib.uv(a.brush, a.frame);
            if a.pixels.len() != (uv.w * uv.h) as usize * 4 {
                // Old projects store raw RGBA without dimensions. Accept only
                // the exact old frame size and promote it once, on load.
                let old = self.lib.source_uv(a.brush, a.frame);
                if a.pixels.len() != (old.w * old.h) as usize * 4 {
                    return Err("Invalid artwork dimensions".into());
                }
                let img =
                    RgbaImage::from_raw(old.w as u32, old.h as u32, std::mem::take(&mut a.pixels))
                        .unwrap();
                a.pixels = image::imageops::resize(
                    &img,
                    uv.w as u32,
                    uv.h as u32,
                    image::imageops::FilterType::Nearest,
                )
                .into_raw();
            }
        }
        self.clear_keys();
        self.playing = None;
        self.map_panel = false;
        self.close_floors();
        self.map_name = None;
        self.previous = None;
        self.mode = Mode::Plan;
        self.preview = project.styles.active;
        self.draft = None;
        self.first_map = 0;
        self.drag = None;
        self.state = Snapshot {
            map: 0,
            level: 0,
            project,
            revision: 0,
        };
        self.saved = 0;
        self.undo.clear();
        self.redo.clear();
        self.before = None;
        self.lib.apply(&self.state.project, &mut self.canvas);
        self.switch_map(0);
        Ok(())
    }
    pub fn new_project(&mut self) {
        let mut fresh = Self::new();
        fresh.desktop_bar = self.desktop_bar;
        #[cfg(feature = "desktop")]
        {
            fresh.updates = self.updates.take();
        }
        *self = fresh;
    }
    fn preview_frame(&self, time: f32) -> usize {
        if !self.animate {
            return self.frame;
        }
        let t = time - self.clip_start;
        if self.brush == SKELETON {
            CLIPS[self.clip].at(t)
        } else {
            self.lib
                .animation_frame(self.brush, t)
                .unwrap_or(self.frame)
        }
    }
    pub fn copy(&mut self) -> RgbaImage {
        // Freeze the frame last drawn in Artwork so Paste targets the same pose.
        self.animate = false;
        let r = self.lib.uv(self.brush, self.frame);
        image::imageops::crop_imm(
            &self.lib.pixels,
            r.x as u32,
            r.y as u32,
            r.w as u32,
            r.h as u32,
        )
        .to_image()
    }
    pub fn paste(&mut self, img: RgbaImage) {
        if self.playing.is_some() {
            return;
        }
        let uv = self.lib.uv(self.brush, self.frame);
        if img.dimensions() != (uv.w as u32, uv.h as u32) {
            self.message(format!("Paste a {} × {} image", uv.w, uv.h));
            return;
        }
        self.animate = false;
        self.begin();
        let art = &mut self.state.project.art;
        art.retain(|a| a.brush != self.brush || a.frame != self.frame);
        art.push(Replacement {
            brush: self.brush,
            frame: self.frame,
            pixels: img.into_raw(),
        });
        self.lib.apply(&self.state.project, &mut self.canvas);
        self.commit();
        self.message("Artwork updated");
    }
    fn begin(&mut self) {
        self.state.level = self.camera.level;
        self.before.get_or_insert_with(|| self.state.clone());
    }
    fn commit(&mut self) {
        if let Some(old) = self.before.take()
            && old.project != self.state.project
        {
            if !self.map().clearance_ok() {
                self.state = old;
                self.camera.level = self.state.level;
                self.message("Too little headroom between floors");
                return;
            }
            self.state.level = self.camera.level;
            self.undo.push(old);
            if self.undo.len() > 64 {
                self.undo.remove(0);
            }
            self.redo.clear();
            self.serial += 1;
            self.state.revision = self.serial;
            self.relocate();
        }
    }
    pub fn history(&mut self, redo: bool) {
        if self.playing.is_some() {
            return;
        }
        self.clear_entry();
        self.previous = None;
        self.map_name = None;
        self.release();
        self.draft = None;
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(state) = from.pop() {
            let change = state.map != self.state.map;
            if state.project.art != self.state.project.art {
                self.lib.apply(&state.project, &mut self.canvas);
            }
            to.push(std::mem::replace(&mut self.state, state));
            self.preview = self.resolved();
            if change {
                let level = self.state.level;
                self.switch_map(self.state.map);
                self.state.level = level;
            }
            if self.camera.level != self.state.level {
                self.camera.level = self.state.level;
                self.selected = None;
            } else if let Some(p) = self.selected {
                let pose = (self.brush, self.frame, self.clip, self.animate);
                self.select(p);
                if self.brush == pose.0 {
                    (self.frame, self.clip, self.animate) = (pose.1, pose.2, pose.3);
                }
            }
            self.relocate();
        }
    }
    fn switch_map(&mut self, i: usize) {
        self.clear_entry();
        self.state.map = i;
        if matches!(self.tool, Tool::Sculpt(_)) {
            self.tool = Tool::Select;
        }
        self.preview = self.resolved();
        self.selected = None;
        self.opened.clear();
        self.fit();
        self.camera = self.map().start_camera();
        self.state.level = self.camera.level;
        self.relocate();
        self.first_map = self.first_map.min(i).max(i.saturating_sub(2));
    }
    fn relocate(&mut self) {
        if self.passable(self.camera.point()) {
            return;
        }
        let [cx, cy] = self.camera.point();
        if let Some(&[x, y]) = self
            .cells()
            .keys()
            .filter(|p| self.passable(**p))
            .min_by_key(|[x, y]| (x - cx).abs() + (y - cy).abs())
        {
            self.camera.x = x as f32;
            self.camera.y = y as f32;
        }
    }
    fn fit(&mut self) {
        self.extent = self.map().bounds();
        let [l, t, r, b] = self.extent;
        self.center = [(l + r) as f32 / 2., (t + b) as f32 / 2.];
        self.zoom = 1.;
    }
    fn choose(&mut self, id: BrushId) {
        self.brush = id;
        self.selected = None;
        self.frame = 0;
        self.clip = 0;
        self.clip_start = 0.;
        self.animate = true;
        self.light = Light::default();
    }
    fn select(&mut self, p: Point) {
        self.selected = None;
        if let Some(c) = self.cells().get(&p).copied() {
            self.choose(c.top());
            self.selected = Some(p);
            self.light = c.light.unwrap_or_default();
        }
    }
    fn paint(&mut self, p: Point) {
        let id = self.brush;
        let mut c = self.cells().get(&p).copied().unwrap_or_default();
        if self.tool == Tool::Erase {
            if c.object.take().is_some() {
                c.light = None;
            } else if c.wall.take().is_none() {
                self.cells_mut().remove(&p);
                self.opened.remove(&(self.camera.level, p));
                return;
            }
        } else if matches!(self.lib.rules.get(&id), Some(Placement::Wall)) {
            c.wall = Some(id);
            c.object = None;
            c.light = None;
        } else if self.lib.ground_brush(id) {
            c.floor = id;
            c.painted_floor = self.map().visual.outdoors && self.camera.level == 0;
            c.wall = None;
        } else {
            c.object = Some(id);
            c.light = self.lib.is_light(id).then_some(self.light);
            if self.lib.is_door(id) {
                c.wall = None;
            }
        }
        if !c.object.is_some_and(|id| self.lib.is_door(id)) {
            c.gate = None;
        }
        self.cells_mut().insert(p, c);
        self.opened.remove(&(self.camera.level, p));
    }
    fn edit_light(&mut self) {
        if let Some(p) = self.selected {
            let light = self.light;
            if let Some(c) = self.cells_mut().get_mut(&p) {
                c.light = Some(light);
            }
        }
    }
    fn slide(&mut self, r: Rect, radius: bool) {
        let v = ((self.mouse[0] - r.x) / r.w).clamp(0., 1.);
        if radius {
            self.light.radius = (v * 90.).round() / 10. + 1.;
        } else {
            self.light.intensity = (v * 200.).round() / 100.;
        }
        self.edit_light();
    }
    fn hit(&self) -> Option<&Hit> {
        self.hits.iter().rev().find(|h| h.rect.has(self.mouse))
    }
    pub fn searching(&self) -> bool {
        self.search || self.renaming() || self.finding_palette()
    }
    pub fn type_query(&mut self, s: &str) {
        if s == "\u{8}" {
            self.query.pop();
        } else {
            self.query.extend(
                s.chars()
                    .filter(|c| !c.is_control())
                    .take(40usize.saturating_sub(self.query.len())),
            );
        }
        self.scroll = 0.;
    }
    fn scroll_palette(&mut self, dy: f32) {
        self.scroll = (self.scroll - dy).clamp(0., self.limit);
    }
    fn over_plan(&self) -> bool {
        self.playing.is_none()
            && self.mode != Mode::Three
            && self.drag.is_none()
            && self.hit().is_some_and(|h| h.action == Action::Plan)
    }
    /// Deltas in canvas units. Physical wheels and modified scroll zoom,
    /// precise two-axis scrolling moves the plan with the fingers.
    pub fn scroll(&mut self, delta: [f32; 2], zoom: bool) {
        #[cfg(feature = "desktop")]
        if self.menu.is_some() || self.update_open() {
            return;
        }
        if self.playing.is_some() || self.drag.is_some() {
            return;
        }
        if self.palette.has(self.mouse) {
            self.scroll_palette(delta[1]);
        } else if zoom {
            self.magnify((delta[1] * 0.003).exp());
        } else if self.over_plan() {
            self.pan_plan(delta);
        }
    }
    fn pan_plan(&mut self, [dx, dy]: [f32; 2]) {
        self.center[0] -= dx / self.plan.tile;
        self.center[1] -= dy / self.plan.tile;
        self.plan.center = self.center;
    }
    pub fn magnify(&mut self, factor: f32) {
        if !self.over_plan() || !factor.is_finite() || factor <= 0. {
            return;
        }
        let zoom = (self.zoom * factor).clamp(0.35, 4.);
        if zoom == self.zoom {
            return;
        }
        // Preserve the fractional world point under the cursor. Multiple
        // gesture updates can arrive before the next frame is composed.
        let area = self.plan.area;
        let next = view::plan_for(self.extent, area, self.center, zoom);
        let shift = self.plan.tile.recip() - next.tile.recip();
        self.center[0] += (self.mouse[0] - area.cx()) * shift;
        self.center[1] += (self.mouse[1] - area.cy()) * shift;
        self.zoom = zoom;
        self.plan = Plan {
            center: self.center,
            ..next
        };
    }
    pub fn motion(&mut self, p: [f32; 2]) {
        let [x, y] = self.mouse;
        self.mouse = p;
        self.hover = Instant::now();
        #[cfg(feature = "desktop")]
        if self.menu.is_some()
            && let Some(Action::Menu(Some(i))) = self.hit().map(|h| h.action)
        {
            self.menu = Some(i);
        }
        let (dx, dy) = (p[0] - x, p[1] - y);
        match self.drag {
            Some(Drag::Sculpt(last, h, b)) => self.terrain_stroke(last, h, b),
            Some(Drag::TerrainSetting(r, a)) => self.terrain_slider(r, a),
            Some(Drag::Map(r, action)) => self.map_slide(r, action),
            Some(Drag::Output(r, field)) => self.adjust_output(r, field),
            Some(Drag::Control(r, control)) => self.adjust_style(r, control),
            Some(Drag::Grade(r, index)) => self.adjust_grade(r, index),
            Some(Drag::Slider(r, radius)) => self.slide(r, radius),
            Some(Drag::Pan) => self.pan_plan([dx, dy]),
            Some(Drag::Palette) => self.scroll_palette(dy),
            Some(Drag::Turn(start, r, turned)) => {
                self.drag = Some(Drag::Turn(
                    start,
                    r,
                    turned || (start[0] - p[0]).hypot(start[1] - p[1]) > 4.,
                ));
                self.camera.yaw += dx * 0.007;
                self.camera.pitch = (self.camera.pitch - dy * 0.005).clamp(-1., 1.);
            }
            Some(Drag::Player) if self.plan.area.has(p) => {
                let q = self.plan.at(p);
                if self.passable(q) {
                    self.camera.x = q[0] as f32;
                    self.camera.y = q[1] as f32;
                }
            }
            Some(Drag::Stroke(last)) if self.plan.area.has(p) => {
                let q = self.plan.at(p);
                let n = (last[0] - q[0]).abs().max((last[1] - q[1]).abs());
                for i in 1..=n {
                    self.paint(std::array::from_fn(|j| {
                        last[j] + ((q[j] - last[j]) as f32 * i as f32 / n as f32).round() as i32
                    }));
                }
                self.drag = Some(Drag::Stroke(q));
            }
            _ => (),
        }
    }
    pub fn release(&mut self) {
        let drag = self.drag.take();
        if let Some(Drag::Build(tool, start)) = drag
            && self.plan.area.has(self.mouse)
        {
            self.build_region(tool, start, self.plan.at(self.mouse));
        }
        if let Some(Drag::Room([x, y])) = drag
            && self.plan.area.has(self.mouse)
        {
            let [u, v] = self.plan.at(self.mouse);
            if (x - u).unsigned_abs() < 128 && (y - v).unsigned_abs() < 128 {
                self.begin();
                for i in x.min(u)..=x.max(u) {
                    for j in y.min(v)..=y.max(v) {
                        self.cells_mut().entry([i, j]).or_default().wall = None;
                    }
                }
            } else {
                self.message("Draw up to 128 × 128 cells at once");
            }
        }
        if let Some(Drag::Turn(_, r, false)) = drag
            && self.playing.is_none()
            && let Some(p) = self.pick_scene(r)
        {
            match self.tool {
                Tool::Room | Tool::Build(_) | Tool::Sculpt(_) => (),
                Tool::Select => self.select(p),
                Tool::Pick => {
                    self.select(p);
                    self.selected = None;
                    self.tool = Tool::Paint;
                }
                Tool::Paint | Tool::Erase => {
                    self.begin();
                    self.selected = None;
                    self.paint(p);
                }
            }
        }
        self.commit();
    }
    fn palette_hit_allowed(&self) -> bool {
        #[cfg(feature = "desktop")]
        if self.menu.is_some() || self.update_open() {
            return false;
        }
        true
    }
    pub fn press(&mut self, secondary: bool) -> Option<Command> {
        self.release();
        self.finish_name(true);
        self.search = false;
        let hit = self.hit()?.clone();
        self.activate(hit, secondary)
    }
    fn activate(&mut self, hit: Hit, secondary: bool) -> Option<Command> {
        // Opening Edit, then choosing Paste must keep the palette query active.
        #[cfg(feature = "desktop")]
        let navigating_menu = matches!(hit.action, Action::Menu(_) | Action::Shortcut(_, _));
        #[cfg(not(feature = "desktop"))]
        let navigating_menu = false;
        if let Some(d) = &mut self.draft
            && !navigating_menu
            && !matches!(
                hit.action,
                Action::Host(Command::Paste)
                    | Action::Inspect(
                        StyleAction::Lospec
                            | StyleAction::Find
                            | StyleAction::Result(_)
                            | StyleAction::Results(_)
                            | StyleAction::Back
                            | StyleAction::Cancel
                    )
            )
        {
            d.lospec = None;
        }
        if self.draft.is_some()
            && hit.action != Action::MapSettings(MapAction::Time)
            && matches!(
                hit.action,
                Action::Map(_)
                    | Action::MapSettings(_)
                    | Action::Add
                    | Action::Floor(_)
                    | Action::Terrain
            )
        {
            self.message("Apply or cancel the style first");
            return None;
        }
        #[cfg(feature = "desktop")]
        match hit.action {
            Action::Menu(_) | Action::Shortcut(_, _) | Action::Update(_) => self.clear_keys(),
            _ if self.update_open() || self.menu.is_some() => return None,
            _ => (),
        }
        if secondary && self.palette.has(self.mouse) && self.palette_hit_allowed() {
            self.drag = Some(Drag::Palette);
            return None;
        }
        if matches!(
            hit.action,
            Action::MapSettings(MapAction::Toggle) | Action::Inspect(StyleAction::Open)
        ) || hit.action == Action::Map(self.state.map)
        {
            self.close_floors();
        }
        match hit.action {
            #[cfg(feature = "desktop")]
            Action::Menu(group) => self.menu = group,
            #[cfg(feature = "desktop")]
            Action::Shortcut(key, shift) => return self.shortcut(key, shift),
            #[cfg(feature = "desktop")]
            Action::Update(action) => {
                self.menu = None;
                if action == UpdateAction::Check && self.draft.is_some() {
                    self.message("Apply or cancel the style first");
                } else if let Some(updates) = &mut self.updates {
                    updates.action(action);
                } else {
                    self.message("Updates are available in Windows and Linux releases");
                }
            }
            Action::Terrain => {
                if matches!(self.tool, Tool::Sculpt(_)) {
                    self.tool = Tool::Select;
                } else {
                    self.close_floors();
                    self.map_panel = false;
                    self.selected = None;
                    if self.mode == Mode::Three {
                        self.mode = Mode::Mixed;
                    }
                    self.tool = Tool::Sculpt(Shape::Raise);
                }
            }
            Action::TerrainSetting(a) => {
                self.terrain_slider(hit.rect, a);
                if a != Adjust::Contours {
                    self.drag = Some(Drag::TerrainSetting(hit.rect, a));
                }
            }
            Action::Floor(action) => {
                if matches!(self.tool, Tool::Sculpt(_)) {
                    self.tool = Tool::Select;
                }
                self.floor_action(action)
            }
            Action::Host(c) => return Some(c),
            Action::Mode(m) => {
                self.mode = m;
                if m == Mode::Three
                    && matches!(self.tool, Tool::Room | Tool::Build(_) | Tool::Sculpt(_))
                {
                    self.tool = Tool::Select;
                }
            }
            Action::Style(delta) => {
                if let Some(d) = &mut self.draft {
                    d.select(d.book.step(d.book.active, delta));
                } else {
                    self.preview = self.state.project.styles.step(self.preview, delta);
                }
            }
            Action::Inspect(action) => self.style_action(action, hit.rect),
            Action::Play => self.play(),
            Action::Tool(t) => self.tool = t,
            Action::Fit => self.fit(),
            Action::Zoom(f) => self.zoom = (self.zoom * f).clamp(0.35, 4.),
            Action::MapSettings(action) => self.map_action(action, hit.rect),
            Action::Map(i) if i == self.state.map => self.map_panel = !self.map_panel,
            Action::Map(i) => {
                self.previous = Some(self.scene_state());
                self.switch_map(i);
            }
            Action::Maps(n) => {
                self.first_map = self
                    .first_map
                    .saturating_add_signed(n as isize)
                    .min(self.state.project.maps.len().saturating_sub(3))
            }
            Action::Add => {
                self.begin();
                let i = self.state.project.maps.len();
                let mut map = Map::new(&format!("Map {}", i + 1));
                map.id = (1..)
                    .find(|&id| self.state.project.index(id).is_none())
                    .unwrap();
                self.previous = Some(self.scene_state());
                self.state.project.maps.push(map);
                self.switch_map(i);
                self.commit();
            }
            Action::Brush(id) => {
                self.choose(id);
                self.tool = if matches!(self.tool, Tool::Sculpt(_)) && self.lib.ground_brush(id) {
                    Tool::Sculpt(Shape::Tiles(id))
                } else {
                    Tool::Paint
                };
            }
            Action::Group(i) => {
                let g = &mut self.lib.groups[i];
                g.open = !g.open;
            }
            Action::More(i) => {
                let g = &mut self.lib.groups[i];
                g.all_visible = !g.all_visible;
                g.open = true;
            }
            Action::Search => {
                if self.mouse[0] > hit.rect.right() - 32. && !self.query.is_empty() {
                    self.query.clear();
                } else {
                    self.search = true;
                }
                self.scroll = 0.;
            }
            Action::Frame(i) => {
                self.frame = i;
                self.animate = false;
            }
            Action::Frames(n) => {
                self.frame = self
                    .frame
                    .saturating_add_signed(n as isize)
                    .min(self.lib.brush(self.brush).frames.len() - 1);
                self.animate = false;
            }
            Action::Clip(i) => {
                self.clip = i;
                self.frame = CLIPS[i].frames[0];
                self.clip_start = self.start.elapsed().as_secs_f32();
                self.animate = true;
            }
            Action::Cycle => {
                if !self.animate {
                    self.clip_start = self.start.elapsed().as_secs_f32();
                }
                self.animate = !self.animate;
            }
            Action::LightPanel => self.light_panel = !self.light_panel,
            Action::ArtPanel => self.art_panel = !self.art_panel,
            Action::Radius | Action::Intensity => {
                self.begin();
                let radius = hit.action == Action::Radius;
                self.slide(hit.rect, radius);
                self.drag = Some(Drag::Slider(hit.rect, radius));
            }
            Action::Tint | Action::Flicker => {
                self.begin();
                if hit.action == Action::Tint {
                    self.light.tint = (self.light.tint + 1) % TINTS.len();
                } else {
                    self.light.flicker = !self.light.flicker;
                }
                self.edit_light();
                self.commit();
            }
            Action::Interact => self.interact(),
            Action::Walk(f, s) => self.drag = Some(Drag::Walk(f, s)),
            Action::Look => self.drag = Some(Drag::Turn(self.mouse, hit.rect, secondary)),
            Action::Plan => {
                let p = self.plan.at(self.mouse);
                if secondary {
                    self.drag = Some(Drag::Pan);
                } else if let Tool::Sculpt(brush) = self.tool {
                    if self.camera.level == 0 && self.map().visual.outdoors {
                        self.begin();
                        let h = self.map().terrain.patch(p).at(0., 0.);
                        self.terrain_stroke(None, h, brush);
                    } else {
                        self.message("Sculpt outdoor ground only");
                    }
                } else if let Tool::Build(tool) = self.tool {
                    self.drag = Some(Drag::Build(tool, p));
                } else if self.tool == Tool::Room {
                    self.drag = Some(Drag::Room(p));
                    self.selected = None;
                } else if self.tool == Tool::Select && p == self.camera.point() {
                    self.drag = Some(Drag::Player);
                } else if self.tool == Tool::Select || self.tool == Tool::Pick {
                    self.select(p);
                    if self.tool == Tool::Pick {
                        self.selected = None;
                        self.tool = Tool::Paint;
                    }
                } else {
                    self.begin();
                    self.selected = None;
                    self.paint(p);
                    self.drag = Some(Drag::Stroke(p));
                }
            }
        }
        None
    }
    pub fn key(&mut self, key: &str) {
        #[cfg(feature = "desktop")]
        if self.menu.is_some() || self.update_open() {
            if key == "Escape" {
                self.menu = None;
                if let Some(u) = self.updates.as_mut().filter(|u| u.open) {
                    u.action(UpdateAction::Close);
                }
            }
            self.clear_keys();
            return;
        }
        if let Some(d) = &mut self.draft
            && let Some(search) = &mut d.lospec
            && self.playing.is_none()
        {
            match key {
                "Escape" => d.lospec = None,
                "Enter" => search.submit(),
                "Tab" | "Left" | "Right" | "Up" | "Down" | "left" | "right" => (),
                _ => search.edit(key),
            }
            return;
        }
        if self.renaming() {
            match key {
                "Escape" => self.finish_name(false),
                "Enter" | "Tab" => self.finish_name(true),
                "Left" | "Right" | "Up" | "Down" | "left" | "right" => (),
                _ => {
                    let name = self
                        .map_name
                        .as_mut()
                        .unwrap_or_else(|| self.draft.as_mut().unwrap().rename.as_mut().unwrap());
                    if key == "Backspace" {
                        name.pop();
                    } else {
                        name.extend(
                            key.chars()
                                .filter(|c| !c.is_control())
                                .take(32 - name.chars().count()),
                        );
                    }
                }
            }
            return;
        }
        if self.search {
            match key {
                "Escape" => {
                    self.query.clear();
                    self.scroll = 0.;
                    self.search = false;
                }
                "Enter" => self.search = false,
                "Left" | "Right" | "Up" | "Down" => (),
                "Backspace" => self.type_query("\u{8}"),
                _ => self.type_query(key),
            }
            return;
        }
        if key == "Escape" && self.playing.is_some() {
            self.play();
            return;
        }
        if self.walking()
            && let [digit @ b'1'..=b'5'] = *key.as_bytes()
            && let Some(&style) = Style::ALL.get(usize::from(digit - b'1'))
        {
            if self.previewing_draft()
                && let Some(d) = &mut self.draft
            {
                d.select(style as u32);
            } else {
                self.preview = style as u32;
            }
            return;
        }
        if self.walking() && self.walk_key(key) {
            return;
        }
        if self.playing.is_some() {
            return;
        }
        match key {
            "Tab" => {
                self.mode = if self.mode == Mode::Plan {
                    if matches!(self.tool, Tool::Room | Tool::Build(_) | Tool::Sculpt(_)) {
                        self.tool = Tool::Select;
                    }
                    Mode::Three
                } else {
                    Mode::Plan
                }
            }
            "Escape" if self.draft.is_some() => self.draft = None,
            "Escape" if self.floor_panel => self.close_floors(),
            "Escape" if self.map_panel => self.map_panel = false,
            "Escape" | "v" => self.tool = Tool::Select,
            "b" => self.tool = Tool::Paint,
            "r" if self.mode != Mode::Three => self.tool = Tool::Room,
            "i" => self.tool = Tool::Pick,
            "e" => self.tool = Tool::Erase,
            "/" => self.search = true,
            "f" => self.fit(),
            _ => (),
        }
    }
    pub fn walking(&self) -> bool {
        self.playing.is_some() || self.mode != Mode::Plan
    }
    pub fn render(
        &mut self,
        display: &mut Display,
        size: [u32; 2],
        scale: f32,
        movement: [f32; 3],
    ) {
        if size.contains(&0) {
            return;
        }
        self.compose(size, scale, movement);
        display.present(&mut self.canvas, size);
    }
    pub fn to_ui(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [x / self.canvas.scale, y / self.canvas.scale]
    }
}

#[cfg(test)]
mod tests;

#[cfg(all(target_vendor = "apple", not(feature = "desktop")))]
mod apple;
