//! Two sets of native pixels for the same brush IDs, pose indices and events.
//! The packed world and actor sheets keep the Classic source coordinates.
use super::*;

pub(super) const SMALL_TREE: BrushId = 528;
pub(super) const SKELETON: BrushId = 737;
pub(super) const PLANKS: BrushId = 105;
pub(super) const OAK_DOOR: BrushId = 389;

macro_rules! artwork {
    ($file:literal) => {
        include_bytes!(concat!("../../assets/first-light/", $file, ".png"))
    };
}

#[cfg(test)]
pub(super) const STRIPS: &[(BrushId, &[u8])] = &[
    (WALL, artwork!("wall")),
    (FLOOR, artwork!("floor")),
    (PLANKS, artwork!("ceiling")),
    (OAK_DOOR, artwork!("door")),
    (712, artwork!("chest")),
    (TORCH, artwork!("torch")),
    (SKELETON, artwork!("skeleton")),
];

// Icon brushes live in their own ID ranges. They remain stable when definitions
// are reordered, renamed, copied, deleted or given new artwork.
pub(super) const ITEMS: BrushId = 1000;
pub(super) const SPELLS: BrushId = 2000;
const DOORS: &[BrushId] = &[
    390, 417, 418, 419, 574, 575, 596, 597, 598, 599, 600, 601, 714, 715,
];
const ICON_Y: u32 = 1280;
pub(super) const CUSTOM_Y: u32 = ICON_Y + 224;
const ITEM_X: u32 = 1024;
const SPELL_X: u32 = ITEM_X + 320;

pub(super) fn add_icons(catalog: &mut Catalog) {
    let rules = encounter::templates();
    let mut add = |base: u32, id, slot: u32, name: String, fallback: BrushId| {
        let (sheet, group, cols) = if base == ITEMS {
            ("items", "Item icons", 10)
        } else {
            ("spells", "Spell icons", 8)
        };
        let brush_index = base + id;
        catalog.next_brush_index = catalog.next_brush_index.max(brush_index + 1);
        let [_, _, cw, ch] = catalog.resolve(fallback).unwrap().frames[0];
        assert!(cw <= 2 && ch <= 2);
        catalog.entries.push(Brush {
            brush_index,
            name,
            sheet: sheet.into(),
            group: group.into(),
            id: format!("{sheet}.{id}"),
            frames: vec![[slot % cols, slot / cols, cw, ch]],
            duplicate_frames: vec![],
            frame_ms: None,
            review: false,
        });
    };
    for (id, i) in rules.items {
        add(ITEMS, id, id - 1, i.name, i.icon);
    }
    for (id, s) in rules.spells {
        let slot = match id {
            1..=42 => id - 1,
            100..=109 => 42 + id - 100,
            _ => continue,
        };
        add(SPELLS, id, slot, s.name, s.icon);
    }
}

// Reuse the atlas across editors. Only the working copy contains project
// replacements. Switching art sets keeps original pixel dimensions intact.
pub(super) fn atlas(classic: bool) -> &'static RgbaImage {
    use std::sync::OnceLock;
    static SETS: [OnceLock<RgbaImage>; 2] = [OnceLock::new(), OnceLock::new()];
    SETS[classic as usize].get_or_init(|| {
        let mut img = RgbaImage::new(ART_WIDTH, ART_HEIGHT);
        let mut pack = |bytes: &[u8], x: u32, y: u32, w: u32, h: u32| {
            let sheet = image::load_from_memory(bytes)
                .expect("Bundled artwork")
                .into_rgba8();
            assert_eq!(sheet.dimensions(), (w, h));
            image::imageops::replace(&mut img, &sheet, x.into(), y.into());
        };
        if classic {
            pack(
                include_bytes!("../../assets/3DTileset_big_part.png"),
                0,
                0,
                512,
                704,
            );
            pack(
                include_bytes!("../../assets/NPC_sprite_sheet.png"),
                512,
                0,
                576,
                320,
            );
            // Distinct cells let two definitions sharing a Classic source
            // keep different replacement pixels and per-brush color rules.
            let mut cat = Catalog::bundled().unwrap();
            add_icons(&mut cat);
            let rules = encounter::templates();
            for b in &cat.entries {
                let fallback = match b.sheet.as_str() {
                    "items" => rules.items[&(b.brush_index - ITEMS)].icon,
                    "spells" => rules.spells[&(b.brush_index - SPELLS)].icon,
                    _ => continue,
                };
                let from = frame(cat.resolve(fallback).unwrap(), 0, true);
                let to = frame(b, 0, true);
                assert_eq!((from.w, from.h), (to.w, to.h));
                let tile = image::imageops::crop_imm(
                    &img,
                    from.x as u32,
                    from.y as u32,
                    from.w as u32,
                    from.h as u32,
                )
                .to_image();
                image::imageops::replace(&mut img, &tile, to.x as i64, to.y as i64);
            }
        } else {
            pack(artwork!("world"), 0, 0, 1024, 1408);
            pack(artwork!("actors"), 1024, 0, 1152, 1280);
            pack(artwork!("items"), ITEM_X, ICON_Y, 320, 224);
            pack(artwork!("spells"), SPELL_X, ICON_Y, 256, 224);
            pack(artwork!("door"), 0, 1408, 32, 64);
            pack(artwork!("doors"), 32, 1408, DOORS.len() as u32 * 32, 64);
        }
        img
    })
}

