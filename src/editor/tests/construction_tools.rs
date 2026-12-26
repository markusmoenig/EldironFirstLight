use super::*;
use authoring::stroke;
use building::FloorPage;
use construction::{Edit::*, Kind::*};

fn site(e: &mut Editor, edit: construction::Edit) {
    click_action(e, Action::Floor(FloorAction::Site(edit)));
}
fn land() -> Editor {
    let mut e = Editor::new();
    e.new_blank_project();
    e.map_mut().visual.outdoors = true;
    e.map_mut().room(-10, -10, 10, 10);
    e.mode = Mode::Plan;
    e.fit();
    e
}
fn build(e: &mut Editor) {
    click_action(e, Action::Floor(FloorAction::Toggle));
    click_action(e, Action::Floor(FloorAction::Page(FloorPage::Houses)));
}
fn draw(e: &mut Editor, k: construction::Kind, a: Point, b: Point) {
    e.build_region(Build::Site(k), a, b);
    e.commit();
}

#[test]
fn build_and_floor_selector_are_independent() {
    use FloorAction::{Add, Page, Switch, Toggle};
    let mut e = land();
    let floor = Action::Floor;
    let controls = |e: &mut Editor| {
        e.compose([1024, 704], 1., [0.; 3]);
        e.hits.iter().map(|h| h.action).collect::<Vec<_>>()
    };
    for mode in [Mode::Plan, Mode::Three, Mode::Mixed] {
        e.mode = mode;
        let actions = controls(&mut e);
        assert!(actions.contains(&Action::Terrain) && actions.contains(&floor(Toggle)));
        assert!(!actions.contains(&Action::FloorIndicator));
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::Floor(Switch(_))))
        );
    }
    click_action(&mut e, floor(Toggle));
    click_action(&mut e, floor(Page(FloorPage::Floors)));
    let actions = controls(&mut e);
    assert!(actions.contains(&floor(Add(-1))) && actions.contains(&floor(Add(1))));
    click_action(&mut e, floor(Add(-1)));
    let actions = controls(&mut e);
    assert!(actions.contains(&Action::FloorIndicator));
    assert!(!actions.contains(&Action::Terrain));
    assert_eq!(
        actions.iter().filter(|a| **a == floor(Switch(0))).count(),
        1
    );
    click_action(&mut e, floor(Switch(0)));
    assert_eq!(e.camera.level, 0);
    assert!(e.floor_panel && e.floor_page == FloorPage::Floors);
    let actions = controls(&mut e);
    assert!(!actions.contains(&floor(Add(-1))) && actions.contains(&floor(Add(1))));
    click_action(&mut e, floor(Toggle));
    let saved = e.encode();
    click_action(&mut e, Action::FloorIndicator);
    click_action(&mut e, floor(Switch(-1)));
    assert_eq!(e.camera.level, -1);
    assert!(!e.floor_panel);
    click_action(&mut e, floor(Switch(0)));
    assert_eq!(e.encode(), saved);
    e.history(false);
    assert!(!controls(&mut e).contains(&Action::FloorIndicator));
    e.history(true);
    assert!(controls(&mut e).contains(&Action::FloorIndicator));
}

#[test]
fn floor_tools_show_only_relevant_tasks_and_cancel_the_active_brush() {
    let mut e = Editor::new();
    let page = |p| Action::Floor(FloorAction::Page(p));
    let toggle = Action::Floor(FloorAction::Toggle);
    click_action(&mut e, toggle);
    for size in [[1024, 704], [1152, 740], [1472, 920]] {
        e.compose(size, 1., [0.; 3]);
        for task in [
            FloorPage::Houses,
            FloorPage::Bridges,
            FloorPage::Building,
            FloorPage::Edges,
            FloorPage::Floors,
            FloorPage::Stairs,
            FloorPage::Ceilings,
        ] {
            let r = e.hits.iter().find(|h| h.action == page(task)).unwrap().rect;
            e.motion([r.cx(), r.cy()]);
            assert_eq!(e.hit().unwrap().action, page(task));
        }
        assert!(!e.hits.iter().any(|h| matches!(
            h.action,
            Action::Floor(FloorAction::Paint(_) | FloorAction::Add(_) | FloorAction::Direction(_))
        )));
    }
    click_action(&mut e, page(FloorPage::Houses));
    site(&mut e, Start(House));
    assert!(
        !e.hits
            .iter()
            .any(|h| h.action == Action::Floor(FloorAction::Site(Start(Bridge))))
    );
    click_action(&mut e, page(FloorPage::Tools));
    assert_eq!(e.tool, Tool::Select);
    click_action(&mut e, page(FloorPage::Stairs));
    click_action(&mut e, Action::Floor(FloorAction::Paint(Build::Ramp)));
    e.key("Escape");
    assert_eq!(e.floor_page, FloorPage::Tools);
    assert_eq!(e.tool, Tool::Select);
    click_action(&mut e, page(FloorPage::Houses));
    click_action(&mut e, Action::Floor(FloorAction::Switch(1)));
    assert_eq!(e.floor_page, FloorPage::Tools);
    e.compose([1024, 704], 1., [0.; 3]);
    for task in [FloorPage::Houses, FloorPage::Bridges] {
        assert!(!e.hits.iter().any(|h| h.action == page(task)));
    }
    e.key("Escape");
    assert!(!e.floor_panel);
    e.switch_map(1);
    click_action(&mut e, toggle);
    e.compose([1024, 704], 1., [0.; 3]);
    for task in [FloorPage::Houses, FloorPage::Bridges] {
        assert!(!e.hits.iter().any(|h| h.action == page(task)));
    }
}

