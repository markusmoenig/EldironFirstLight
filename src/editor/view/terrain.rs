//! Outdoor joins are part of the visible floor face. Only the lower-priority
//! material borrows pixels, so a shared edge has one continuous silhouette.
use super::*;

// Keep the shaped cobblestones together. Moss can also overgrow the
// lighter trim around a trail, even when both are in the moss family.
const MOSS: u8 = 7;
const ROCK: u8 = 2;
fn priority(id: BrushId) -> Option<u8> {
    Some(match id {
        47..=50 | 61..=64 | 74..=77 => MOSS,
        43 | 44 => 6,                                 // sand
        51..=54 | 65..=68 | 78..=81 | 100 | 112 => 5, // earth
        87..=94 => 4,                                 // moss and clay trail margins
        110 | 111 => 3,                               // gravel
        109 => ROCK,
        56..=59 | 69..=72 | 82..=85 | 96..=99 => 1, // cobbles and paths
        _ => return None,
    })
}

fn exposed(map: &Map, p: Point, c: &Cell) -> bool {
    c.wall.is_none()
        && c.gate.is_none()
        && c.wing.is_none()
        && !c.facade.entrance.frame()
        && c.surface.incline.is_none()
        && map.section(p).is_none()
}

// Terrain occupies columns 16..31, rows 3..9 of both world sheets.
// One byte per compass direction, zero for no join. See terrain_uv in ui.wgsl.
fn frame(lib: &Library, id: BrushId) -> u8 {
    let [x, y, w, h] = lib.brush(id).frames[0];
    debug_assert!((16..32).contains(&x) && (3..10).contains(&y) && [w, h] == [1, 1]);
    ((y - 2) * 16 + (x - 16)) as u8 | ((lib.classic as u8) << 7)
}

