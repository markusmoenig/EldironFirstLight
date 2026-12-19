//! The original catalog owns brush IDs and pose indices. The editor can
//! supply a higher-resolution strip without changing the headless catalog.
use super::*;

pub(super) const SKELETON: BrushId = 737;
pub(super) const PLANKS: BrushId = 105;
pub(super) const OAK_DOOR: BrushId = 389;

macro_rules! artwork {
    ($file:literal) => {
        include_bytes!(concat!("../../assets/first-light/", $file, ".png"))
    };
}

pub(super) const STRIPS: &[(BrushId, &[u8])] = &[
    (WALL, artwork!("wall")),
    (FLOOR, artwork!("floor")),
    (PLANKS, artwork!("ceiling")),
    (OAK_DOOR, artwork!("door")),
    (712, artwork!("chest")),
    (TORCH, artwork!("torch")),
    (SKELETON, artwork!("skeleton")),
];

pub(super) fn pack(
    atlas: &mut RgbaImage,
    catalog: &Catalog,
    mut x: u32,
) -> BTreeMap<BrushId, Rect> {
    let mut first = BTreeMap::new();
    for &(id, png) in STRIPS {
        let strip = image::load_from_memory(png)
            .expect("First Light artwork")
            .into_rgba8();
        let count = catalog.resolve(id).unwrap().frames.len() as u32;
        assert_eq!(strip.width(), 32 * count);
        assert!(x + strip.width() <= atlas.width() && strip.height() <= atlas.height());
        image::imageops::replace(atlas, &strip, x.into(), 0);
        first.insert(id, rect(x as f32, 0., 32., strip.height() as f32));
        x += strip.width();
    }
    first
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
