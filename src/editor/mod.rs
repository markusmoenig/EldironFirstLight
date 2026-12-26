mod adventure;
mod playtest;
mod text_edit;
use playtest::{Launch, Origin, PlayMode};
mod art;
mod bridge;
mod building;
mod ceiling;
#[cfg(feature = "desktop")]
mod checkpoint;
mod construction;
mod creator;
mod direction;
mod house;
mod landscape;
mod opening;
#[cfg(feature = "desktop")]
mod room;
mod setup;
mod simulation;
use building::{Build, FloorAction};
use landscape::{Adjust, Sculpt, Shape};
mod activation;
mod colors;
mod draw;
mod encounter;
mod equipment;
mod events;
mod fixtures;
mod gpu;
mod graph;
mod keyboard;
mod library;
mod magic;
pub mod menu;
mod party;
mod provisions;
mod scripts;
#[cfg(feature = "desktop")]
mod updates;
#[cfg(feature = "desktop")]
use updates::UpdateAction;
mod lighting;
mod lospec;
mod materials;
mod style_editor;
mod styles;
mod travel;
use travel::{Entry, MapAction, Scene, Session};
mod ui;
mod view;
mod water;
mod world;
use super::{Brush, BrushId, Catalog, Placement};
#[cfg(test)]
use art::CLIPS;
use art::SKELETON;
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
    Blank,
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
    Create(creator::Edit),
    Setup(setup::Edit, i32),
    #[cfg(feature = "desktop")]
    Menu(Option<usize>),
    #[cfg(feature = "desktop")]
    Shortcut(char, bool),
    #[cfg(feature = "desktop")]
    Update(UpdateAction),
    Terrain,
    TerrainSetting(Adjust),
    Water(water::Edit),
    Number(Number),
    Floor(FloorAction),
    FloorIndicator,
    Host(Command),
    Mode(Mode),
    PreviewView(Perspective),
    Style(i32),
    Inspect(StyleAction),
    MapSettings(MapAction),
    Play,
    Launch(Option<Launch>),
    Start(PlayMode, Origin),
    Test(playtest::Edit),
    Tool(Tool),
    Zoom(f32),
    Fit,
    Map(usize),
    Add,
    Brush(BrushId),
    Group(usize),
    More(usize),
    Search,
    Direction(direction::Edit),
    Frame(usize),
    Cycle,
    Clip(usize),
    Radius,
    Intensity,
    Tint,
    Flicker,
    Plan,
    ResizePlan,
    Look,
    Walk(f32, f32),
    Interact,
    Cast,
    Behavior(i32),
    Event(events::Command),
    Game(adventure::Cmd),
    Book(library::Cmd),
    Graph(graph::Command),
    Rule(encounter::Field, i32),
    Frames(i32),
    Maps(i32),
    LightPanel,
    ArtPanel,
    ToggleBlocking,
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

