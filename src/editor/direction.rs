//! World headings are clockwise from north. Artwork rows start at the front
//! and turn towards screen right, independently for each viewer.
use super::*;
use crate::rpg_color::palette;
use serde::{Deserialize, Serialize};
mod rig;
pub(super) const PORTRAIT: u8 = 8;
use crate::rpg_rules::encounter::{Appearance, Gear, Loadout, Rules};
pub(super) use rig::identity::{CLOTH, HAIR, HIDE, SKINS};

/// The same rig and twelve source poses serve players, placed actors and companions.
pub(super) const HUMAN: BrushId = 783;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Default)]
pub(super) struct Costume {
    pub look: Appearance,
    pub weapon: Option<Gear>,
    pub off: Option<Gear>,
    pub body: Option<Gear>,
    pub head: Option<Gear>,
}
impl Costume {
    pub fn resolve(r: &Rules, kit: Loadout) -> Self {
        let model = |id: Option<u32>| r.items.get(&id?).and_then(|i| i.gear());
        Self {
            look: Appearance::default(),
            weapon: model(kit.weapon),
            off: model(kit.off_hand),
            body: model(kit.armor),
            head: model(kit.head),
        }
    }
}
impl Library {
    pub(super) fn costume(&self, r: &Rules, actor: u32, live: Option<Loadout>) -> Option<Costume> {
        if self.classic {
            return None;
        }
        let a = r.actors.get(&actor)?;
        if !a.profile.humanoid {
            return None;
        }
        let start = a.profile.loadout?;
        Some(Costume {
            look: a.profile.appearance,
            ..Costume::resolve(r, live.unwrap_or(start))
        })
    }
    pub(super) fn portrait(&self, kit: Costume) -> RgbaImage {
        rig::identity::portrait(kit)
    }
    pub(super) fn dressed(&self, frame: usize, view: u8, kit: Costume) -> RgbaImage {
        rig::human::render(self, frame, view, kit)
    }
}

pub(super) const ROWS: [&str; 8] = [
    "Front",
    "Front right",
    "Right",
    "Back right",
    "Back",
    "Back left",
    "Left",
    "Front left",
];
pub(super) const COMPASS: [&str; 8] = ["North", "NE", "East", "SE", "South", "SW", "West", "NW"];
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub views: u8,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub grips: BTreeMap<usize, [rig::Grip; 2]>,
    // Sparse edits. The front always lives with the other brush replacements.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rows: BTreeMap<u8, BTreeMap<usize, Vec<u8>>>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Edit {
    Views(u8),
    Turn(i8),
    Face(i8),
    Sheet,
    Frame,
    Hands,
    Hand(usize),
    Position,
    Angle(i16),
    Depth,
    Reset,
    Open(BrushId),
    FitHands,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Inspector {
    pub row: u8,
    pub sheet: bool,
    pub hand: Option<usize>,
    pub preview: bool,
    pub fitting: Option<u32>,
}
pub(super) fn rigged(id: BrushId) -> bool {
    rig::supports(id)
}
pub(super) fn actor(b: &Brush) -> bool {
    b.sheet == "actors" && b.group != "Effects"
}

pub(super) fn towards(from: Point, to: Point) -> u8 {
    heading((to[0] - from[0]) as f32, (to[1] - from[1]) as f32)
}
pub(super) fn heading(dx: f32, dz: f32) -> u8 {
    ((dx.atan2(-dz) * 4. / std::f32::consts::PI).round() as i32).rem_euclid(8) as u8
}
pub(super) fn row(facing: f32, sight: [f32; 2], views: u8) -> u8 {
    if views == 1 {
        return 0;
    }
    let turn = sight[0].atan2(-sight[1]) + std::f32::consts::PI - facing;
    let index = (turn * views as f32 / std::f32::consts::TAU).round() as i32;
    index.rem_euclid(views as i32) as u8 * (8 / views)
}
pub(super) fn south() -> u8 {
    4
}
pub(super) fn is_south(d: &u8) -> bool {
    *d == 4
}