#[test]
fn construction_pad_preview_smoothing_and_arch_protection() {
    let mut e = land();
    let before = e.encode();
    click_action(&mut e, Action::Terrain);
    click_action(&mut e, Action::Tool(Tool::Sculpt(Shape::Pad)));
    click_action(&mut e, Action::Number(Number::Pad));
    e.key("3");
    e.key("Enter");
    site(&mut e, Blend(1));
    stroke(&mut e, [-4., -4.], [3., 3.]);
    assert_eq!(e.map().ground(0, [3, 3]).0, [3.; 4]);
    assert_eq!(e.map().terrain.get([5, 4]), 1.5);
    e.history(false);
    assert_eq!(e.encode(), before);
    e.history(true);
    let p = [0, 0];
    e.select(p);
    e.set_frame(Entrance::Arch);
    e.change_width(1);
    assert_eq!(opening::width(e.cells(), p), 2);
    assert!(!e.map().editable_corner([2, 0]));
    let arch = e.encode();
    e.site.height = Some(4.);
    draw(&mut e, Pad, [2, 0], [3, 1]);
    assert_eq!(arch, e.encode());
    e.build_region(Build::Ceiling, [-2, -2], [-2, -2]);
    e.commit();
    assert_eq!(e.map().span(0, [-2, -2], -2., -2.).unwrap().top, 5.5);
    assert!(e.passable_at(0, [-2, -2]));
    e.load(&e.encode()).unwrap();
    e.floor_action(FloorAction::Add(1));
    assert!(e.map().has_level(1));
    let mut e = land();
    e.site.height = Some(3.);
    draw(&mut e, Pad, [-10, -10], [10, 10]);
    e.sculpt.radius = 1;
    e.sculpt.strength = 1.;
    for shape in [Shape::Smooth, Shape::Path] {
        e.tool = Tool::Sculpt(shape);
        e.compose([1152, 740], 1., [0.; 3]);
        e.mouse = e.plan.xy(-10., -10.);
        e.begin();
        e.terrain_stroke(None, 3., shape);
        e.commit();
        assert_eq!(e.map().ground(0, [-10, -10]).0, [3.; 4]);
    }
}

#[test]
fn construction_village_uses_independent_roofs_and_doors() {
    let mut e = land();
    build(&mut e);
    site(&mut e, Start(House));
    stroke(&mut e, [-2., -4.], [2., -1.]);
    assert_eq!(e.map().sections.len(), 1);
    click_action(
        &mut e,
        Action::Floor(FloorAction::Material(materials::Slot::Roof)),
    );
    click_action(&mut e, Action::Brush(113));
    assert_eq!(e.map().sections[0].tiles.roof, 113);
    assert_eq!(e.tool, Tool::Select);
    site(&mut e, Start(Door));
    click_plan_tile(&mut e, [-1, -4]);
    assert_eq!(e.cells()[&[-1, -4]].object, Some(art::OAK_DOOR));
    let mut back = Map::new("Shop");
    back.id = 42;
    back.room(-2, -2, 2, 2);
    e.state.project.maps.push(back);
    e.map_mut().link([-1, -4], 42, None);
    site(&mut e, Start(MoveDoor));
    click_plan_tile(&mut e, [1, -4]);
    assert_eq!(e.cells()[&[1, -4]].gate.unwrap().map, 42);
    assert_eq!(e.cells()[&[-1, -4]].wall, Some(TIMBER));
    stroke(&mut e, [-2.5, -2.5], [-3.5, -2.5]);
    let first = e.map().sections[0];
    assert_eq!(first.min, [-3, -4]);
    assert!(e.cells()[&[1, -4]].gate.is_some());
    site(&mut e, Start(House));
    stroke(&mut e, [-2., 0.], [2., 3.]);
    site(&mut e, Roof);
    assert_ne!(e.map().sections[0].group, e.map().sections[1].group);
    assert_eq!(e.map().sections[1].roof, world::Roof::Flat);
    site(&mut e, Start(Wing));
    stroke(&mut e, [3., 0.], [5., 2.]);
    assert_eq!(e.map().sections[1].group, e.map().sections[2].group);
    assert_eq!(e.map().sections[0], first);
    site(&mut e, Start(Door));
    click_plan_tile(&mut e, [5, 1]);
    assert_eq!(e.cells()[&[5, 1]].facade.facing, Some(1));
    click_plan_tile(&mut e, [0, 3]);
    site(&mut e, Start(Door));
    click_plan_tile(&mut e, [0, 3]);
    assert_eq!(e.cells()[&[0, 3]].facade.facing, Some(2));
    let saved = e.encode();
    e.history(false);
    e.history(true);
    assert_eq!(saved, e.encode());
    e.load(&saved).unwrap();
    assert_eq!(saved, e.encode());
    e.tool = Tool::Paint;
    e.choose(TIMBER);
    e.begin();
    e.paint([1, -4]);
    e.commit();
    assert_eq!(saved, e.encode());
    e.build_region(Build::Wall, [1, -4], [1, -4]);
    e.commit();
    assert_eq!(saved, e.encode());
}

