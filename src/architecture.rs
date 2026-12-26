//! Walking surfaces. Local lifts use quarter tiles and foundations use sixteenths. Simulation
//! positions and projection use continuous tile units.
use serde::{Deserialize, Serialize};

pub type Level = i16;
pub const STOREY: f32 = 3.;
pub const STEPS: usize = 4;
pub const LIMIT: Level = 32;
pub const HEADROOM: f32 = 1.75;
pub const DIRECTIONS: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Surface {
    /// Local foundation above or below the storey datum, in sixteenths.
    #[serde(default)]
    pub foundation: i16,
    pub lift: i16,
    pub height: u8,
    pub incline: Option<Incline>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Incline {
    pub direction: u8,
    pub stairs: bool,
}
impl Default for Surface {
    fn default() -> Self {
        Self {
            foundation: 0,
            lift: 0,
            height: 10,
            incline: None,
        }
    }
}
impl Surface {
    pub fn flat(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(self) -> bool {
        (-1072..=1072).contains(&self.foundation)
            && (-4..=9).contains(&self.lift)
            && (7..=32).contains(&self.height)
            && self
                .incline
                .is_none_or(|r| r.direction < 4 && self.height >= 10)
    }
    pub fn base(self, level: Level) -> f32 {
        f32::from(level) * STOREY + f32::from(self.foundation) / 16. + f32::from(self.lift) * 0.25
    }
    pub fn peak(self, level: Level) -> f32 {
        self.base(level) + if self.incline.is_some() { 0.75 } else { 0. }
    }
    pub fn at(self, level: Level, dx: f32, dz: f32) -> f32 {
        let mut h = self.base(level);
        if let Some(r) = self.incline {
            let [x, z] = DIRECTIONS[r.direction as usize];
            h += 0.75 * (0.5 + dx * x as f32 + dz * z as f32).clamp(0., 1.);
        }
        h
    }
    pub fn top(self, level: Level) -> f32 {
        self.base(level) + f32::from(self.height) * 0.25
    }
    pub fn flight(index: usize, direction: u8, stairs: bool) -> Self {
        let lift = index as i16 * 3;
        Self {
            foundation: 0,
            lift,
            height: 22 - lift as u8,
            incline: Some(Incline { direction, stairs }),
        }
    }
}

/// One unobstructed vertical interval at a sample position.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub level: Level,
    pub floor: f32,
    pub top: f32,
}
impl Span {
    pub fn connects(self, other: Self) -> bool {
        (self.floor - other.floor).abs() <= 0.26
            && self.top.min(other.top) - self.floor.max(other.floor) >= HEADROOM
    }
}

/// Test a single movement increment and the four corners of the walker's
/// footprint. The caller supplies the walkable spans at a given horizontal
/// position, excluding dynamic obstacles such as closed doors.
pub fn walk_step(
    old: Span,
    x: f32,
    z: f32,
    support: impl Fn(Span, f32, f32) -> Option<Span>,
) -> Option<Span> {
    let next = support(old, x, z)?;
    for dx in [-0.18, 0.18] {
        for dz in [-0.18, 0.18] {
            support(next, x + dx, z + dz)?;
        }
    }
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flights_join_at_each_seam_and_respect_headroom() {
        for i in 0..4 {
            let [x, z] = DIRECTIONS[i as usize].map(|v| v as f32 * 0.5);
            for n in 0..STEPS {
                let surface = Surface::flight(n, i, true);
                assert!(surface.valid());
                assert_eq!(surface.at(-1, -x, -z), -3. + 0.75 * n as f32);
                assert_eq!(surface.at(-1, x, z), -3. + 0.75 * (n + 1) as f32);
            }
        }
        let ground = Span {
            level: 0,
            floor: 0.,
            top: 2.5,
        };
        assert!(ground.connects(Span {
            floor: 0.25,
            ..ground
        }));
        assert!(!ground.connects(Span {
            floor: 0.5,
            ..ground
        }));
        assert!(!ground.connects(Span { top: 1.5, ..ground }));
    }
}
