//! Material selection belongs to the current brush until an edge is painted.
//! A building, by contrast, already has a selected door to edit.
use super::*;
use building::FloorPage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Deck,
    Posts,
    Boards,
    Block,
    Door,
    Roof,
    Gable,
    Timber,
    Trim,
    Window,
    Panes,
    Sill,
    Sign,
    Board,
    Stone,
    Arch,
}
impl Slot {
    pub const HOUSE: [Self; 12] = [
        Self::Door,
        Self::Roof,
        Self::Gable,
        Self::Timber,
        Self::Trim,
        Self::Sill,
        Self::Window,
        Self::Panes,
        Self::Sign,
        Self::Board,
        Self::Stone,
        Self::Arch,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Deck => "Deck",
            Self::Posts => "Posts",
            Self::Boards => "Boards",
            Self::Block => "Wall tile",
            Self::Door => "Door",
            Self::Roof => "Roof",
            Self::Gable => "Gable",
            Self::Timber => "Infill",
            Self::Trim => "Trim",
            Self::Window => "Window",
            Self::Panes => "Panes",
            Self::Sill => "Sill",
            Self::Sign => "Sign",
            Self::Board => "Backing",
            Self::Stone => "Stone",
            Self::Arch => "Arch",
        }
    }
    fn house_tile(self, t: &mut HouseTiles) -> Option<&mut BrushId> {
        Some(match self {
            Self::Roof => &mut t.roof,
            Self::Gable => &mut t.gable,
            Self::Timber => &mut t.timber,
            Self::Trim => &mut t.trim,
            Self::Window => &mut t.window,
            Self::Panes => &mut t.panes,
            Self::Sill => &mut t.sill,
            Self::Sign => &mut t.sign,
            Self::Board => &mut t.board,
            Self::Stone => &mut t.stone,
            Self::Arch => &mut t.arch,
            _ => return None,
        })
    }
    pub fn on_door(self, c: &Cell) -> Option<BrushId> {
        if self == Self::Door {
            c.object
        } else {
            let mut tiles = c.facade.tiles;
            self.house_tile(&mut tiles).copied()
        }
    }
}
pub(super) struct Materials {
    pub slot: Option<Slot>,
    pub sampling: bool,
    fence: EdgeTiles,
    rail: EdgeTiles,
    auto: EdgeTiles,
    wall: BrushId,
}
impl Default for Materials {
    fn default() -> Self {
        Self {
            slot: None,
            sampling: false,
            fence: Boundary::Fence.tiles(),
            rail: Boundary::Rail.tiles(),
            auto: Boundary::Auto.tiles(),
            wall: WALL,
        }
    }
}
impl Materials {
    pub fn clear_focus(&mut self) {
        self.slot = None;
        self.sampling = false;
    }
    pub fn tiles(&self, b: Boundary) -> EdgeTiles {
        match b {
            Boundary::Rail => self.rail,
            Boundary::Auto => self.auto,
            Boundary::Fence => self.fence,
            Boundary::LowWall => EdgeTiles {
                posts: self.wall,
                boards: self.wall,
            },
            Boundary::Open => b.tiles(),
        }
    }
    fn set_tiles(&mut self, b: Boundary, t: EdgeTiles) {
        match b {
            Boundary::Rail => self.rail = t,
            Boundary::Fence => self.fence = t,
            Boundary::Auto => self.auto = t,
            Boundary::LowWall => self.wall = t.boards,
            Boundary::Open => {}
        }
    }
}
impl Editor {
    fn selected_entrance(&self) -> Option<Point> {
        self.selected.filter(|p| {
            self.cells().get(p).is_some_and(|c| {
                c.facade.entrance.frame() || c.object.is_some_and(|id| self.lib.is_door(id))
            })
        })
    }
    pub(super) fn sample_edge(&mut self, p: Point) {
        let i = self.direction as usize;
        let [dx, dz] = DIRECTIONS[i];
        let edge = self
            .cells()
            .get(&p)
            .map(|c| c.edges[i])
            .filter(|e| *e != CellEdge::default())
            .or_else(|| {
                self.cells()
                    .get(&[p[0] + dx, p[1] + dz])
                    .map(|c| c.edges[(i + 2) % 4])
            });
        let Some(edge) = edge.or_else(|| self.cells().get(&p).map(|_| CellEdge::default())) else {
            self.message("Choose an edge on a floor tile");
            return;
        };
        self.materials.set_tiles(edge.kind(), edge.tiles());
        self.materials.clear_focus();
        self.tool = Tool::Build(Build::Edge(edge.kind()));
        self.message(format!("Sampled {}", Build::Edge(edge.kind()).name()));
    }
    pub(super) fn current_material(&self) -> Option<BrushId> {
        if !self.floor_panel
            || self.draft.is_some()
            || self.map_panel
            || self.book.is_some()
            || self.setup.open
        {
            return None;
        }
        let slot = self.materials.slot?;
        if self.floor_page == FloorPage::Houses && self.camera.level == 0 {
            let mut tiles = self.map().section(self.selected?)?.tiles;
            return slot.house_tile(&mut tiles).copied();
        }
        match (self.floor_page, self.tool) {
            (FloorPage::Bridges, _) => match slot {
                Slot::Deck => Some(self.site.bridge.deck),
                Slot::Posts => Some(self.site.bridge.tiles.posts),
                Slot::Boards => Some(self.site.bridge.tiles.boards),
                _ => None,
            },
            (FloorPage::Materials, Tool::Select) => {
                slot.on_door(&self.cells()[&self.selected_entrance()?])
            }
            (FloorPage::Edges, Tool::Build(Build::Edge(kind))) => {
                let t = self.materials.tiles(kind);
                Some(if slot == Slot::Posts {
                    t.posts
                } else {
                    t.boards
                })
            }
            _ => None,
        }
    }
    pub(super) fn use_material(&mut self, id: Option<BrushId>) {
        if self.floor_page == FloorPage::Bridges {
            match (self.materials.slot, id) {
                (Some(Slot::Deck), Some(id)) => self.edit_bridge(|b| b.deck = id),
                (Some(Slot::Posts), Some(id)) => self.edit_bridge(|b| b.tiles.posts = id),
                (Some(Slot::Boards), Some(id)) => self.edit_bridge(|b| b.tiles.boards = id),
                (_, None) => {
                    self.edit_bridge(|b| *b = Default::default());
                    self.materials.clear_focus();
                }
                _ => self.message("Choose Deck, Posts or Boards first"),
            }
            return;
        }
        if self.floor_page == FloorPage::Houses
            && let Some(idx) = self
                .selected
                .and_then(|p| self.map().sections.iter().position(|s| s.contains(p)))
            && let (Some(slot), Some(id)) = (self.materials.slot, id)
        {
            self.begin();
            let other = self.map().roof_partner(idx);
            for i in [Some(idx), other].into_iter().flatten() {
                if let Some(tile) = slot.house_tile(&mut self.map_mut().sections[i].tiles) {
                    *tile = id;
                }
            }
            self.commit();
            return;
        }
        if self.floor_page == FloorPage::Edges
            && let Tool::Build(Build::Edge(kind)) = self.tool
        {
            let mut tiles = self.materials.tiles(kind);
            match (id, self.materials.slot) {
                (None, _) => tiles = kind.tiles(),
                (Some(v), Some(Slot::Posts)) => tiles.posts = v,
                (Some(v), Some(Slot::Boards | Slot::Block)) => tiles.boards = v,
                _ => {
                    self.message("Select a material in Walls & fences first");
                    return;
                }
            }
            self.materials.set_tiles(kind, tiles);
            return;
        }
        let Some(p) = self.selected_entrance() else {
            self.message("Select a door first");
            return;
        };
        let mut c = self.cells()[&p];
        match (self.materials.slot, id) {
            (Some(Slot::Door), Some(id)) => {
                if !self.lib.is_door(id) {
                    self.message("Choose a tile from Doors");
                    return;
                }
                c.object = Some(id);
                self.brush = id;
                self.frame = 0;
                self.clip = 0;
            }
            (Some(Slot::Door), None) => return,
            (Some(slot), id) => {
                if let Some(tile) = slot.house_tile(&mut c.facade.tiles) {
                    *tile =
                        id.unwrap_or_else(|| *slot.house_tile(&mut HouseTiles::default()).unwrap());
                }
            }
            (None, None) => c.facade.tiles = HouseTiles::default(),
            (None, Some(_)) => {
                self.message("Choose a building part first");
                return;
            }
        }
        self.begin();
        self.cells_mut().insert(p, c);
        self.commit();
    }
    pub(super) fn pane_light(&mut self) {
        if let Some(p) = self.selected_entrance() {
            self.begin();
            let tiles = &mut self.cells_mut().get_mut(&p).unwrap().facade.tiles;
            tiles.lit = !tiles.lit;
            self.commit();
        }
    }
}