#[test]
fn construction_house_drag_starter_wing_and_linked_hall() {
    let mut e = Editor::new();
    e.mode = Mode::Mixed;
    e.center = [5.5, 0.];
    e.zoom = 2.;
    build(&mut e);
    let before = e.encode();
    click_plan_tile(&mut e, [3, -2]);
    assert_eq!(e.encode(), before);
    assert!(
        !e.hits
            .iter()
            .any(|h| h.action == Action::Floor(FloorAction::Site(Start(Resize))))
    );
    let drag = |e: &mut Editor, from: [f32; 2], to: [f32; 2]| {
        e.compose([1152, 740], 1., [0.; 3]);
        e.motion(e.plan.xy(from[0], from[1]));
        e.press(false);
        e.motion(e.plan.xy(to[0], to[1]));
        e.compose([1152, 740], 1., [0.; 3]);
    };
    // Pull the free edge inward. A sideways drag keeps the same shared roof.
    drag(&mut e, [1.5, -2.5], [2.5, -2.]);
    let (draft, _) = e.site_preview.as_ref().unwrap().result.as_ref().unwrap();
    assert_eq!(draft.sections[1].min, [3, -4]);
    assert_eq!(draft.roof_partner(0), Some(1));
    assert_eq!(e.encode(), before);
    e.key("Escape");
    e.release();
    assert!(e.floor_page == FloorPage::Houses && e.site_preview.is_none());
    assert_eq!(e.encode(), before);
    drag(&mut e, [1.5, -2.5], [2.5, -2.5]);
    e.motion([0., 0.]);
    e.release();
    assert_eq!(e.encode(), before);
    // A wing cannot float or cover the courtyard props.
    for to in [[2., -2.], [3., -1.]] {
        drag(&mut e, [3., -2.], to);
        assert!(e.site_preview.as_ref().unwrap().result.is_err());
        e.release();
        assert_eq!(e.encode(), before);
    }
    let gate = e.cells()[&[4, -1]].gate.unwrap();
    drag(&mut e, [1.5, -2.5], [2.5, -2.5]);
    e.release();
    assert_eq!(e.map().sections[1].min, [3, -4]);
    assert_eq!(e.cells()[&[4, -1]].gate, Some(gate));
    assert_eq!(e.map().roof_partner(0), Some(1));
    assert!(e.cells()[&[2, -3]].wall.is_none());
    e.history(false);
    assert_eq!(e.encode(), before);
    // An occupied entrance is protected even if the walls themselves fit.
    e.map_mut().cells.get_mut(&[5, 0]).unwrap().object = Some(26);
    let blocked = e.encode();
    click_plan_tile(&mut e, [7, 1]);
    drag(&mut e, [7., 1.], [8., 1.]);
    assert!(e.site_preview.as_ref().unwrap().result.is_err());
    e.release();
    assert_eq!(e.encode(), blocked);
    // Keep an explicit arrival on another map from landing in the moved wall.
    e.map_mut().cells.get_mut(&[5, 0]).unwrap().object = None;
    let mut back = Map::new("Return");
    back.id = 42;
    back.room(-1, -1, 1, 1);
    back.link(
        [0, 0],
        e.map().id,
        Some(Arrival {
            point: [10, 1],
            ..Default::default()
        }),
    );
    e.state.project.maps.push(back);
    drag(&mut e, [7., 1.], [8., 1.]);
    assert!(
        e.site_preview
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .err()
            .unwrap()
            .contains("return point")
    );
    e.release();
    e.state.project.maps.pop();
    let initial = e.encode();
    let hall = e.cells()[&[6, 2]];
    let wing = e.cells()[&[4, -1]];
    click_plan_tile(&mut e, [7, 1]);
    drag(&mut e, [7., 1.], [8., 1.]);
    let preview = e.site_preview.as_ref().unwrap().result.as_ref().unwrap();
    assert_eq!(preview.0.sections[0].min, [7, -4]);
    assert_eq!(preview.0.sections[1].min, [3, -4]);
    assert_eq!(e.encode(), initial);
    e.release();
    assert_eq!(e.map().roof_partner(0), Some(1));
    assert_eq!(e.cells()[&[7, 2]].gate, hall.gate);
    assert_eq!(e.cells()[&[5, -1]].gate, wing.gate);
    let moved = e.encode();
    e.history(false);
    assert_eq!(e.encode(), initial);
    e.history(true);
    assert_eq!(e.encode(), moved);
    e.load(&moved).unwrap();
    assert_eq!(e.map().roof_partner(1), Some(0));
}