impl Library {
    pub(super) fn grips(&self, id: BrushId, frame: usize, row: u8) -> [rig::Grip; 2] {
        self.sheets
            .get(&id)
            .and_then(|s| s.grips.get(&(frame * 8 + row as usize)))
            .copied()
            .unwrap_or_else(|| rig::anchors(id, self.brush(id).frames.len(), frame, row))
    }
    pub(super) fn views(&self, id: BrushId) -> u8 {
        self.sheets.get(&id).map_or_else(
            || {
                if !self.classic && rig::supports(id) {
                    8
                } else {
                    1
                }
            },
            |s| s.views,
        )
    }
    pub(super) fn pose(&self, id: BrushId, frame: usize, view: u8) -> RgbaImage {
        let uv = self.uv(id, frame);
        let (w, h) = (uv.w as u32, uv.h as u32);
        if view != 0 {
            if let Some(data) = self
                .sheets
                .get(&id)
                .and_then(|s| s.rows.get(&view))
                .and_then(|r| r.get(&frame))
            {
                let (sw, sh) = if data.len() == 1024 {
                    (16, 16)
                } else {
                    (32, 64)
                };
                let img = RgbaImage::from_raw(sw, sh, data.clone()).unwrap();
                return if sw == w {
                    img
                } else {
                    image::imageops::resize(&img, w, h, image::imageops::FilterType::Nearest)
                };
            }
            if !self.classic && rig::supports(id) {
                return rig::render(self, id, frame, view);
            }
        }
        image::imageops::crop_imm(&self.pixels, uv.x as u32, uv.y as u32, w, h).to_image()
    }
}