const ART_WIDTH: u32 = 2176;
const ART_HEIGHT: u32 = art::CUSTOM_Y + 256;
const ATLAS_HEIGHT: u32 = direction::END + 1296;
struct Library {
    catalog: Catalog,
    indices: BTreeMap<BrushId, usize>,
    rules: BTreeMap<BrushId, Placement>,
    groups: Vec<Group>,
    spell_icons: BTreeMap<u32, Rect>,
    classic: bool,
    props: PropMode,
    meshes: BTreeMap<BrushId, view::props::Mesh>,
    sheets: BTreeMap<BrushId, direction::Sheet>,
    pixels: RgbaImage,
}
impl Library {
    fn new() -> Self {
        let mut catalog = Catalog::bundled().expect("Bundled catalog");
        art::add_icons(&mut catalog);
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
            if matches!(name, "Interface" | "Item icons" | "Spell icons")
                || groups.iter().any(|g: &Group| g.name == name)
            {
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
        let mut lib = Self {
            catalog,
            indices,
            rules: crate::placement_defaults().unwrap(),
            groups,
            spell_icons: Default::default(),
            sheets: Default::default(),
            pixels: art::atlas(false).clone(),
            classic: false,
            props: PropMode::default(),
            meshes: BTreeMap::new(),
        };
        lib.meshes = view::props::build(&lib);
        lib
    }
    fn ground_brush(&self, id: BrushId) -> bool {
        matches!(self.brush(id).group.as_str(), "Surfaces" | "Water") && !self.is_wall(id)
    }
    fn brush(&self, id: BrushId) -> &Brush {
        &self.catalog.entries[self.indices[&id]]
    }
    fn uv(&self, id: BrushId, frame: usize) -> Rect {
        art::frame(self.brush(id), frame, self.classic)
    }
    fn replacement_size(&self, a: &Replacement) -> Option<(u32, u32)> {
        [false, true]
            .into_iter()
            .map(|classic| {
                let r = art::frame(self.brush(a.brush), a.frame, classic);
                (r.w as u32, r.h as u32)
            })
            .find(|(w, h)| a.pixels.len() == (w * h * 4) as usize)
    }
    fn animation_frame(&self, id: BrushId, time: f32) -> Option<usize> {
        if !self.classic
            && let Some(idle) = self.clips(id).first()
        {
            return Some(idle.at(time));
        }
        let b = self.brush(id);
        b.frame_ms
            .map(|ms| (time * 1000.).round() as usize / ms as usize % b.frames.len())
    }
    fn animated(&self, id: BrushId, time: f32) -> Rect {
        self.uv(id, self.animation_frame(id, time).unwrap_or(0))
    }
    fn is_wall(&self, id: BrushId) -> bool {
        matches!(self.rules.get(&id), Some(Placement::Wall))
    }
    fn default_blocking(&self, id: BrushId) -> bool {
        matches!(id, 25..=27)
            || matches!(
                self.rules.get(&id),
                Some(Placement::SolidProp | Placement::Chest)
            )
    }
    fn blocks(&self, project: &Project, id: BrushId) -> bool {
        project
            .blocking
            .get(&id)
            .copied()
            .unwrap_or_else(|| self.default_blocking(id))
    }
    fn tile_blocked(&self, project: &Project, cell: &Cell) -> bool {
        self.blocks(project, cell.floor) || cell.object.is_some_and(|id| self.blocks(project, id))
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
        self.apply_set(project, c, project.classic);
    }
    fn apply_set(&mut self, project: &Project, c: &mut Canvas, classic: bool) {
        self.classic = classic;
        self.props = project.props;
        c.mapping = None;
        c.poses = Default::default();
        self.sheets.clone_from(&project.sheets);
        self.pixels.clone_from(art::atlas(classic));
        for a in &project.art {
            let uv = self.uv(a.brush, a.frame);
            let (w, h) = self.replacement_size(a).expect("Validated artwork");
            let mut img = RgbaImage::from_raw(w, h, a.pixels.clone()).unwrap();
            if (w, h) != (uv.w as u32, uv.h as u32) {
                img = image::imageops::resize(
                    &img,
                    uv.w as u32,
                    uv.h as u32,
                    image::imageops::FilterType::Nearest,
                );
            }
            image::imageops::replace(&mut self.pixels, &img, uv.x as i64, uv.y as i64);
        }
        self.meshes = view::props::build(self);
        self.spell_icons.clear();
        for (slot, (&id, bytes)) in project.rules.catalogs.icons.iter().enumerate() {
            let (x, y) = ((slot % 64) * 32, art::CUSTOM_Y as usize + (slot / 64) * 32);
            let side = if bytes.len() == 1024 { 16 } else { 32 };
            if let Some(img) = RgbaImage::from_raw(side, side, bytes.clone()) {
                image::imageops::replace(&mut self.pixels, &img, x as i64, y as i64);
                self.spell_icons
                    .insert(id, rect(x as f32, y as f32, side as f32, side as f32));
            }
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
    fn corner(self, [x, y]: [f32; 2]) -> Point {
        self.at([x + self.tile * 0.5, y + self.tile * 0.5])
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
    GraphNode(u32, [f32; 2], [i32; 2]),
    GraphWire(crate::rpg_rules::behavior::OutputPort),
    GraphPan,
    GraphAdd(u32),
    Definition,
    Move(Point),
    MoveMarker(Point),
    Sculpt(Option<Point>, f32, Shape),
    TerrainSetting(Rect, Adjust),
    Build(Build, Point),
    Structure(construction::PlanDrag),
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
    ResizePlan { start: [f32; 2], size: [f32; 2] },
    Turn([f32; 2], Rect, bool),
    Player,
    Palette,
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Number {
    Water,
    Pad,
    Height(Point),
    Coordinate(usize),
    LightRadius,
    LightIntensity,
    Control(styles::Control),
    Hex,
}
pub struct Editor {
    setup: setup::Setup,
    library_tabs: [Option<library::Book>; 3],
    book: Option<library::Book>,
    script_clip: Option<scripts::Script>,
    graph_clip: Option<(
        crate::rpg_rules::encounter::Trigger,
        crate::rpg_rules::encounter::EventGraph,
    )>,
    creator: Option<creator::Creator>,
    graph: Option<graph::Graph>,
    events: events::Events,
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
    launch: Option<Launch>,
    floor_panel: bool,
    floor_page: building::FloorPage,
    ceiling_brush: ceiling::Brush,
    materials: materials::Materials,
    water: Option<water::Draft>,
    site: construction::Options,
    site_preview: Option<construction::Preview>,
    sculpt: Sculpt,
    paint_radius: i32,
    direction: u8,
    map_panel: bool,
    map_page: travel::Page,
    landing_mark: Option<(u32, Arrival)>,
    map_name: Option<String>,
    number: Option<(Number, String)>,
    corner: Option<Point>,
    rule_text: Option<(encounter::Field, String)>,
    cursor: text_edit::Cursor,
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
    turn: direction::Inspector,
    clip_start: f32,
    animate: bool,
    light: Light,
    plan: Plan,
    inset_size: Option<[f32; 2]>,
    center: [f32; 2],
    extent: [i32; 4],
    zoom: f32,
    preview_view: Option<Perspective>,
    view_zoom: f32,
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
    notice: Option<(Instant, adventure::Dialogue)>,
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
            launch: None,
            camera,
            held: BTreeSet::new(),
            opened: BTreeSet::new(),
            previous: None,
            entry: None,
            floor_panel: false,
            floor_page: building::FloorPage::Tools,
            ceiling_brush: Default::default(),
            materials: Default::default(),
            water: None,
            site: Default::default(),
            site_preview: None,
            sculpt: Sculpt::default(),
            paint_radius: 1,
            direction: 0,
            map_panel: false,
            map_page: travel::Page::Main,
            landing_mark: None,
            map_name: None,
            number: None,
            corner: None,
            rule_text: None,
            cursor: Default::default(),
            setup: Default::default(),
            library_tabs: [None; 3],
            book: None,
            script_clip: None,
            graph_clip: None,
            creator: None,
            graph: None,
            events: events::Events::default(),
            tool: Tool::Paint,
            brush: TORCH,
            selected: None,
            frame: 0,
            clip: 0,
            turn: Default::default(),
            clip_start: 0.,
            animate: true,
            light: Light::default(),
            plan: Plan::default(),
            inset_size: None,
            center: [(l + r) as f32 / 2., (t + b) as f32 / 2.],
            extent,
            zoom: 1.,
            preview_view: None,
            view_zoom: 1.,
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
        self.notice = Some((
            Instant::now(),
            adventure::Dialogue {
                speaker: None,
                text: s.into(),
            },
        ))
    }
    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(
            self.playing
                .as_ref()
                .map_or(&self.state.project, |s| &s.original),
        )
        .unwrap()
    }
    fn validate_project(&self, project: &mut Project, runtime: bool) -> Result<(), String> {
        let valid =
            |id| self.lib.indices.contains_key(&id) && self.lib.brush(id).sheet != "interface";
        if project
            .blocking
            .keys()
            .any(|&id| !valid(id) || self.lib.is_door(id) || self.lib.is_wall(id))
        {
            return Err("Invalid blocking tile".into());
        }
        if !project.styles.valid(valid) {
            return Err("Invalid project style".into());
        }
        let rules = &project.rules;
        let invalid_art = rules.items.values().any(|i| {
            !valid(i.icon)
                || self.lib.is_door(i.icon)
                || [i.goods.lit, i.goods.spent]
                    .into_iter()
                    .chain(i.goods.appearances.values().copied())
                    .any(|v| v != 0 && !valid(v))
        });
        let invalid_location = rules.catalogs.locations.values().any(|l| {
            !project
                .index(l.map)
                .is_some_and(|idx| project.maps[idx].has_level(l.level))
                || l.point.iter().any(|i| i.unsigned_abs() > 100000)
        });
        let invalid_travel=rules.behaviors.values().flat_map(|e|e.steps()).any(|s|{
            use crate::rpg_rules::encounter::{Step,Kind};
            matches!(s,Step::Op(op) if op.kind==Kind::Travel&&project.index(op.value as u32).is_none())
        });
        if rules.catalogs.summon.iter().any(|(spell, actor)| {
            !rules.actors.contains_key(actor) || !rules.spells.contains_key(spell)
        }) || rules.catalogs.icons.len() > 512
            || rules.catalogs.icons.iter().any(|(id, data)| {
                !rules.spells.contains_key(id) || !matches!(data.len(), 1024 | 4096)
            })
            || !rules.valid()
            || !project.scripts.valid(rules)
            || project.next_placement == 0
            || invalid_art
            || invalid_location
            || invalid_travel
            || rules.actors.values().any(|a| !valid(a.icon))
            || rules.spells.values().any(|a| !valid(a.icon))
        {
            return Err("Invalid actor, spell or behavior".into());
        }
        let mut placements = BTreeSet::new();
        let mut ids = BTreeSet::new();
        if project.maps.is_empty()
            || project.clock.minute >= 1440
            || project.maps.iter().any(|m| {
                m.id == 0
                    || !ids.insert(m.id)
                    || !m.arrival.valid()
                    || !(7..=32).contains(&m.ceiling.height)
                    || !m.ceiling.finish.valid(valid)
                    || !m.visual.entry.valid()
                    || m.visual
                        .style
                        .is_some_and(|id| !project.styles.contains(id))
                    || !m.has_level(m.arrival.level)
                    || !m.clearance_ok()
                    || !m.valid_openings(valid)
                    || !m.valid_sections(valid)
                    || !m.valid_bridges(valid)
                    || m.storeys
                        .keys()
                        .any(|l| *l == 0 || l.unsigned_abs() > LIMIT as u16)
                    || m.layers()
                        .flat_map(|(_, cells)| cells.iter())
                        .any(|(p, c)| {
                            [c.tile, c.ground].into_iter().flatten().any(|b| {
                                b.placement == 0
                                    || b.placement >= project.next_placement
                                    || !placements.insert(b.placement)
                                    || !project
                                        .rules
                                        .behaviors
                                        .get(&b.behavior)
                                        .is_some_and(|e| encounter::accepts(e, false))
                            }) || c.loose.is_some_and(|l| {
                                !runtime || !project.rules.items.contains_key(&l.item)
                            }) || (!runtime && c.field.is_some())
                                || (c.fixture.seed != 0
                                    && !project.rules.items.contains_key(&c.fixture.seed))
                                || (c.fixture.key != 0
                                    && !project.rules.items.contains_key(&c.fixture.key))
                                || (c.fixture.art != 0 && !valid(c.fixture.art))
                                || !c.surface.valid()
                                || c.ceiling.is_some_and(|finish| !finish.valid(valid))
                                || c.heading > 7
                                || !c.facade.valid()
                                || !c.facade.tiles.valid(valid)
                                || c.edges.iter().any(|edge| !edge.valid(valid))
                                || c.binding.is_some_and(|b| {
                                    b.placement == 0
                                        || b.placement >= project.next_placement
                                        || !placements.insert(b.placement)
                                        || c.gate.is_some()
                                        || !c.object.is_some_and(|brush| {
                                            valid(brush)
                                                && project
                                                    .rules
                                                    .behaviors
                                                    .get(&b.behavior)
                                                    .is_some_and(|event| {
                                                        encounter::accepts(
                                                            event,
                                                            self.lib.is_door(brush),
                                                        )
                                                    })
                                        })
                                })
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
        for map in &mut project.maps {
            map.refill()?;
        }
        for map in &project.maps {
            map.check_landings(project)?;
        }
        for (&id, s) in &project.sheets {
            if !valid(id)
                || !direction::actor(self.lib.brush(id))
                || !matches!(s.views, 1 | 4 | 8)
                || s.grips.iter().any(|(&k, pair)| {
                    k / 8 >= self.lib.brush(id).frames.len()
                        || pair.iter().any(|g| {
                            !(0..32).contains(&g.pixel.0)
                                || !(0..64).contains(&g.pixel.1)
                                || !(-180..=180).contains(&g.degrees)
                        })
                })
                || s.rows.iter().any(|(&d, row)| {
                    !(1..=7).contains(&d)
                        || row.iter().any(|(&n, p)| {
                            n >= self.lib.brush(id).frames.len() || !matches!(p.len(), 1024 | 8192)
                        })
                })
            {
                return Err("Invalid directional artwork".into());
            }
        }
        for a in &mut project.art {
            if !valid(a.brush) || a.frame >= self.lib.brush(a.brush).frames.len() {
                return Err("Unknown artwork".into());
            }
            if self.lib.replacement_size(a).is_none() {
                return Err("Invalid artwork dimensions".into());
            }
        }
        Ok(())
    }
    pub fn load(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut project: Project = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        self.validate_project(&mut project, false)?;
        self.graph_clip = None;
        self.water = None;
        self.script_clip = None;
        self.landing_mark = None;
        self.clear_keys();
        self.playing = None;
        self.launch = None;
        self.setup = Default::default();
        self.library_tabs = [None; 3];
        self.materials = Default::default();
        self.book = None;
        self.creator = None;
        self.graph = None;
        self.map_panel = false;
        self.close_floors();
        self.map_name = None;
        self.rule_text = None;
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
    pub fn new_blank_project(&mut self) {
        self.new_project();
        let mut map = Map::new("Map 1");
        map.id = 1;
        self.state.project.maps = vec![map];
        self.state.project.rules = encounter::blank_rules();
        self.state.project.styles = Default::default();
        self.state.project.next_placement = 1;
        self.switch_map(0);
        self.tool = Tool::Room;
    }
    fn sync_art(&mut self) {
        let (classic, props) = self
            .draft
            .as_ref()
            .filter(|_| !matches!(self.drag, Some(Drag::Compare)))
            .map_or(
                (self.state.project.classic, self.state.project.props),
                |d| (d.classic, d.props),
            );
        if self.lib.classic != classic {
            self.lib
                .apply_set(&self.state.project, &mut self.canvas, classic);
        }
        self.lib.props = props;
    }
    fn preview_frame(&self, time: f32) -> usize {
        if !self.animate {
            return self.frame;
        }
        let t = time - self.clip_start;
        if let Some(clip) = self.lib.clips(self.brush).get(self.clip) {
            clip.at(t)
        } else {
            self.lib
                .animation_frame(self.brush, t)
                .unwrap_or(self.frame)
        }
    }
    fn artwork_target(&self) -> (BrushId, usize) {
        if let Some(b) = self.book.filter(|b| b.id != 0) {
            (b.tab.entry(&self.state.project.rules, b.id).1, 0)
        } else if let Some(id) = self.current_material() {
            (id, 0)
        } else {
            (self.brush, self.frame)
        }
    }
    pub fn copy(&mut self) -> RgbaImage {
        // Freeze the frame last drawn in Artwork so Paste targets the same pose.
        self.animate = false;
        let (brush, frame) = self.artwork_target();
        if let Some(img) = self.copy_pose(brush, frame) {
            return img;
        }
        let r = self
            .book
            .filter(|b| b.tab == library::Tab::Spells)
            .and_then(|b| self.lib.spell_icons.get(&b.id).copied())
            .unwrap_or_else(|| self.lib.uv(brush, frame));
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
        if self.creator.is_some() {
            return;
        }
        if self.playing.is_some() {
            return;
        }
        let (brush, frame) = self.artwork_target();
        if let Some(book) = self
            .book
            .filter(|b| b.tab == library::Tab::Spells && b.id != 0)
        {
            if !matches!(img.dimensions(), (16, 16) | (32, 32)) {
                self.message("Paste a 16 × 16 or 32 × 32 spell icon");
                return;
            }
            let icons = &self.state.project.rules.catalogs.icons;
            if icons.len() >= 512 && !icons.contains_key(&book.id) {
                self.message("Spell icon atlas is full");
                return;
            }
            self.begin();
            self.state
                .project
                .rules
                .catalogs
                .icons
                .insert(book.id, img.into_raw());
            self.lib.apply(&self.state.project, &mut self.canvas);
            self.commit();
            self.message("Spell icon updated");
            return;
        }
        if self.paste_pose(brush, frame, &img) {
            return;
        }
        let uv = self.lib.uv(brush, frame);
        if img.dimensions() != (uv.w as u32, uv.h as u32) {
            self.message(format!("Paste a {} × {} image", uv.w, uv.h));
            return;
        }
        self.animate = false;
        self.begin();
        let art = &mut self.state.project.art;
        art.retain(|a| a.brush != brush || a.frame != frame);
        art.push(Replacement {
            brush,
            frame,
            pixels: img.into_raw(),
        });
        self.lib.apply(&self.state.project, &mut self.canvas);
        self.commit();
        if self.current_material().is_some() {
            self.message(format!("Updated tile #{brush} throughout this project"));
        } else {
            self.message("Artwork updated");
        }
    }
    fn begin(&mut self) {
        self.state.level = self.camera.level;
        self.before.get_or_insert_with(|| self.state.clone());
    }
    fn commit(&mut self) {
        if let Some(old) = self.before.take()
            && old.project != self.state.project
        {
            if !self.map().valid_sections(|_| true) {
                self.state = old;
                self.camera.level = self.state.level;
                self.message("Detach the roof before cutting the foundation");
                return;
            }
            if !self.map().valid_bridges(|_| true) {
                self.state = old;
                self.camera.level = self.state.level;
                self.message("Edit the deck and banks in Build → Bridges");
                return;
            }
            if !self.map().clearance_ok() {
                self.state = old;
                self.camera.level = self.state.level;
                self.message("Too little headroom between floors");
                return;
            }
            if let Err(reason) = self.map_mut().refill().and_then(|_| {
                self.state
                    .project
                    .maps
                    .iter()
                    .try_for_each(|m| m.check_landings(&self.state.project))
            }) {
                self.state = old;
                self.camera.level = self.state.level;
                self.message(reason);
                return;
            }
            self.water = None;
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
        self.water = None;
        if let Some(c) = &mut self.creator {
            self.rule_text = None;
            c.history(redo);
            return;
        }
        if let Some(g) = &mut self.graph {
            self.rule_text = None;
            g.undo(redo);
            return;
        }
        if self.playing.is_some() {
            return;
        }
        self.clear_entry();
        self.previous = None;
        self.map_name = None;
        self.number = None;
        self.rule_text = None;
        self.release();
        self.draft = None;
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(state) = from.pop() {
            let change = state.project.maps[state.map].cells.is_empty()
                != self.state.project.maps[self.state.map].cells.is_empty()
                || state.map != self.state.map
                || state.project.maps[state.map].id != self.state.project.maps[self.state.map].id;
            self.previous = None;
            if change
                || !matches!(
                    self.map_page,
                    travel::Page::Ceilings | travel::Page::Perspective
                )
            {
                self.map_page = travel::Page::Main;
            }
            self.landing_mark = None;
            if state.project.classic != self.lib.classic
                || state.project.sheets != self.state.project.sheets
                || state.project.art != self.state.project.art
                || state.project.rules.catalogs.icons != self.state.project.rules.catalogs.icons
            {
                self.lib.apply(&state.project, &mut self.canvas);
            }
            self.lib.props = state.project.props;
            to.push(std::mem::replace(&mut self.state, state));
            if let Some(b) = &mut self.book {
                let old = b.id;
                b.sync(&self.state.project.rules);
                if old != b.id {
                    self.tool = Tool::Select;
                }
            }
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
                let pose = (self.brush, self.frame, self.clip, self.animate, self.turn);
                let art_panel = self.art_panel;
                let events = std::mem::take(&mut self.events);
                self.select(p);
                if self.brush == pose.0 {
                    self.art_panel = art_panel;
                    self.turn = pose.4;
                    self.events = events;
                    self.events.picker = false;
                    self.events.append = None;
                    (self.frame, self.clip, self.animate) = (pose.1, pose.2, pose.3);
                }
            }
            self.relocate();
        }
    }
    fn switch_map(&mut self, i: usize) {
        self.water = None;
        self.clear_entry();
        self.state.map = i;
        self.site_preview = None;
        self.site = Default::default();
        self.ceiling_brush = ceiling::Brush::new(self.map());
        self.materials.clear_focus();
        self.corner = None;
        self.number = None;
        self.map_page = travel::Page::Main;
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
    fn set_tool(&mut self, tool: Tool) {
        self.water = None;
        if matches!(tool, Tool::Pick | Tool::Room)
            || self.book.is_some_and(|b| b.tab == library::Tab::Spells)
        {
            self.show_tiles();
        }
        self.close_floors();
        self.map_panel = false;
        if tool != Tool::Select {
            self.selected = None;
        }
        self.tool = tool;
    }
    fn choose(&mut self, id: BrushId) {
        self.art_panel = true;
        self.brush = id;
        self.turn = Default::default();
        self.selected = None;
        self.frame = 0;
        self.clip = 0;
        self.clip_start = 0.;
        self.animate = true;
        self.light = Light::default();
    }
    fn select(&mut self, p: Point) {
        if self.floor_panel && self.floor_page == building::FloorPage::Bridges {
            self.materials.clear_focus();
            self.selected = self.map().bridge_at(p).map(bridge::Bridge::anchor);
            if let Some(b) = self.map().bridge_at(p) {
                self.site.bridge = b.brush;
            }
            return;
        }
        let p = opening::anchor(self.cells(), p);
        self.events.reset();
        self.events.layer = events::Layer::Object;
        self.selected = None;
        if let Some(c) = self.cells().get(&p).copied() {
            self.choose(c.top());
            self.selected = Some(p);
            if c.object.is_none() {
                self.events.layer = if c.tile.is_none() && c.ground.is_some() {
                    events::Layer::Ground
                } else {
                    events::Layer::Tile
                };
                self.art_panel = false;
            }
            if c.object
                .is_some_and(|id| !self.lib.is_light(id) || c.binding.is_some())
                && c.gate.is_none()
            {
                self.art_panel = false;
            }
            self.light = c.light.unwrap_or_default();
        }
    }
    fn pick_tile(&mut self, p: Point) {
        let Some(cell) = self.cells().get(&p).copied() else {
            return;
        };
        if let Some(binding) = cell.binding
            && let Some(crate::rpg_rules::encounter::Owner::Item(id)) =
                self.state.project.rules.behaviors[&binding.behavior].owner
        {
            self.book_cmd(library::Cmd::Tab(library::Tab::Items));
            self.book_cmd(library::Cmd::Select(id));
            if let Some(book) = &mut self.book {
                let index = self
                    .state
                    .project
                    .rules
                    .items
                    .keys()
                    .take_while(|&&i| i != id)
                    .count();
                book.scroll = index as f32 * 54.;
            }
            return;
        }
        self.choose(cell.top());
        self.light = cell.light.unwrap_or_default();
        self.query.clear();
        self.search = false;
        self.reveal_brush();
        self.tool = Tool::Paint;
    }
    fn move_object(&mut self, from: Point, to: Point) {
        if !self.cells().get(&to).is_some_and(|c| {
            c.wall.is_none()
                && c.gate.is_none()
                && c.object.is_none()
                && c.wing.is_none()
                && !c.facade.entrance.frame()
        }) {
            self.message("Choose an empty floor tile");
            return;
        }
        self.begin();
        let src = self.cells_mut().get_mut(&from).unwrap();
        let object = (
            src.object.take(),
            src.binding.take(),
            src.light.take(),
            std::mem::take(&mut src.fixture),
            std::mem::replace(&mut src.heading, 4),
        );
        let dst = self.cells_mut().get_mut(&to).unwrap();
        (dst.object, dst.binding, dst.light, dst.fixture, dst.heading) = object;
        self.inspect_tile(to);
    }
    // Wall lights are drawn from a walkable cell. Choose the exposed face
    // nearest the viewer, without overwriting a chest, actor or doorway.
    fn torch_cell(&self, p: Point) -> Option<Point> {
        let cells = self.cells();
        let face = DIRECTIONS
            .iter()
            .map(|[x, y]| [p[0] + x, p[1] + y])
            .filter(|q| cells.get(q).is_some_and(|c| c.wall.is_none()))
            .min_by(|a, b| {
                let distance =
                    |q: &Point| (self.camera.x - q[0] as f32).hypot(self.camera.y - q[1] as f32);
                distance(a).total_cmp(&distance(b))
            })?;
        let c = cells[&face];
        (c.gate.is_none() && c.binding.is_none() && (c.object.is_none() || c.object == Some(TORCH)))
            .then_some(face)
    }
    fn paint(&mut self, mut p: Point) {
        let id = self.brush;
        if self.tool != Tool::Erase
            && id == TORCH
            && self.cells().get(&p).is_some_and(|c| c.wall.is_some())
        {
            let Some(face) = self.torch_cell(p) else {
                self.message("Choose an empty tile beside the wall");
                return;
            };
            p = face;
        }
        let mut c = self
            .cells()
            .get(&p)
            .copied()
            .unwrap_or_else(|| self.map().building_cell(self.camera.level, p));
        if c.wing.is_some() {
            self.message("Select the opening in Doors & arches to change its width");
            return;
        }
        let frame = c.facade.entrance.frame();
        if frame && self.tool == Tool::Erase && c.object.is_none() && c.tile.is_none() {
            self.remove_frame(p);
            return;
        }
        if frame && self.tool != Tool::Erase && !self.lib.is_door(id) && !self.lib.ground_brush(id)
        {
            self.message("Remove the frame in Doors & arches first");
            return;
        }
        if self.tool == Tool::Erase {
            if c.tile.take().is_some() {
                self.cells_mut().insert(p, c);
                return;
            }
            if c.surface.incline.is_some() && c.object.is_none() {
                self.message("Use Stairs & ramps to remove the whole flight");
                return;
            }
            if c.object.take().is_some() {
                c.light = None;
            } else if c.wall.take().is_none() {
                if self.camera.level == 0 && self.map().section(p).is_some() {
                    self.message("Detach the roof before removing its floor");
                    return;
                }
                self.cells_mut().remove(&p);
                self.opened.remove(&(self.camera.level, p));
                return;
            }
        } else if self.lib.is_wall(id) {
            if c.occupied() || c.surface.incline.is_some() {
                self.message("Clear the tile before painting a wall");
                return;
            }
            c.wall = Some(id);
            c.edges = Default::default();
            c.object = None;
            c.light = None;
        } else if self.lib.ground_brush(id) {
            if c.floor != id {
                c.ground = None;
            }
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
        let old = self.cells().get(&p).and_then(|old| old.object);
        let changing_door = old.is_some_and(|id| self.lib.is_door(id))
            && c.object.is_some_and(|id| self.lib.is_door(id));
        if c.object != old && !changing_door {
            c.heading = 4;
            if !frame {
                c.facade = Facade::default();
            }
            c.binding = None;
            c.fixture = Default::default();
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
    #[cfg(test)]
    pub fn type_query(&mut self, s: &str) {
        self.insert_text(s);
    }
    fn scroll_palette(&mut self, dy: f32) {
        let scroll = if let Some(b) = &mut self.book {
            &mut b.scroll
        } else {
            &mut self.scroll
        };
        *scroll = (*scroll - dy).clamp(0., self.limit);
    }
    pub fn resizing_plan(&self) -> bool {
        matches!(self.drag, Some(Drag::ResizePlan { .. }))
            || (self.drag.is_none() && self.hit().is_some_and(|h| h.action == Action::ResizePlan))
    }
    fn over_plan(&self) -> bool {
        self.playing.is_none()
            && self.mode != Mode::Three
            && self.drag.is_none()
            && self.hit().is_some_and(|h| h.action == Action::Plan)
    }
    // The camera override is editor state. Hosts, saves and Play only see
    // the project perspective and map override.
    fn view_angle(&self) -> Perspective {
        if self.playing.is_none()
            && let Some(angle) = self.preview_view
        {
            return angle;
        }
        self.state.project.perspective_for(self.state.map)
    }
    fn over_orthographic_view(&self) -> bool {
        self.view_angle().orthographic()
            && self.drag.is_none()
            && self.hit().is_some_and(|h| h.action == Action::Look)
    }
    /// Physical wheels and modified scroll zoom. A two-finger scroll
    /// pans the plan or zooms the overhead view under the pointer.
    pub fn scroll(&mut self, delta: [f32; 2], zoom: bool) {
        if self.creator.is_some() {
            return;
        }
        if self.renaming() || self.launch.is_some() {
            return;
        }
        #[cfg(feature = "desktop")]
        if self.menu.is_some() || self.update_open() {
            return;
        }
        if self.graph.is_none() && self.over_orthographic_view() {
            self.magnify((delta[1] * 0.003).exp());
            return;
        }
        if (self.playing.is_some() && self.graph.is_none()) || self.drag.is_some() {
            return;
        }
        if let Some(g) = &mut self.graph {
            if self.mouse[0] < g.area.x {
                g.scroll = (g.scroll - delta[1]).clamp(0., g.limit);
            } else if zoom {
                g.zoom_at(self.mouse, (delta[1] * 0.003).exp());
            } else if g.area.has(self.mouse) {
                g.offset[0] += delta[0];
                g.offset[1] += delta[1];
            }
            return;
        }
        if self.events.area.has(self.mouse) {
            self.events.scroll(delta[1]);
        } else if self.palette.has(self.mouse) {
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
        if self.creator.is_some() {
            return;
        }
        if self.renaming() || self.launch.is_some() {
            return;
        }
        if let Some(g) = &mut self.graph {
            g.zoom_at(self.mouse, factor);
            return;
        }
        if self.over_orthographic_view() && factor.is_finite() && factor > 0. {
            let zoom = self
                .playing
                .as_mut()
                .map_or(&mut self.view_zoom, |session| &mut session.view_zoom);
            *zoom = (*zoom * factor).clamp(0.75, 3.);
            return;
        }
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
        if self.cursor.dragging {
            self.cursor.drag(p);
            return;
        }
        self.hover = Instant::now();
        #[cfg(feature = "desktop")]
        if self.menu.is_some()
            && let Some(Action::Menu(Some(i))) = self.hit().map(|h| h.action)
        {
            self.menu = Some(i);
        }
        let (dx, dy) = (p[0] - x, p[1] - y);
        if let Some(g) = &mut self.graph {
            match self.drag {
                Some(Drag::GraphNode(id, start, pos)) => {
                    g.move_card(id, pos, [p[0] - start[0], p[1] - start[1]])
                }
                Some(Drag::GraphPan) => {
                    g.offset[0] += dx;
                    g.offset[1] += dy;
                }
                _ => (),
            }
            return;
        }
        match self.drag {
            Some(Drag::Sculpt(last, h, b)) => self.terrain_stroke(last, h, b),
            Some(Drag::TerrainSetting(r, a)) => self.terrain_slider(r, a),
            Some(Drag::Map(r, action)) => self.map_slide(r, action),
            Some(Drag::Output(r, field)) => self.adjust_output(r, field),
            Some(Drag::Control(r, control)) => self.adjust_style(r, control),
            Some(Drag::Grade(r, index)) => self.adjust_grade(r, index),
            Some(Drag::Slider(r, radius)) => self.slide(r, radius),
            Some(Drag::Pan) => self.pan_plan([dx, dy]),
            Some(Drag::ResizePlan { start, size }) => {
                self.inset_size = Some([size[0] + (p[0] - start[0]), size[1] + (start[1] - p[1])]);
            }
            Some(Drag::Palette) => self.scroll_palette(dy),
            Some(Drag::Turn(start, r, turned)) => {
                self.drag = Some(Drag::Turn(
                    start,
                    r,
                    turned || (start[0] - p[0]).hypot(start[1] - p[1]) > 4.,
                ));
                self.camera.yaw += dx * 0.007;
                if !self.view_angle().orthographic() {
                    self.camera.pitch = (self.camera.pitch - dy * 0.005).clamp(-1., 1.);
                }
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
        self.cursor.dragging = false;
        let drag = self.drag.take();
        if matches!(drag, Some(Drag::Definition | Drag::Move(_)))
            && self.hit().is_some_and(|hit| hit.action == Action::Plan)
        {
            let to = self.plan.at(self.mouse);
            match drag {
                Some(Drag::Move(from)) if from != to => self.move_object(from, to),
                Some(Drag::Definition) => {
                    if let Some(book) = self.book {
                        self.place_definition(to, book);
                    }
                }
                _ => {}
            }
        }
        if let Some(Drag::MoveMarker(from)) = drag
            && self.hit().is_some_and(|h| h.action == Action::Plan)
        {
            let to = self.plan.at(self.mouse);
            if from != to
                && self
                    .cells()
                    .get(&to)
                    .is_some_and(|c| c.tile.is_none() && c.gate.is_none())
            {
                self.begin();
                let marker = self.cells_mut().get_mut(&from).unwrap().tile.take();
                self.cells_mut().get_mut(&to).unwrap().tile = marker;
                self.select(to);
                self.events.layer = events::Layer::Tile;
                self.art_panel = false;
            }
        }
        if let Some(Drag::GraphAdd(id)) = drag
            && let Some(g) = &mut self.graph
            && g.area.has(self.mouse)
        {
            g.drop_card(id, self.mouse);
        }
        if let Some(Drag::GraphWire(port)) = drag {
            self.graph_release(port);
        }
        if let Some(Drag::Structure(grab)) = drag {
            if self.hit().is_some_and(|h| h.action == Action::Plan)
                && let Some(place) = grab.placement(self.map(), self.plan, self.mouse)
            {
                self.construct_placement(place);
            }
            self.site_preview = None;
        }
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
                        let default = self.map().building_cell(self.camera.level, [i, j]);
                        self.cells_mut().entry([i, j]).or_insert(default).wall = None;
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
                Tool::Select => self.inspect_tile(p),
                Tool::Pick => self.pick_tile(p),
                Tool::Paint if self.book.is_some() => self.place_definition(p, self.book.unwrap()),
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
        if self.text_press() {
            return None;
        }
        self.search = false;
        let hit = self.hit()?.clone();
        self.launch = None;
        let cmd = self.activate(hit, secondary);
        if self.searching() {
            self.focus_field();
        }
        cmd
    }
    fn activate(&mut self, hit: Hit, secondary: bool) -> Option<Command> {
        if !matches!(
            hit.action,
            Action::Setup(..)
                | Action::Rule(..)
                | Action::Event(events::Command::Scroll(_))
                | Action::Plan
                | Action::PreviewView(_)
                | Action::ResizePlan
                | Action::Look
                | Action::Book(library::Cmd::Select(_))
        ) {
            self.setup.open = false;
        }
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
        match hit.action {
            Action::Floor(FloorAction::Switch(_)) => (),
            Action::Search
            | Action::Tool(Tool::Pick | Tool::Room)
            | Action::Terrain
            | Action::Floor(_)
            | Action::MapSettings(MapAction::Toggle) => self.show_tiles(),
            Action::Map(i) if i == self.state.map => self.show_tiles(),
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
            self.map_page = travel::Page::Main;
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
            Action::Water(edit) => self.edit_water(edit),
            Action::Terrain => {
                self.water = None;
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
            Action::Number(Number::Pad) if self.site.height.is_none() => {
                self.number = Some((Number::Pad, String::new()))
            }
            Action::Number(field) => self.number = Some((field, hit.hint)),
            Action::TerrainSetting(a) => {
                self.terrain_slider(hit.rect, a);
                if !matches!(a, Adjust::Contours | Adjust::AutoRock) {
                    self.drag = Some(Drag::TerrainSetting(hit.rect, a));
                }
            }
            Action::FloorIndicator => (),
            Action::Floor(FloorAction::Site(edit)) => self.site_action(edit),
            Action::Floor(action) => {
                if matches!(self.tool, Tool::Sculpt(_)) {
                    self.tool = Tool::Select;
                }
                self.floor_action(action)
            }
            Action::Host(c) => return Some(c),
            Action::PreviewView(angle) => {
                self.clear_entry();
                self.preview_view =
                    (angle != self.state.project.perspective_for(self.state.map)).then_some(angle);
            }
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
            Action::Play if self.playing.is_some() => self.play(),
            Action::Play => self.start_play(PlayMode::Editor, Origin::Start),
            Action::Launch(menu) => {
                self.clear_keys();
                self.launch = menu;
            }
            Action::Start(mode, origin) => self.start_play(mode, origin),
            Action::Test(cmd) => self.test_edit(cmd),
            Action::Tool(t) => self.set_tool(t),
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
                self.show_tiles();
                self.close_floors();
                self.begin();
                let i = self.state.project.maps.len();
                let mut map = Map::new(&format!("Map {}", i + 1));
                map.id = (1..)
                    .find(|&id| self.state.project.index(id).is_none())
                    .unwrap();
                self.previous = Some(self.scene_state());
                self.state.project.maps.push(map);
                self.switch_map(i);
                self.tool = Tool::Room;
                self.mode = Mode::Plan;
                self.commit();
            }
            Action::Brush(id) if self.editing_ceiling() => {
                self.ceiling_action(ceiling::Edit::Tile(id))
            }
            Action::Brush(id)
                if self.floor_panel
                    && (matches!(
                        self.floor_page,
                        building::FloorPage::Materials | building::FloorPage::Bridges
                    ) || (self.floor_page == building::FloorPage::Houses
                        && self.current_material().is_some())
                        || matches!(self.tool, Tool::Build(Build::Edge(_)))) =>
            {
                self.use_material(Some(id));
            }
            Action::Brush(id) => {
                self.choose(id);
                self.tool = if self.floor_panel
                    && matches!(self.tool, Tool::Build(Build::Wall | Build::Paving))
                    && self.lib.brush(id).group == "Surfaces"
                {
                    self.tool
                } else if matches!(self.tool, Tool::Sculpt(_)) && self.lib.ground_brush(id) {
                    Tool::Sculpt(Shape::Tiles(id))
                } else if self.tool == Tool::Erase {
                    Tool::Erase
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
            Action::Direction(cmd) => self.direction_edit(cmd),
            Action::Frame(i) => {
                self.turn.preview = true;
                self.frame = i;
                self.animate = false;
            }
            Action::Frames(n) => {
                self.turn.preview = true;
                self.frame = self
                    .frame
                    .saturating_add_signed(n as isize)
                    .min(self.lib.brush(self.brush).frames.len() - 1);
                self.animate = false;
            }
            Action::Clip(i) => {
                self.turn.preview = true;
                self.clip = i;
                self.frame = self.lib.clips(self.brush)[i].frames[0];
                self.clip_start = self.start.elapsed().as_secs_f32();
                self.animate = self.turn.hand.is_none();
            }
            Action::Cycle => {
                if !self.animate {
                    self.clip_start = self.start.elapsed().as_secs_f32();
                }
                self.animate = !self.animate;
            }
            Action::LightPanel => self.light_panel = !self.light_panel,
            Action::ArtPanel => self.art_panel = !self.art_panel,
            Action::ToggleBlocking => {
                let id = self.brush;
                let next = !self.lib.blocks(&self.state.project, id);
                self.begin();
                if next == self.lib.default_blocking(id) {
                    self.state.project.blocking.remove(&id);
                } else {
                    self.state.project.blocking.insert(id, next);
                }
                self.commit();
            }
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
            Action::Cast => self.cast(),
            Action::Behavior(delta) => {
                self.cycle_behavior(delta);
                self.events.reset();
            }
            Action::Setup(k, d) => self.setup_edit(k, d, None),
            Action::Event(cmd) => self.event_command(cmd),
            Action::Game(cmd) => self.play_cmd(cmd),
            Action::Book(cmd) => {
                self.book_cmd(cmd);
                if matches!(cmd, library::Cmd::Select(_)) && self.tool == Tool::Paint {
                    self.drag = Some(Drag::Definition);
                }
            }
            Action::Create(cmd) => self.create(cmd),
            Action::Graph(c) => {
                self.graph_command(c);
                if matches!(c, graph::Command::Add(_))
                    && let Some(g) = &self.graph
                {
                    self.drag = Some(Drag::GraphAdd(g.focus));
                }
            }
            Action::Rule(field, 0) => {
                let value = match field {
                    encounter::Field::Parameter(_, n)
                    | encounter::Field::Amount(_, n)
                    | encounter::Field::GraphAmount(_, n) => n.to_string(),
                    _ => hit.hint,
                };
                self.rule_text = Some((field, value));
            }
            Action::Rule(field, delta) => self.edit_rule(field, delta),
            Action::Walk(f, s) => self.drag = Some(Drag::Walk(f, s)),
            Action::Look => self.drag = Some(Drag::Turn(self.mouse, hit.rect, secondary)),
            Action::ResizePlan => {
                self.drag = Some(Drag::ResizePlan {
                    start: self.mouse,
                    size: [self.plan.area.w, self.plan.area.h],
                });
            }
            Action::Plan => {
                let p = self.plan.at(self.mouse);
                if secondary {
                    self.drag = Some(Drag::Pan);
                } else if self.floor_panel
                    && self.floor_page == building::FloorPage::Ceilings
                    && self.ceiling_brush.sampling
                {
                    self.sample_ceiling(p);
                } else if self.floor_panel && self.materials.sampling {
                    self.sample_edge(p);
                } else if self.tool == Tool::Paint
                    && let Some(book) = self.book
                {
                    self.place_definition(p, book);
                } else if self.tool == Tool::Sculpt(Shape::Water) {
                    self.water_click(p);
                } else if self.tool == Tool::Sculpt(Shape::Pad) {
                    self.drag = Some(Drag::Build(Build::Site(construction::Kind::Pad), p));
                } else if self.tool == Tool::Sculpt(Shape::Corner) {
                    self.corner = Some(self.plan.corner(self.mouse));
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
                } else if self.tool == Tool::Select
                    && self.floor_panel
                    && self.floor_page == building::FloorPage::Bridges
                {
                    self.grab_bridge(p);
                } else if self.tool == Tool::Select
                    && self.floor_panel
                    && self.floor_page == building::FloorPage::Houses
                {
                    self.grab_house(p);
                } else if self.tool == Tool::Select
                    && p == self.camera.point()
                    && !(self.floor_panel && self.floor_page == building::FloorPage::Stairs)
                {
                    self.drag = Some(Drag::Player);
                } else if self.tool == Tool::Pick {
                    self.pick_tile(p);
                } else if self.tool == Tool::Select {
                    self.inspect_tile(p);
                    if self.cells().get(&p).is_some_and(|c| {
                        c.tile.is_some()
                            && (c.object.is_none()
                                || self.mouse[0]
                                    < self.plan.xy(p[0] as f32, p[1] as f32)[0]
                                        - self.plan.tile * 0.15)
                    }) {
                        self.show_tiles();
                        self.events.layer = events::Layer::Tile;
                        self.art_panel = false;
                        self.drag = Some(Drag::MoveMarker(p));
                    } else if self.cells().get(&p).is_some_and(|c| {
                        c.gate.is_none() && c.object.is_some_and(|id| !self.lib.is_door(id))
                    }) {
                        self.drag = Some(Drag::Move(p));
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
        if self.launch.is_some() {
            if key == "Escape" {
                self.launch = None;
            }
            return;
        }
        if key == "Shift+Enter" && self.multiline() {
            self.insert_text("\n");
            return;
        }
        if key == "Shift+Enter"
            && self.graph.is_none()
            && self.playing.as_ref().is_some_and(|s| !s.modal())
        {
            self.test_edit(playtest::Edit::Mode);
            return;
        }
        let key = if (self.searching() || self.playing.is_some()) && key == "Shift+Enter" {
            "Enter"
        } else {
            key
        };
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
                "Tab" => (),
                _ => self.edit_text(key, false),
            }
            return;
        }
        if self.renaming() {
            match key {
                "Escape" => self.finish_name(false),
                "Enter" | "Tab" => self.finish_name(true),
                _ => self.edit_text(key, false),
            }
            return;
        }
        if self.creator.is_some() {
            use creator::Edit::*;
            match key {
                "Escape" => self.create(Cancel),
                "Enter" => self.create(Apply),
                "ArrowLeft" | "Left" => self.create(Turn(-1)),
                "ArrowRight" | "Right" => self.create(Turn(1)),
                " " | "Space" => self.create(Pause),
                _ => (),
            }
            return;
        }
        if self.graph.is_some() {
            match key {
                "Escape" => self.graph_command(graph::Command::Cancel),
                "Delete" | "Backspace" => self.graph_command(graph::Command::Delete),
                "f" => self.graph_command(graph::Command::Fit),
                _ => (),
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
                _ => self.edit_text(key, false),
            }
            return;
        }
        if self.play_key(key) {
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
            "Enter" => self.start_play(PlayMode::Editor, Origin::Start),
            "Shift+Enter" => self.start_play(PlayMode::Full, Origin::Start),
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
            "Escape" if self.tool == Tool::Sculpt(Shape::Water) && self.water.is_some() => {
                self.water = None
            }
            "Escape" if self.setup.open => self.setup.open = false,
            "Escape" if self.draft.is_some() => {
                self.draft = None;
                self.sync_art();
            }
            "Escape" if matches!(self.drag, Some(Drag::Structure(_))) => {
                self.drag = None;
                self.site_preview = None;
            }
            "Escape" if self.floor_panel => {
                use building::FloorPage;
                match self.floor_page {
                    FloorPage::Tools => self.close_floors(),
                    FloorPage::Materials => {
                        self.floor_action(FloorAction::Page(FloorPage::Building))
                    }
                    _ => self.floor_action(FloorAction::Page(FloorPage::Tools)),
                }
            }
            "Escape" if self.map_panel => self.map_panel = false,
            "Escape" | "v" => self.set_tool(Tool::Select),
            "b" => self.set_tool(Tool::Paint),
            "r" if self.mode != Mode::Three => self.set_tool(Tool::Room),
            "i" => self.set_tool(Tool::Pick),
            "e" => self.set_tool(Tool::Erase),
            "/" => {
                self.show_tiles();
                self.query.clear();
                self.scroll = 0.;
                self.search = true;
                self.focus_field();
            }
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

impl Editor {
    fn apply_number(&mut self, field: Number, text: &str) {
        match field {
            Number::Control(key) => {
                let (_, min, _, max) = key.spec();
                if let Ok(v) = text.parse::<i16>()
                    && (min..=max).contains(&v)
                    && let Some(d) = &mut self.draft
                {
                    if d.book.current().settings().get(key) != v {
                        d.book.edit().settings_mut().values.insert(key, v);
                    }
                } else {
                    self.message(format!("Enter a whole number from {min} to {max}"));
                }
            }
            Number::LightRadius | Number::LightIntensity => {
                let radius = field == Number::LightRadius;
                let (min, max) = if radius { (1., 10.) } else { (0., 2.) };
                if let Ok(v) = text.parse::<f32>()
                    && (min..=max).contains(&v)
                    && self.lib.is_light(self.brush)
                {
                    self.begin();
                    if radius {
                        self.light.radius = (v * 10.).round() / 10.;
                    } else {
                        self.light.intensity = (v * 100.).round() / 100.;
                    }
                    self.edit_light();
                    self.commit();
                } else {
                    self.message(format!("Enter a value from {min} to {max}"));
                }
            }
            Number::Hex => {
                let s = text.strip_prefix('#').unwrap_or(text);
                if s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
                    self.style_action(
                        StyleAction::Swatch(u32::from_str_radix(s, 16).unwrap()),
                        Rect::default(),
                    )
                } else {
                    self.message("Enter six hex digits, e.g. #FFE2C9");
                }
            }
            Number::Pad => match text.parse::<f32>() {
                Ok(v) if (-64.0..=64.).contains(&v) => {
                    self.site.height = Some((v * 16.).round() / 16.)
                }
                _ => self.message("Enter a height from -64 to 64"),
            },
            Number::Water => match text.parse::<f32>() {
                Ok(v) if (-64.0..=64.).contains(&v) => self.water_level((v * 16.).round() as i16),
                _ => self.message("Enter a level from −64 to 64"),
            },
            Number::Height(p) => match text.parse::<f32>() {
                Ok(v)
                    if (-64.0..=64.).contains(&v)
                        && self.map().editable_corner(p)
                        && self.map().visual.outdoors
                        && self.camera.level == 0 =>
                {
                    self.begin();
                    self.map_mut().terrain.set(p, v);
                    self.commit();
                }
                _ => self.message("Enter a height from -64 to 64"),
            },
            Number::Coordinate(field) => {
                if let Ok(value) = text.parse::<i32>()
                    && value.unsigned_abs() <= 100000
                    && field < 2
                    && let Some(g) = self.selected.and_then(|p| self.cells().get(&p)?.gate)
                    && let Some(dest) = self.state.project.index(g.map)
                {
                    let a = g.arrival.unwrap_or(self.state.project.maps[dest].arrival);
                    self.map_action(
                        MapAction::Landing(field, value - a.point[field]),
                        Rect::default(),
                    );
                } else {
                    self.message("Enter a whole tile coordinate");
                }
            }
        }
    }
}