#[test]
fn construction_house_drag_wing_moves_along_wall_and_corner_resizes() {
    let mut e = land();
    build(&mut e);
    draw(&mut e, House, [0, -5], [3, 5]);
    draw(&mut e, Wing, [-4, -5], [-1, -2]);
    draw(&mut e, Door, [-2, -2], [-2, -2]);
    let old = e.cells()[&[-2, -2]];
    assert_eq!(e.map().roof_partner(0), Some(1));
    stroke(&mut e, [-3., -4.], [-3., -2.]);
    assert_eq!(e.map().sections[0].min, [0, -5]);
    assert_eq!(e.map().sections[1].min, [-4, -3]);
    assert!(e.map().roof_joints().is_empty());
    assert_eq!(e.cells()[&[-2, 0]], old);
    stroke(&mut e, [-4.5, 0.5], [-6.5, 2.5]);
    assert_eq!(e.map().sections[1].min, [-6, -3]);
    assert_eq!(e.map().sections[1].max, [-1, 2]);
    assert_eq!(e.cells()[&[-2, 2]], old);
    assert_eq!(e.cells()[&[-2, 0]].wall, Some(TIMBER));
    assert_eq!(
        e.map().section(e.selected.unwrap()),
        Some(&e.map().sections[1])
    );
    let saved = e.encode();
    stroke(&mut e, [-6.5, 2.5], [-2.5, 2.5]);
    assert_eq!(e.encode(), saved);
    e.load(&saved).unwrap();
}

#[test]
fn construction_house_drag_moves_walk_in_contents_and_restores_ground() {
    let mut e = land();
    build(&mut e);
    e.site.hollow = true;
    e.site.height = Some(3.25);
    let q = [-3, 0];
    let tile = e.map_mut().cells.get_mut(&q).unwrap();
    tile.floor = 67;
    tile.painted_floor = true;
    let ground = *tile;
    draw(&mut e, House, [-5, -5], [0, 4]);
    e.map_mut().cells.get_mut(&q).unwrap().object = Some(469);
    e.site_action(Upper);
    e.floor_action(FloorAction::Switch(0));
    e.direction = 0;
    e.build_region(Build::Stairs, [-1, 0], [-1, 0]);
    e.commit();
    let saved = e.encode();
    let old = e.cells()[&q];
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Tools)));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Houses)));
    stroke(&mut e, [-2., 1.], [5., 1.]);
    assert_eq!(e.map().sections[0].min, [2, -5]);
    assert_eq!(e.cells()[&q], ground);
    assert_eq!(e.cells()[&[4, 0]], old);
    assert_eq!(e.map().flight_start(0, [6, -2]), Some(([6, 0], 0, true)));
    assert!(!e.map().layer(1).contains_key(&q));
    assert_eq!(e.map().layer(1)[&[4, 0]].surface.foundation, 52);
    let moved = e.encode();
    e.history(false);
    assert_eq!(e.encode(), saved);
    e.load(&moved).unwrap();
}

#[test]
fn construction_joined_roof_edit_undo_and_reload() {
    let mut e = land();
    build(&mut e);
    e.direction = 1;
    draw(&mut e, House, [-5, -2], [4, 2]);
    draw(&mut e, Wing, [0, 3], [4, 7]);
    assert_eq!(e.map().roof_partner(1), Some(0));
    assert_eq!(e.map().sections[1].front, 2);
    let before = e.encode();
    site(&mut e, Rise(1));
    assert!(e.map().sections.iter().all(|s| s.rise == 1));
    e.history(false);
    assert_eq!(e.encode(), before);
    e.history(true);
    e.load(&e.encode()).unwrap();
    assert_eq!(e.map().roof_partner(0), Some(1));
    e.select([1, 4]);
    e.site_action(Rotate);
    assert!(e.map().roof_joints().is_empty());
    e.history(false);
    assert_eq!(e.map().roof_partner(1), Some(0));
}