// A small working set avoids baking another seven complete atlases into
// each open project. Never evict a pose referenced by this frame's vertices.
const COLS: u32 = ART_WIDTH / 32;
pub(super) const END: u32 = ART_HEIGHT + 64 * 12;
type Key = (BrushId, usize, u8, Option<Costume>);
struct Slot {
    key: Key,
    image: RgbaImage,
    mapped: Option<RgbaImage>,
    used: bool,
    dirty: bool,
}
#[derive(Default)]
pub(super) struct Cache {
    entries: BTreeMap<Key, usize>,
    slots: Vec<Slot>,
    pub preview: Option<(Point, BrushId, u8)>,
    pub hero: Option<Motion>,
    pub worn: Option<Costume>,
}
impl Cache {
    pub fn begin(&mut self) {
        for s in &mut self.slots {
            s.used = false
        }
        self.preview = None;
        self.hero = None;
        self.worn = None;
    }
    pub fn invalidate(&mut self) {
        self.entries.clear();
        self.slots.clear();
    }
    pub fn refresh(&mut self) {
        for s in &mut self.slots {
            s.dirty = true
        }
    }
    fn pos(i: usize) -> (u32, u32) {
        ((i as u32 % COLS) * 32, ART_HEIGHT + (i as u32 / COLS) * 64)
    }
    pub fn alpha(&self, x: u32, y: u32) -> Option<u8> {
        let y = y.checked_sub(ART_HEIGHT)?;
        self.slots
            .get((y / 64 * COLS + x / 32) as usize)?
            .image
            .get_pixel_checked(x % 32, y % 64)
            .map(|px| px[3])
    }
    pub fn uploads(&mut self) -> impl Iterator<Item = (u32, u32, &RgbaImage, Option<&RgbaImage>)> {
        self.slots.iter_mut().enumerate().filter_map(|(i, s)| {
            if !std::mem::take(&mut s.dirty) {
                return None;
            }
            let (x, y) = Self::pos(i);
            Some((x, y, &s.image, s.mapped.as_ref()))
        })
    }
    pub fn actor_uv(
        &mut self,
        lib: &Library,
        mapping: Option<&colors::Mapping>,
        id: BrushId,
        frame: usize,
        view: u8,
        kit: Option<Costume>,
    ) -> Rect {
        if view == 0 && kit.is_none() {
            return lib.uv(id, frame);
        }
        let key = (id, frame, view, kit);
        let i = if let Some(i) = self.entries.get(&key) {
            *i
        } else {
            let image = kit.map_or_else(
                || lib.pose(id, frame, view),
                |k| {
                    if view == PORTRAIT {
                        lib.portrait(k)
                    } else {
                        lib.dressed(frame, view, k)
                    }
                },
            );
            let mapped = mapping.map(|(p, edits)| {
                let mut out = palette::remap_atlas(
                    &image,
                    p.as_ref().map_or(&[][..], |p| p.colors.as_slice()),
                );
                if let Some(rules) = edits.get(&id) {
                    palette::recolor_frame(
                        &image,
                        &mut out,
                        [0, 0, image.width(), image.height()],
                        rules,
                    )
                }
                out
            });
            let slot = Slot {
                key,
                image,
                mapped,
                used: true,
                dirty: true,
            };
            let i = self.slots.len();
            let i = if i < 12 * COLS as usize {
                self.slots.push(slot);
                i
            } else if let Some(i) = self.slots.iter().position(|s| !s.used) {
                self.entries.remove(&self.slots[i].key);
                self.slots[i] = slot;
                i
            } else {
                return lib.uv(id, frame.min(lib.brush(id).frames.len() - 1));
            };
            self.entries.insert(key, i);
            i
        };
        let (x, y) = Self::pos(i);
        let s = &mut self.slots[i];
        s.used = true;
        rect(
            x as f32,
            y as f32,
            s.image.width() as f32,
            s.image.height() as f32,
        )
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Act {
    Walk,
    Attack,
    Cast,
    Hurt,
    Fall,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Motion {
    pub action: Act,
    pub brush: BrushId,
    pub start: Instant,
    previous: Option<(Act, Instant)>,
    pub fallen: Option<Costume>,
}
impl Motion {
    pub fn new(brush: BrushId, action: Act) -> Self {
        Self {
            brush,
            action,
            start: Instant::now(),
            previous: None,
            fallen: None,
        }
    }
    pub fn after(mut self, prior: Self, delay: u64) -> Self {
        self.previous = Some((prior.action, prior.start));
        self.start += std::time::Duration::from_millis(delay);
        self
    }
    #[cfg(feature = "desktop")]
    pub fn state(self) -> (String, u128, BrushId) {
        (
            format!("{:?}", self.action),
            self.start.elapsed().as_millis(),
            self.brush,
        )
    }
    pub fn current(self) -> Self {
        if self.start > Instant::now()
            && let Some((action, start)) = self.previous
        {
            return Self {
                action,
                start,
                previous: None,
                ..self
            };
        }
        self
    }
    pub fn live(self) -> bool {
        self.start.elapsed().as_millis()
            < match self.action {
                Act::Hurt => 240,
                Act::Walk => 640,
                Act::Fall => 1250,
                _ => 640,
            }
    }
    pub fn for_body(mut self, rig: bool) -> Self {
        if rig {
            self.brush = HUMAN
        }
        self
    }
    pub fn frame(self, lib: &Library) -> usize {
        if self.start > Instant::now() && self.previous.is_some() {
            return self.current().frame(lib);
        }
        let ms = self.start.elapsed().as_millis() as usize;
        let n = lib.brush(self.brush).frames.len();
        let clip = match self.action {
            Act::Walk => "Walk",
            Act::Fall => "Fall",
            Act::Attack => "Attack",
            Act::Cast => "Cast",
            Act::Hurt => "Hurt",
        };
        let clips = lib.clips(self.brush);
        if let Some(c) = clips
            .iter()
            .find(|c| c.name == clip)
            .or_else(|| (self.action == Act::Cast).then(|| clips.get(2)).flatten())
        {
            return c.frames[(ms / c.ms).min(c.frames.len() - 1)];
        }
        match self.action {
            Act::Hurt => 4.min(n - 1),
            Act::Fall => n - 1,
            _ => ms / 120 % n,
        }
    }
}

impl Editor {
    pub(super) fn react_at(&mut self, p: Point, dead: bool) {
        if let Some(c) = self.cells_mut().get_mut(&p)
            && let Some(id) = c.object
            && rigged(id)
        {
            c.motion = Some(Motion::new(id, if dead { Act::Fall } else { Act::Hurt }));
        }
    }
    pub(super) fn direction_edit(&mut self, edit: Edit) {
        use Edit::*;
        if self.playing.is_some() {
            return;
        }
        if edit == FitHands {
            let Some(book) = self.book else { return };
            if self.lib.classic || book.tab != library::Tab::Actors {
                return;
            }
            self.direction_edit(Open(HUMAN));
            self.selected = None;
            self.turn.row = book.direction;
            self.turn.hand = Some(0);
            self.turn.fitting = Some(book.id);
            self.clip = book.pose;
            self.frame = self.lib.clips(HUMAN)[self.clip].frames[0];
            self.animate = false;
            self.message("Shared humanoid grips");
            return;
        }
        if let Open(id) = edit {
            let selected = self
                .selected
                .filter(|p| self.cells().get(p).and_then(|c| c.object) == Some(id));
            self.show_tiles();
            self.set_tool(Tool::Select);
            self.choose(id);
            self.selected = selected;
            return;
        }
        let id = self.brush;
        let prop = self.lib.rotatable_prop(id);
        if !actor(self.lib.brush(id)) && !(prop && matches!(edit, Face(-2 | 2))) {
            return;
        }
        let count = self.lib.views(id);
        match edit {
            Open(_) | FitHands => unreachable!(),
            Sheet | Frame | Hands => {
                self.turn.sheet = edit == Sheet;
                self.turn.hand = (edit == Hands).then_some(0);
                if self.turn.hand.is_some() {
                    self.animate = false
                }
                return;
            }
            Hand(i) => {
                self.turn.hand = Some(i);
                return;
            }
            Position | Angle(_) | Depth | Reset if self.turn.hand.is_some() => {
                let row = self.view_row();
                let mut anchors = self.lib.grips(id, self.frame, row);
                let grip = &mut anchors[self.turn.hand.unwrap()];
                match edit {
                    Position => {
                        let Some(a) = self.hit().map(|h| h.rect) else {
                            return;
                        };
                        grip.pixel = (
                            (((self.mouse[0] - a.x) * 32. / a.w) as i32).clamp(0, 31),
                            (((self.mouse[1] - a.y) * 64. / a.h) as i32).clamp(0, 63),
                        )
                    }
                    Angle(by) => grip.degrees = (grip.degrees + by + 180).rem_euclid(360) - 180,
                    Depth => grip.behind = !grip.behind,
                    _ => {}
                }
                self.begin();
                let k = self.frame * 8 + row as usize;
                let sheet = self
                    .state
                    .project
                    .sheets
                    .entry(id)
                    .or_insert_with(|| self::Sheet {
                        views: count,
                        ..Default::default()
                    });
                if edit == Reset {
                    sheet.grips.remove(&k);
                } else {
                    sheet.grips.insert(k, anchors);
                }
                self.lib.sheets.insert(id, sheet.clone());
                self.canvas.poses.invalidate();
                self.commit();
                return;
            }
            Position | Angle(_) | Depth => return,
            Turn(d) => {
                self.turn.preview = true;
                self.turn.row =
                    (self.view_row() as i32 + d as i32 * (8 / count) as i32).rem_euclid(8) as u8;
                return;
            }
            Face(d) => {
                self.turn.preview = false;
                let Some(p) = self.selected else { return };
                if self.cells().get(&p).and_then(|c| c.object) != Some(id) {
                    return;
                }
                self.begin();
                let c = self.cells_mut().get_mut(&p).unwrap();
                let heading = if prop { c.heading & !1 } else { c.heading };
                c.heading = (heading as i8 + d).rem_euclid(8) as u8;
                self.commit();
                return;
            }
            Views(n) => {
                self.begin();
                self.state.project.sheets.entry(id).or_default().views = n;
                self.turn.row = 0;
                self.turn.preview = false;
            }
            Reset => {
                self.begin();
                let row = self.view_row();
                if row == 0 {
                    self.state
                        .project
                        .art
                        .retain(|a| a.brush != id || a.frame != self.frame)
                } else if let Some(frames) = self
                    .state
                    .project
                    .sheets
                    .get_mut(&id)
                    .and_then(|s| s.rows.get_mut(&row))
                {
                    frames.remove(&self.frame);
                }
            }
        }
        self.lib.apply(&self.state.project, &mut self.canvas);
        self.commit()
    }
    pub(super) fn view_row(&self) -> u8 {
        self.turn.row / (8 / self.lib.views(self.brush)) * (8 / self.lib.views(self.brush))
    }
    fn pose_target(&self, id: BrushId) -> bool {
        self.art_panel
            && self.book.is_none()
            && self.draft.is_none()
            && id == self.brush
            && actor(self.lib.brush(id))
    }
    pub(super) fn copy_pose(&self, id: BrushId, frame: usize) -> Option<RgbaImage> {
        if !self.pose_target(id) {
            return None;
        }
        if !self.turn.sheet {
            return Some(self.lib.pose(id, frame, self.view_row()));
        }
        let count = self.lib.views(id);
        let n = self.lib.brush(id).frames.len();
        let uv = self.lib.uv(id, 0);
        let (w, h) = (uv.w as u32, uv.h as u32);
        let mut sheet = RgbaImage::new(w * n as u32, h * count as u32);
        for y in 0..count {
            for x in 0..n {
                let part = self.lib.pose(id, x, y * (8 / count));
                image::imageops::replace(
                    &mut sheet,
                    &part,
                    (x as u32 * w).into(),
                    (y as u32 * h).into(),
                )
            }
        }
        Some(sheet)
    }
    pub(super) fn paste_pose(&mut self, id: BrushId, frame: usize, img: &RgbaImage) -> bool {
        if !self.pose_target(id) {
            return false;
        }
        let row = self.view_row();
        if !self.turn.sheet && row == 0 {
            return false;
        }
        let views = self.lib.views(id);
        let n = if self.turn.sheet {
            self.lib.brush(id).frames.len()
        } else {
            1
        };
        let rows = if self.turn.sheet { views } else { 1 };
        let uv = self.lib.uv(id, 0);
        let (w, h) = (uv.w as u32, uv.h as u32);
        let (width, height) = (w * n as u32, h * rows as u32);
        let repeat = self.turn.sheet && views == 1 && img.dimensions() == (w, h);
        if !repeat && img.dimensions() != (width, height) {
            self.message(format!("Paste a {width} × {height} image"));
            return true;
        }
        self.animate = false;
        self.begin();
        let project = &mut self.state.project;
        let sheet = project.sheets.entry(id).or_insert_with(|| Sheet {
            views,
            ..Default::default()
        });
        if self.turn.sheet {
            project.art.retain(|a| a.brush != id)
        }
        for y in 0..rows {
            let d = if self.turn.sheet { y * (8 / rows) } else { row };
            for x in 0..n {
                let pixels = image::imageops::crop_imm(
                    img,
                    if repeat { 0 } else { x as u32 * w },
                    y as u32 * h,
                    w,
                    h,
                )
                .to_image()
                .into_raw();
                let frame = if self.turn.sheet { x } else { frame };
                if d == 0 {
                    project.art.push(Replacement {
                        brush: id,
                        frame,
                        pixels,
                    })
                } else {
                    sheet.rows.entry(d).or_default().insert(frame, pixels);
                }
            }
        }
        self.lib.apply(project, &mut self.canvas);
        self.commit();
        self.message(if self.turn.sheet {
            "Character sheet updated"
        } else {
            "Pose updated"
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore]
    fn render_directions() {
        let lib = Library::new();
        let ids = [783, 737, 749];
        let mut grid = RgbaImage::from_pixel(
            8 * 40,
            ids.len() as u32 * 68,
            image::Rgba([38, 40, 48, 255]),
        );
        for (j, id) in ids.into_iter().enumerate() {
            for d in 0..8 {
                image::imageops::overlay(
                    &mut grid,
                    &lib.pose(id, 0, d),
                    d as i64 * 40 + 4,
                    j as i64 * 68 + 2,
                );
            }
        }
        image::imageops::resize(
            &grid,
            grid.width() * 3,
            grid.height() * 3,
            image::imageops::FilterType::Nearest,
        )
        .save("target/character-turns.png")
        .unwrap()
    }
}