impl View<'_> {
    pub(super) fn ground_material(
        &self,
        level: Level,
        p: Point,
        c: &Cell,
        floor: BrushId,
    ) -> Material {
        let map = self.map;
        if !map.visual.outdoors || !matches!(level, 0 | 1) || !exposed(map, p, c) {
            return Material::Floor;
        }
        let (rank, bridge) = if level == 0 {
            let Some(rank) = priority(floor) else {
                return Material::Floor;
            };
            if rank == MOSS {
                return Material::Floor;
            }
            (rank, None)
        } else {
            // Only the two flush ends of a managed deck meet Ground.
            let Some(b) = map.bridge_at(p) else {
                return Material::Floor;
            };
            if b.bank(p) || b.brush.lift != 0 {
                return Material::Floor;
            }
            (0, Some(b))
        };
        let mut edges = [0; 4];
        for (dir, [dx, dz]) in DIRECTIONS.into_iter().enumerate() {
            let q = [p[0] + dx, p[1] + dz];
            if bridge.is_some_and(|b| !b.bank(q) || !b.contains(q)) || c.edges[dir].kind().solid() {
                continue;
            }
            let Some(n) = map.cells.get(&q) else { continue };
            // Steep automatic rock is the only possible substitution.
            if rank >= ROCK && priority(n.floor).is_none_or(|r| r <= rank) {
                continue;
            }
            if n.edges[(dir + 2) % 4].kind().solid() || !exposed(map, q, n) {
                continue;
            }
            // Adjacent terrain already shares both corner heights. An extra
            // storey offset or lift would expose a vertical step instead.
            if level == 0 && c.surface.base(0) != n.surface.base(0) {
                continue;
            }
            let id = map.floor_art(0, q, *n);
            if id != floor && priority(id).is_some_and(|other| other > rank) {
                edges[dir] = frame(self.lib, id);
            }
        }
        Material::Terrain(edges)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edges(e: &Editor, level: Level, p: Point) -> [u8; 4] {
        let map = e.map();
        let c = &map.layer(level)[&p];
        let view = View {
            map,
            lib: &e.lib,
            camera: e.camera,
            rules: &e.state.project.rules,
            time: 0.,
            opened: &e.opened,
            preview: None,
            angle: Perspective::FirstPerson,
            zoom: 1.,
        };
        match view.ground_material(level, p, c, map.floor_art(level, p, *c)) {
            Material::Terrain(edges) => edges,
            Material::Floor => [0; 4],
            _ => unreachable!(),
        }
    }

    #[test]
    fn terrain_joins_at_flush_bridge_ends_only() {
        let mut e = Editor::new();
        for x in -1..=1 {
            for (z, bank, dir) in [(5, 4, 0), (9, 10, 2)] {
                let mut expected = [0; 4];
                expected[dir] = frame(&e.lib, e.map().cells[&[x, bank]].floor);
                assert_eq!(edges(&e, 1, [x, z]), expected);
            }
            assert_eq!(edges(&e, 1, [x, 7]), [0; 4]);
        }
        *e.map_mut() = Map::new("Crossing");
        let map = e.map_mut();
        map.visual.outdoors = true;
        for p in [[-2, 0], [2, 0]] {
            map.cells.entry(p).or_default().floor = 43;
        }
        map.place_bridge([2, 0], [-2, 0], Default::default(), None)
            .unwrap();
        let sand = frame(&e.lib, 43);
        assert_eq!(edges(&e, 1, [-1, 0]), [0, 0, 0, sand]);
        assert_eq!(edges(&e, 1, [1, 0]), [0, sand, 0, 0]);
        let mut brush = e.map().bridges[0].brush;
        brush.lift = 1;
        e.map_mut()
            .place_bridge([2, 0], [-2, 0], brush, Some([1, 0]))
            .unwrap();
        assert_eq!(edges(&e, 1, [1, 0]), [0; 4]);
    }

    #[test]
    fn terrain_joins_respect_surface_and_building_boundaries() {
        let mut e = Editor::new();
        let house = e.map().sections[0].clone();
        let p = house.min;
        let q = [p[0] - 1, p[1]];
        *e.map_mut() = Map::new("Path");
        let map = e.map_mut();
        map.cells.entry(p).or_default().floor = 70;
        map.cells.entry(q).or_default().floor = 49;
        assert_eq!(edges(&e, 0, p), [0; 4]);
        e.map_mut().visual.outdoors = true;
        let moss = frame(&e.lib, 49);
        assert_eq!(edges(&e, 0, p), [0, 0, 0, moss]);
        assert_eq!(edges(&e, 0, q), [0; 4]);
        e.map_mut().cells.get_mut(&q).unwrap().surface.lift = 1;
        assert_eq!(edges(&e, 0, p), [0; 4]);
        let n = e.map_mut().cells.get_mut(&q).unwrap();
        n.surface.lift = 0;
        n.edges[1] = CellEdge::Plain(Boundary::Fence);
        assert_eq!(edges(&e, 0, p), [0; 4]);
        e.map_mut().cells.get_mut(&q).unwrap().edges[1] = CellEdge::default();
        e.map_mut().terrain.set(q, 2.);
        assert_eq!(edges(&e, 0, p), [0, 0, 0, frame(&e.lib, 109)]);
        e.map_mut().cells.get_mut(&q).unwrap().painted_floor = true;
        assert_eq!(edges(&e, 0, p), [0, 0, 0, moss]);
        e.map_mut().sections.push(house);
        assert_eq!(edges(&e, 0, p), [0; 4]);
        e.map_mut().cells.get_mut(&p).unwrap().floor = 49;
        e.map_mut().cells.get_mut(&q).unwrap().floor = 70;
        assert_eq!(edges(&e, 0, q), [0; 4]);
    }

    #[test]
    fn terrain_joins_address_both_world_sheets() {
        let mut lib = Library::new();
        for classic in [false, true] {
            lib.classic = classic;
            for brush in &lib.catalog.entries {
                let id = brush.brush_index;
                if priority(id).is_none() {
                    continue;
                }
                assert_eq!(brush.frames.len(), 1);
                let code = frame(&lib, id);
                let unit = if code & 128 == 0 { 32. } else { 16. };
                let uv = lib.uv(id, 0);
                assert_eq!(
                    [uv.x, uv.y, uv.w, uv.h],
                    [
                        f32::from(16 + (code & 15)) * unit,
                        f32::from(2 + ((code >> 4) & 7)) * unit,
                        unit,
                        unit
                    ]
                );
            }
        }
    }
}