#[test]
fn construction_bridge_select_edit_reload_and_delete_starter() {
    use materials::Slot;
    let mut e = Editor::new();
    e.mode = Mode::Plan;
    e.center = [0., 7.];
    let before = e.encode();
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    assert_eq!(e.tool, Tool::Select);
    // Pick the empty cut on Ground, then the opposite bank and the riverbed.
    for p in [[-1, 5], [0, 10], [0, 7]] {
        click_plan_tile(&mut e, p);
        assert_eq!(e.selected, Some([0, 9]));
        assert_eq!(e.site.bridge.half_width, 1);
    }
    assert_eq!(e.encode(), before);
    for size in [[1024, 704], [1152, 740], [1472, 920]] {
        e.compose(size, 1., [0.; 3]);
        assert!(
            !e.hits
                .iter()
                .any(|h| h.action == Action::Floor(FloorAction::Site(Start(ResizeBridge))))
        );
        for action in [BridgeHeight(1), DeleteBridge] {
            let hit = e
                .hits
                .iter()
                .find(|h| h.action == Action::Floor(FloorAction::Site(action)))
                .unwrap();
            assert!(hit.rect.bottom() < e.canvas.screen.h - 108.);
        }
    }
    site(&mut e, Width(-1));
    assert_eq!(e.map().layer(1).len(), 5);
    assert!(e.map().cells.contains_key(&[-1, 5]));
    site(&mut e, BridgeHeight(1));
    assert_eq!(
        e.map().bridge_at([0, 7]).unwrap().clearance(e.map()),
        "0.75 clear"
    );
    site(&mut e, Railings(Boundary::Rail));
    for (slot, id) in [(Slot::Deck, 101), (Slot::Posts, 211), (Slot::Boards, 207)] {
        click_action(&mut e, Action::Floor(FloorAction::Material(slot)));
        authoring::choose_tile(&mut e, id);
    }
    for c in e.map().layer(1).values() {
        assert_eq!(c.floor, 101);
        assert_eq!(c.surface.base(1), 3.25);
        for d in [1, 3] {
            assert_eq!(c.edges[d].kind(), Boundary::Rail);
            assert_eq!(
                c.edges[d].tiles(),
                EdgeTiles {
                    posts: 211,
                    boards: 207
                }
            );
        }
    }
    let saved = e.encode();
    e.camera = Camera {
        y: 10.,
        ..Default::default()
    };
    for i in 1..=60 {
        e.walk_to(0., 10. - i as f32 / 10.);
    }
    assert_eq!((e.camera.point(), e.camera.level), ([0, 4], 0));
    e.load(&saved).unwrap();
    e.mode = Mode::Plan;
    e.center = [0., 7.];
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    click_plan_tile(&mut e, [0, 7]);
    assert_eq!(e.site.bridge.lift, 1);
    site(&mut e, DeleteBridge);
    assert!(e.map().bridges.is_empty() && e.map().layer(1).is_empty());
    for z in [5, 9] {
        assert!(e.cells().contains_key(&[0, z]));
    }
    e.history(false);
    assert_eq!(e.encode(), saved);
    e.history(true);
    assert!(e.map().bridges.is_empty());
    e.load(&before).unwrap();
    assert_eq!(e.map().bridges.len(), 1);
}

#[test]
fn construction_bridge_move_restores_painted_banks_and_protects_objects() {
    let mut e = land();
    e.site.height = Some(3.);
    for z in [-3, 3] {
        draw(&mut e, Pad, [-4, z], [4, z]);
    }
    draw(&mut e, Pad, [6, 3], [8, 6]);
    draw(&mut e, Pad, [6, -3], [8, -3]);
    let bank = e.map_mut().cells.get_mut(&[-1, 2]).unwrap();
    bank.floor = 101;
    bank.painted_floor = true;
    let ground = e.cells().clone();
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    stroke(&mut e, [-1., 3.], [-1., -3.]);
    assert!(!e.cells().contains_key(&[-1, 2]));
    let first = e.encode();
    stroke(&mut e, [-1., 0.], [1., 1.]);
    assert_eq!(e.encode(), first);
    stroke(&mut e, [-1., 0.], [1., 0.]);
    assert_eq!(e.map().bridges.len(), 1);
    assert_eq!(e.cells()[&[-1, 2]], ground[&[-1, 2]]);
    assert!(e.map().bridge_at([-1, 0]).is_none());
    let moved = e.encode();
    e.history(false);
    assert_eq!(e.encode(), first);
    e.history(true);
    assert_eq!(e.encode(), moved);
    click_plan_tile(&mut e, [1, 0]);
    e.map_mut().layer_mut(1).get_mut(&[1, 0]).unwrap().object = Some(469);
    site(&mut e, Width(1));
    assert_eq!(e.map().layer(1)[&[1, 0]].object, Some(469));
    let protected = e.encode();
    site(&mut e, DeleteBridge);
    assert_eq!(e.encode(), protected);
    stroke(&mut e, [1., 0.], [-2., 0.]);
    assert_eq!(e.encode(), protected);
    e.map_mut().layer_mut(1).get_mut(&[1, 0]).unwrap().object = None;
    // Move both endpoints together, then extend just the south end.
    stroke(&mut e, [1., 0.], [7., 0.]);
    stroke(&mut e, [7., 3.], [7., 6.]);
    assert_eq!(e.map().bridge_at([7, 0]).unwrap().length(), 8);
    assert_eq!(e.map().layer(1).len(), 24);
    site(&mut e, DeleteBridge);
    assert_eq!(e.cells(), &ground);
}