pub(super) fn frame(brush: &Brush, index: usize, classic: bool) -> Rect {
    let [x, y, w, h] = brush.frames[index];
    if !classic && brush.group == "Doors" && w == 1 {
        let slot = if brush.brush_index == OAK_DOOR {
            0
        } else {
            1 + DOORS
                .iter()
                .position(|&id| id == brush.brush_index)
                .expect("Door artwork")
        };
        return rect((slot * 32) as f32, 1408., 32., 64.);
    }
    let unit = if classic { 16 } else { 32 };
    if matches!(brush.sheet.as_str(), "items" | "spells") {
        let base = if brush.sheet == "items" {
            ITEM_X
        } else {
            SPELL_X
        };
        let (w, h) = if classic { (16 * w, 16 * h) } else { (32, 32) };
        return rect(
            (base + x * 32) as f32,
            (ICON_Y + y * 32) as f32,
            w as f32,
            h as f32,
        );
    }
    let (ox, oy, dy) = match brush.sheet.as_str() {
        "actors" => (32 * unit, 0, if classic { 16 } else { 64 }),
        _ => (0, 0, unit),
    };
    rect(
        (ox + x * unit) as f32,
        (oy + y * dy) as f32,
        (w * unit) as f32,
        (h * dy) as f32,
    )
}

#[derive(Clone, Copy)]
pub(super) struct Clip {
    pub name: &'static str,
    pub frames: &'static [usize],
    pub ms: usize,
    playback: Playback,
}
#[derive(Clone, Copy)]
enum Playback {
    Loop,
    PingPong,
    Once,
}
impl Clip {
    pub fn at(self, seconds: f32) -> usize {
        let tick = (seconds * 1000.).round() as usize / self.ms;
        let last = self.frames.len() - 1;
        let index = match self.playback {
            Playback::Loop => tick % self.frames.len(),
            Playback::PingPong => last - (tick % (last * 2)).abs_diff(last),
            Playback::Once => tick.min(last),
        };
        self.frames[index]
    }
}

// Frame indices are shared across clips so editing a pose updates all uses.
pub(super) const CLIPS: [Clip; 4] = [
    Clip {
        name: "Idle",
        frames: &[0, 2, 4],
        ms: 320,
        playback: Playback::PingPong,
    },
    Clip {
        name: "Walk",
        frames: &[0, 1, 2, 3],
        ms: 160,
        playback: Playback::Loop,
    },
    Clip {
        name: "Attack",
        frames: &[5, 6, 7, 8],
        ms: 160,
        playback: Playback::Loop,
    },
    Clip {
        name: "Fall",
        frames: &[9, 10, 11],
        ms: 200,
        playback: Playback::Once,
    },
];

// The new humanoid sheet reserves three attack beats and four fall poses.
// Staff users have an additional cast sequence before the fall.
const PEOPLE: [Clip; 4] = [
    CLIPS[0],
    CLIPS[1],
    Clip {
        frames: &[5, 6, 7],
        ..CLIPS[2]
    },
    Clip {
        frames: &[8, 9, 10, 11],
        ..CLIPS[3]
    },
];
const CASTERS: [Clip; 5] = [
    PEOPLE[0],
    PEOPLE[1],
    PEOPLE[2],
    Clip {
        name: "Cast",
        frames: &[8, 9, 10, 11],
        ms: 170,
        playback: Playback::Loop,
    },
    Clip {
        frames: &[12, 13, 14, 15],
        ..CLIPS[3]
    },
];
// Shared poses keep the twelve original indices. Generic casters raise
// their weapon hand; the sixteen-frame sheets have a dedicated cast.
const HURT: Clip = Clip {
    name: "Hurt",
    frames: &[4],
    ms: 240,
    playback: Playback::Once,
};
const RAISE: Clip = Clip {
    name: "Cast",
    frames: &[4, 5, 6, 4],
    ms: 160,
    playback: Playback::Loop,
};
const HUMAN_ACTIONS: [Clip; 6] = [PEOPLE[0], PEOPLE[1], PEOPLE[2], RAISE, HURT, PEOPLE[3]];
const BONE_ACTIONS: [Clip; 6] = [CLIPS[0], CLIPS[1], CLIPS[2], RAISE, HURT, CLIPS[3]];
const MAGE_ACTIONS: [Clip; 6] = [
    CASTERS[0], CASTERS[1], CASTERS[2], CASTERS[3], HURT, CASTERS[4],
];
impl Library {
    pub(super) fn clips(&self, id: BrushId) -> &'static [Clip] {
        let b = self.brush(id);
        if id == SKELETON {
            return &BONE_ACTIONS;
        }
        if self.classic || !matches!(id, 726..=756 | 782..=792 | 798 | 803 | 806 | 807) {
            return &[];
        }
        match b.frames.len() {
            12 => &HUMAN_ACTIONS,
            16 => &MAGE_ACTIONS,
            _ => &[],
        }
    }

    // Creature sprites share the humanoid baseline. Omit empty rows only
    // in the picker and Plan so a rat is as easy to select as a knight.
    pub(super) fn symbol(&self, id: BrushId, uv: Rect) -> Rect {
        if self.classic || self.brush(id).sheet != "actors" {
            return uv;
        }
        let occupied = |y: &u32| {
            let start = (*y * ART_WIDTH + uv.x as u32) as usize * 4;
            self.pixels.as_raw()[start..start + uv.w as usize * 4]
                .chunks_exact(4)
                .any(|p| p[3] != 0)
        };
        let mut rows = (uv.y as u32..uv.bottom() as u32).filter(occupied);
        let Some(top) = rows.next() else { return uv };
        let bottom = rows.next_back().unwrap_or(top);
        let height = bottom + 1 - top;
        if height > 48 {
            uv
        } else {
            rect(uv.x, top as f32, uv.w, height as f32)
        }
    }
}
