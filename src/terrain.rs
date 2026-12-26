//! Sparse ground elevations. Grid point [i,j] is the northwest corner of
//! cell [i,j], at (i-0.5,j-0.5). The editor and walker use tile units.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

type Point = [i32; 2];
const UNITS: f32 = 16.;
const LIMIT: i16 = 64 * 16;
pub const MAX_GRADE: f32 = 0.875;

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Terrain(BTreeMap<Point, i16>);

impl Serialize for Terrain {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.0.iter())
    }
}
impl<'de> Deserialize<'de> for Terrain {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut heights = BTreeMap::new();
        for (p, h) in Vec::<(Point, i16)>::deserialize(d)? {
            if p.iter().any(|n| n.unsigned_abs() > 100001)
                || !(-LIMIT..=LIMIT).contains(&h)
                || heights.insert(p, h).is_some()
            {
                return Err(serde::de::Error::custom("Invalid terrain corner"));
            }
        }
        Ok(Self(heights))
    }
}

impl Terrain {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn get(&self, p: Point) -> f32 {
        f32::from(self.0.get(&p).copied().unwrap_or_default()) / UNITS
    }
    pub fn set(&mut self, p: Point, h: f32) {
        let value = ((h * UNITS).round() as i16).clamp(-LIMIT, LIMIT);
        if value == 0 {
            self.0.remove(&p);
        } else {
            self.0.insert(p, value);
        }
    }
    pub fn patch(&self, [x, z]: Point) -> Patch {
        Patch([[x, z], [x + 1, z], [x, z + 1], [x + 1, z + 1]].map(|p| self.get(p)))
    }
    pub fn average(&self, [x, z]: Point, present: impl Fn(Point) -> bool) -> f32 {
        let mut sum = 0.;
        let mut count = 0;
        for i in -1..=1 {
            for j in -1..=1 {
                let q = [x + i, z + j];
                if present(q) {
                    sum += self.get(q);
                    count += 1;
                }
            }
        }
        sum / count.max(1) as f32
    }
}

/// NW, NE, SW, SE. The same NE–SW diagonal as the GPU index buffer.
/// Bilinear interpolation here would put feet above or below the mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch(pub [f32; 4]);
impl Patch {
    pub fn at(self, dx: f32, dz: f32) -> f32 {
        let [a, b, c, d] = self.0;
        let x = (dx + 0.5).clamp(0., 1.);
        let z = (dz + 0.5).clamp(0., 1.);
        if x + z <= 1. {
            a + (b - a) * x + (c - a) * z
        } else {
            d + (c - d) * (1. - x) + (b - d) * (1. - z)
        }
    }
    pub fn gradients(self) -> [[f32; 2]; 2] {
        let [a, b, c, d] = self.0;
        [[b - a, c - a], [d - c, d - b]]
    }
    pub fn walkable(self) -> bool {
        self.gradients()
            .iter()
            .all(|[x, z]| x.hypot(*z) <= MAX_GRADE)
    }
    pub fn min(self) -> f32 {
        self.0.into_iter().fold(f32::INFINITY, f32::min)
    }
    pub fn max(self) -> f32 {
        self.0.into_iter().fold(f32::NEG_INFINITY, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ground_matches_both_triangles_and_shared_edges() {
        let mut terrain = Terrain::default();
        terrain.set([1, 0], 0.5);
        terrain.set([1, 1], 0.25);
        let p = terrain.patch([0, 0]);
        assert!(p.walkable());
        assert_eq!(p.at(0., 0.), 0.25);
        assert_eq!(p.at(-0.25, -0.25), 0.125);
        assert_eq!(p.at(0.25, 0.25), 0.25);
        for i in 0..=10 {
            let z = i as f32 * 0.1 - 0.5;
            assert_eq!(p.at(0.5, z), terrain.patch([1, 0]).at(-0.5, z));
        }
        terrain.set([1, 1], -1.);
        assert!(!terrain.patch([0, 0]).walkable());
        let saved = serde_json::to_vec(&terrain).unwrap();
        assert_eq!(terrain, serde_json::from_slice(&saved).unwrap());
        assert!(serde_json::from_str::<Terrain>("[[[0,0],2048]]").is_err());
    }
}