#[test]
fn construction_bridge_drag_inset_previews_commits_and_cancels() {
    let mut e = Editor::new();
    e.mode = Mode::Mixed;
    e.center = [0., 7.];
    e.zoom = 2.5;
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    click_plan_tile(&mut e, [0, 7]);
    let before = e.encode();
    let history = e.undo.len();
    let drag = |e: &mut Editor, from: [f32; 2], to: [f32; 2]| {
        e.compose([1152, 740], 1., [0.; 3]);
        e.motion(e.plan.xy(from[0], from[1]));
        e.press(false);
        e.motion(e.plan.xy(to[0], to[1]));
        e.compose([1152, 740], 1., [0.; 3]);
    };
    // The fixed end stays on its bank, even with a sideways pointer drift.
    drag(&mut e, [0., 4.], [0.7, 3.]);
    let (draft, _) = e.site_preview.as_ref().unwrap().result.as_ref().unwrap();
    assert_eq!(draft.bridges[0].start, [0, 10]);
    assert_eq!(draft.bridges[0].end, [0, 3]);
    assert_eq!(e.encode(), before);
    e.release();
    assert_eq!(e.undo.len(), history + 1);
    let extended = e.encode();
    assert!(e.map().layer(1).contains_key(&[0, 4]));
    e.load(&extended).unwrap();
    e.mode = Mode::Mixed;
    e.center = [0., 7.];
    e.zoom = 2.5;
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    click_plan_tile(&mut e, [0, 7]);
    stroke(&mut e, [0., 3.], [0., 4.]);
    assert_eq!(e.encode(), before);
    // A wider span hits the torches. It must not change the active brush.
    drag(&mut e, [1.5, 7.], [2.5, 7.]);
    assert!(e.site_preview.as_ref().unwrap().result.is_err());
    e.release();
    assert_eq!(e.encode(), before);
    assert_eq!(e.site.bridge.half_width, 1);
    drag(&mut e, [-1.5, 7.], [-0.5, 7.]);
    assert_eq!(
        e.site_preview
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap()
            .0
            .layer(1)
            .len(),
        5
    );
    e.key("Escape");
    e.release();
    assert!(e.floor_page == FloorPage::Bridges && e.site_preview.is_none());
    assert_eq!(e.encode(), before);
    drag(&mut e, [1.5, 7.], [0.5, 7.]);
    e.motion([0., 0.]);
    e.release();
    assert_eq!(e.encode(), before);
    stroke(&mut e, [-1.5, 7.], [-0.5, 7.]);
    assert_eq!(e.site.bridge.half_width, 0);
    assert_eq!(e.map().layer(1).len(), 5);
    e.history(false);
    assert_eq!(e.encode(), before);
}

#[test]
fn construction_bridge_drag_horizontal_handles_at_both_ends() {
    let mut e = land();
    e.site.height = Some(3.);
    for x in [-4, 3] {
        draw(&mut e, Pad, [x, -4], [x + 1, 4]);
    }
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    stroke(&mut e, [3., 0.], [-3., 0.]);
    stroke(&mut e, [3., 0.], [4., 0.]);
    stroke(&mut e, [-3., 0.], [-4., 0.]);
    assert_eq!(e.map().bridges[0].length(), 7);
    stroke(&mut e, [0., 0.5], [0., 1.5]);
    assert_eq!(e.site.bridge.half_width, 1);
    stroke(&mut e, [1., 0.], [1., 2.]);
    assert_eq!(e.map().bridges[0].start, [4, 2]);
    assert_eq!(e.map().bridges[0].end, [-4, 2]);
    assert_eq!(e.map().layer(1).len(), 21);
}

#[test]
fn construction_bridge_between_high_banks_and_underpass() {
    let mut e = land();
    e.site.height = Some(4.5);
    for z in [-3, 3] {
        draw(&mut e, Pad, [-3, z], [3, z]);
    }
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    assert_eq!(e.tool, Tool::Build(Build::Site(Bridge)));
    site(&mut e, Width(1));
    let before = e.encode();
    stroke(&mut e, [0., 3.], [0., -3.]);
    assert_eq!(e.map().layer(1).len(), 15);
    assert_eq!(e.cells().len(), 441 - 6);
    let after = e.encode();
    e.history(false);
    assert_eq!(before, e.encode());
    e.load(&after).unwrap();
    e.camera = Camera {
        y: 3.,
        ..Default::default()
    };
    for i in 1..=60 {
        e.walk_to(0., 3. - i as f32 / 10.);
        if i == 30 {
            assert_eq!(e.camera.level, 1);
        }
    }
    assert_eq!((e.camera.point(), e.camera.level), ([0, -3], 0));
    e.camera = Camera {
        x: -3.,
        ..Default::default()
    };
    for i in 1..=60 {
        e.walk_to(-3. + i as f32 / 10., 0.);
    }
    assert_eq!((e.camera.point(), e.camera.level), ([3, 0], 0));
}

#[test]
fn construction_bridge_brush_previews_materials_and_rails_in_both_directions() {
    use materials::Slot;
    let mut e = land();
    e.site.height = Some(3.);
    for x in [-3, 3] {
        draw(&mut e, Pad, [x, -3], [x, 3]);
    }
    let before = e.encode();
    e.mode = Mode::Three;
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    assert!(e.mode == Mode::Mixed);
    e.compose([1152, 740], 1., [0.; 3]);
    assert!(
        !e.hits
            .iter()
            .any(|h| h.action == Action::Floor(FloorAction::Site(Start(House))))
    );
    site(&mut e, Railings(Boundary::Rail));
    for (slot, id) in [(Slot::Deck, 101), (Slot::Posts, 211), (Slot::Boards, 207)] {
        click_action(&mut e, Action::Floor(FloorAction::Material(slot)));
        authoring::choose_tile(&mut e, id);
        assert_eq!(e.current_material(), Some(id));
        assert_eq!(e.tool, Tool::Build(Build::Site(Bridge)));
    }
    assert_eq!(e.encode(), before);
    e.compose([1152, 740], 1., [0.; 3]);
    e.motion(e.plan.xy(3., 0.));
    e.press(false);
    e.motion(e.plan.xy(-3., 0.));
    e.compose([1152, 740], 1., [0.; 3]);
    let (draft, label) = e.site_preview.as_ref().unwrap().result.as_ref().unwrap();
    assert!(label.contains("2.75 clear"));
    let deck = draft.layer(1).clone();
    assert_eq!(deck.len(), 5);
    assert_eq!(e.encode(), before);
    e.release();
    assert_eq!(e.map().layer(1), &deck);
    for c in deck.values() {
        assert_eq!(c.floor, 101);
        for d in [0, 2] {
            assert_eq!(c.edges[d].kind(), Boundary::Rail);
            assert_eq!(
                c.edges[d].tiles(),
                EdgeTiles {
                    posts: 211,
                    boards: 207
                }
            );
        }
        for d in [1, 3] {
            assert_eq!(c.edges[d], CellEdge::default());
        }
    }
    let saved = e.encode();
    e.history(false);
    assert_eq!(e.encode(), before);
    site(&mut e, Start(Bridge));
    site(&mut e, Railings(Boundary::Open));
    site(&mut e, Width(1));
    stroke(&mut e, [-3., 0.], [3., 0.]);
    for (&[_, z], c) in e.map().layer(1) {
        assert_eq!(c.edges[0].kind() == Boundary::Open, z == -1);
        assert_eq!(c.edges[2].kind() == Boundary::Open, z == 1);
    }
    assert_eq!(e.tool, Tool::Select);
    site(&mut e, Start(Bridge));
    click_action(&mut e, Action::Floor(FloorAction::Material(Slot::Deck)));
    click_action(&mut e, Action::Floor(FloorAction::ResetTiles));
    assert!(e.site.bridge == Default::default());
    assert_eq!(e.current_material(), None);
    assert_eq!(e.tool, Tool::Build(Build::Site(Bridge)));
    e.load(&saved).unwrap();
    assert_eq!(e.map().layer(1), &deck);
}

#[test]
fn construction_raised_house_flight_walk_move_and_remove() {
    let mut e = land();
    e.site.height = Some(3.25);
    e.site.hollow = true;
    draw(&mut e, House, [-4, -6], [4, 4]);
    e.site_action(Upper);
    assert_eq!(e.camera.level, 1);
    assert_eq!(e.cells()[&[4, 3]].wall, Some(TIMBER));
    e.floor_action(FloorAction::Switch(0));
    e.direction = 0;
    let p = [0, 0];
    e.build_region(Build::Stairs, p, p);
    e.commit();
    assert_eq!(e.map().flight_start(0, [0, -2]), Some((p, 0, true)));
    assert!(e.npc_can_step([0, -1], [0, -2], [3, 3]));
    e.camera = Camera {
        y: 1.,
        ..Default::default()
    };
    for i in 1..=50 {
        e.walk_to(0., 1. - i as f32 / 10.);
    }
    assert_eq!((e.camera.level, e.camera.point()), (1, [0, -4]));
    assert_eq!(e.map().elevation(e.camera), 6.25);
    e.build_region(Build::Deck, [1, -4], [2, -4]);
    e.commit();
    assert_eq!(e.map().low(1, [2, -4], e.cells()[&[2, -4]]), 6.25);
    e.floor_action(FloorAction::Switch(0));
    e.select([0, -2]);
    let before = e.encode();
    draw(&mut e, MoveFlight, [3, 0], [3, 0]);
    assert!(e.map().flight_start(0, [3, -1]).is_some());
    assert!(e.map().flight_start(0, p).is_none());
    e.site_action(Start(RemoveFlight));
    assert!(e.map().flight_start(0, [3, -1]).is_none());
    e.history(false);
    e.history(false);
    assert_eq!(e.encode(), before);
    e.load(&before).unwrap();
    for _ in 0..2 {
        e.build_region(Build::Raise, [2, 2], [2, 2]);
        e.commit();
    }
    assert!(!e.npc_can_step([1, 2], [2, 2], [3, 3]));
}

#[test]
#[ignore = "requires GPU"]
fn render_construction() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut capture = |e: &mut Editor, name: &str| {
        let (w, h) = (1472, 920);
        e.compose([w, h], 1.1, [0.; 3]);
        RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    };
    let mut e = land();
    e.map_mut().name = "Crossroads".into();
    for (&[x, z], c) in &mut e.map_mut().cells {
        c.floor = if (0..=2).contains(&z) || x == -2 {
            67
        } else {
            [49, 62, 63, 76][(x + z).rem_euclid(4) as usize]
        };
    }
    e.mode = Mode::Mixed;
    e.camera = Camera {
        x: 1.,
        y: 7.,
        yaw: -0.21,
        pitch: 0.12,
        ..Default::default()
    };
    build(&mut e);
    e.direction = 2;
    draw(&mut e, House, [-5, -6], [1, -1]);
    draw(&mut e, Wing, [2, -5], [5, -2]);
    draw(&mut e, Door, [3, -2], [3, -2]);
    draw(&mut e, Door, [-2, -1], [-2, -1]);
    for p in [[-4, 0], [0, 0], [4, -1]] {
        e.map_mut().cells.get_mut(&p).unwrap().object = Some(469);
    }
    e.select([-2, -1]);
    e.map_mut().sections[1].tiles.roof = 113;
    e.map_mut().sections[1].tiles.gable = 115;
    e.notice = None;
    e.inset_size = Some([290., 245.]);
    e.camera.yaw = -0.29;
    e.camera.pitch = 0.01;
    e.camera.y = 8.5;
    capture(&mut e, "house-wing");
    e.mode = Mode::Plan;
    e.set_tool(Tool::Sculpt(Shape::Pad));
    e.site.height = Some(1.5);
    e.site.blend = 2;
    e.compose([1472, 920], 1.1, [0.; 3]);
    e.mouse = e.plan.xy(7., 8.);
    e.drag = Some(Drag::Build(Build::Site(Pad), [2, 4]));
    capture(&mut e, "level-pad");

    // Replay the starter crossing before the two bank cuts are made.
    let mut e = Editor::new();
    e.map_mut().delete_bridge([0, 7]).unwrap();
    e.map_mut().storeys.remove(&1);
    // Clear foreground trees for an unobstructed view of the landing.
    for x in -6..=-2 {
        for z in 10..=14 {
            e.map_mut().cells.get_mut(&[x, z]).unwrap().object = None;
        }
    }
    e.mode = Mode::Three;
    e.preview_view = Some(Perspective::Isometric);
    e.camera = Camera {
        x: -3.,
        y: 9.,
        ..Default::default()
    };
    e.view_zoom = 1.3;
    e.center = [0., 7.5];
    e.inset_size = Some([343., 370.]);
    e.zoom = 3.55;
    e.floor_action(FloorAction::Toggle);
    e.floor_action(FloorAction::Page(FloorPage::Bridges));
    e.site_action(Width(1));
    e.compose([1472, 920], 1.1, [0.; 3]);
    e.motion(e.plan.xy(0., 10.));
    e.press(false);
    e.motion(e.plan.xy(0., 4.));
    capture(&mut e, "draw-bridge");
    if let Err(reason) = &e.site_preview.as_ref().unwrap().result {
        panic!("{reason}");
    }
    let camera = e.camera;
    e.release();
    e.camera = camera;
    e.notice = None;
    e.motion(e.plan.xy(0., 7.));
    capture(&mut e, "edit-bridge");
    e.center = [0., 7.];
    e.compose([1472, 920], 1.1, [0.; 3]);
    e.motion(e.plan.xy(0., 4.));
    e.press(false);
    e.motion(e.plan.xy(0., 3.));
    capture(&mut e, "extend-bridge");
    assert!(e.site_preview.as_ref().unwrap().result.is_ok());
}

#[test]
fn construction_preview_is_temporary_and_invalid_edits_are_atomic() {
    let mut e = land();
    build(&mut e);
    e.mode = Mode::Mixed;
    site(&mut e, Start(House));
    e.compose([1152, 740], 1., [0.; 3]);
    let before = e.encode();
    e.motion(e.plan.xy(-3., -5.));
    e.press(false);
    e.motion(e.plan.xy(1., -2.));
    for angle in [
        Perspective::FirstPerson,
        Perspective::TopDown,
        Perspective::Isometric,
    ] {
        e.preview_view = Some(angle);
        e.compose([1152, 740], 1., [0.; 3]);
        assert_eq!(
            e.site_preview
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap()
                .0
                .sections
                .len(),
            1
        );
        assert_eq!(e.encode(), before);
    }
    e.release();
    assert_eq!(e.map().sections.len(), 1);
    let built = e.encode();
    draw(&mut e, House, [-2, -3], [3, 1]);
    assert_eq!(built, e.encode());
    draw(&mut e, Wing, [6, 6], [8, 8]);
    assert_eq!(built, e.encode());
    e.history(false);
    assert_eq!(e.encode(), before);
    e.history(true);
    let mut duplicate = e.map().sections[0];
    duplicate.group += 1;
    e.map_mut().sections.push(duplicate);
    assert!(e.load(&e.encode()).is_err());
    e.load(&built).unwrap();
    e.select([-3, -5]);
    e.site_action(Detach);
    assert!(e.map().sections.is_empty());
    assert_eq!(e.cells()[&[-3, -5]].wall, Some(TIMBER));
}

#[test]
fn construction_rejected_bridge_and_flight_move_leave_no_partial_cut() {
    let mut e = land();
    e.site.height = Some(3.);
    for z in [-3, 3] {
        draw(&mut e, Pad, [-3, z], [3, z]);
    }
    e.map_mut().cells.get_mut(&[0, 2]).unwrap().object = Some(469);
    let before = e.encode();
    draw(&mut e, Bridge, [0, -3], [0, 3]);
    assert_eq!(before, e.encode());
    let p = [5, 0];
    e.direction = 0;
    e.build_region(Build::Ramp, p, p);
    e.commit();
    e.select([5, -2]);
    let ramp = e.encode();
    draw(&mut e, MoveFlight, [0, 2], [0, 2]);
    assert_eq!(ramp, e.encode());
    assert_eq!(e.map().flight_start(0, p), Some((p, 0, false)));
}
