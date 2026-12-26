use super::*;
use building::{Detail, FloorPage};
use travel::Page;

fn input(e: &mut Editor, field: Number, value: impl ToString) {
    click_action(e, Action::Number(field));
    e.key(&value.to_string());
    e.key("Enter");
}

#[test]
fn authoring_can_find_every_starter_brush_by_number() {
    let mut e = Editor::new();
    let ids = e
        .state
        .project
        .maps
        .iter()
        .flat_map(Map::layers)
        .flat_map(|(_, cells)| cells.values())
        .flat_map(|c| [Some(c.floor), c.wall, c.object].into_iter().flatten())
        .collect::<BTreeSet<_>>();
    e.new_blank_project();
    for id in ids {
        e.key("/");
        e.key("Escape");
        e.key("/");
        e.type_query(&format!("#{id}"));
        click_action(&mut e, Action::Brush(id));
        assert_eq!(e.brush, id);
        assert_eq!(e.tool, Tool::Paint);
    }
}

#[test]
fn authoring_overland_by_hand_without_generator() {
    let mut e = Editor::new();
    e.new_blank_project();
    let reference = Map::valley();
    e.map_action(MapAction::Outdoors(true), Rect::default());
    let [l, t, r, b] = reference.bounds();
    e.zoom = 0.4;
    stroke(&mut e, [l as f32, t as f32], [r as f32, b as f32]);
    e.fit();
    assert_eq!(e.map().bounds(), reference.bounds());
    // Set shared corners while the ground is still clear of buildings.
    for x in l..=r + 1 {
        for z in t..=b + 1 {
            let p = [x, z];
            let h = reference.terrain.get(p);
            if h != 0. {
                e.apply_number(Number::Height(p), &h.to_string());
            }
        }
    }
    assert_eq!(e.map().terrain, reference.terrain);
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Bridges)));
    click_action(
        &mut e,
        Action::Floor(FloorAction::Site(construction::Edit::Width(1))),
    );
    stroke(&mut e, [0., 10.], [0., 4.]);
    assert_eq!(e.map().bridges.len(), 1);
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Terrain);
    click_action(&mut e, Action::Brush(49));
    assert_eq!(e.tool, Tool::Sculpt(Shape::Tiles(49)));
    click_action(&mut e, Action::TerrainSetting(Adjust::AutoRock));
    e.begin();
    for (&[x, z], c) in &reference.cells {
        e.mouse = e.plan.xy(x as f32, z as f32);
        e.terrain_stroke(None, 0., Shape::Tiles(c.floor));
    }
    e.release();
    // Recreate the inn from two solid rectangles, not a row of wall brushes.
    use construction::{
        Edit::Start,
        Kind::{Door, House, Wing},
    };
    click_action(&mut e, Action::Terrain);
    let floor = Action::Floor;
    click_action(&mut e, floor(FloorAction::Toggle));
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Houses)));
    click_action(&mut e, floor(FloorAction::Site(Start(House))));
    click_action(&mut e, floor(FloorAction::Direction(0)));
    stroke(&mut e, [6., -4.], [9., 4.]);
    click_action(&mut e, floor(FloorAction::Site(Start(Wing))));
    stroke(&mut e, [2., -4.], [5., -1.]);
    click_action(&mut e, floor(FloorAction::Material(materials::Slot::Roof)));
    choose_tile(&mut e, art::PLANKS);
    for (wall, door) in [([6, 0], [6, 2]), ([2, -3], [4, -1])] {
        click_plan_tile(&mut e, wall);
        click_action(&mut e, floor(FloorAction::Site(Start(Door))));
        click_plan_tile(&mut e, door);
    }
    e.set_tool(Tool::Paint);
    e.begin();
    for (&p, c) in &reference.cells {
        if reference.section(p).is_some() {
            continue;
        }
        if let Some(id) = c.wall.or(c.object) {
            e.choose(id);
            e.paint(p);
        }
    }
    e.commit();
    for (&p, c) in &reference.cells {
        if let Some(lamp) = c.light
            && lamp != Light::default()
        {
            e.select(p);
            e.apply_number(Number::LightRadius, &lamp.radius.to_string());
            e.apply_number(Number::LightIntensity, &lamp.intensity.to_string());
        }
    }
    assert!(e.map().bridge_at([0, 7]).is_some());
    e.camera = reference.arrival.camera();
    e.map_action(MapAction::SetArrival, Rect::default());
    click_action(&mut e, Action::Terrain);
    click_action(&mut e, Action::Tool(Tool::Sculpt(Shape::Water)));
    click_plan_tile(&mut e, [-3, 7]);
    input(&mut e, Number::Water, "2.25");
    click_action(&mut e, Action::Water(water::Edit::Apply));
    let mut loaded = Editor::new();
    loaded.load(&e.encode()).unwrap();
    assert_eq!(loaded.map().water, reference.water);
    assert_eq!(loaded.map().arrival, reference.arrival);
    assert_eq!(loaded.map().terrain, reference.terrain);
    assert_eq!(loaded.map().sections, reference.sections);
    assert_eq!(loaded.map().bridge_at([0, 7]).unwrap().length(), 5);
    for (l, cells) in reference.layers() {
        let actual = loaded.map().layer(l);
        assert_eq!(actual.len(), cells.len());
        for (p, c) in cells {
            assert_eq!(actual.get(p), Some(c), "Floor {l}, {p:?}");
        }
    }
}

// Read the example as a plan. All writes go through the tools the editor uses.
// Group painting by storey to avoid recording hundreds of undo snapshots.
#[test]
fn rebuild_starter_from_blank_with_editor_tools() {
    let target = Project::starter();
    let mut e = Editor::new();
    e.new_blank_project();
    let r = rect(0., 0., 490., 30.);
    for (idx, m) in target.maps.iter().enumerate() {
        if idx > 0 {
            click_action(&mut e, Action::Add);
        }
        if m.name == "Crypt" {
            click_action(&mut e, Action::MapSettings(MapAction::Toggle));
            click_action(&mut e, Action::MapSettings(MapAction::Page(Page::Ceilings)));
            choose_tile(&mut e, WALL);
            click_action(
                &mut e,
                Action::Floor(FloorAction::Ceiling(ceiling::Edit::Pattern(-1))),
            );
            click_action(&mut e, Action::MapSettings(MapAction::Toggle));
        }
        e.map_action(MapAction::Rename, r);
        e.key(&m.name);
        e.key("Enter");
        if idx == 0 {
            e.map_action(MapAction::Valley, r);
        } else {
            for (level, cells) in m.layers() {
                e.floor_action(FloorAction::Add(level));
                e.begin();
                e.tool = Tool::Paint;
                for (&p, c) in cells {
                    if c.wing.is_some() {
                        continue;
                    }
                    e.choose(c.floor);
                    e.paint(p);
                    if c.surface.height == 22 && c.surface.incline.is_none() {
                        e.build_region(Build::Hall, p, p)
                    }
                    if let Some(wall) = c.wall {
                        e.choose(wall);
                        e.paint(p);
                    }
                    if let Some(id) = c.object {
                        e.choose(id);
                        e.paint(p);
                    }
                }
                e.commit();
                e.map_panel = false;
                for (&p, c) in cells {
                    if c.object.is_some_and(|id| e.lib.rotatable_prop(id)) && c.heading != 4 {
                        e.select(p);
                        for _ in 0..((c.heading + 4) % 8) / 2 {
                            click_action(&mut e, Action::Direction(direction::Edit::Face(2)));
                        }
                    }
                }
                if m.name == "Crypt" && level == 0 {
                    e.mode = Mode::Plan;
                    click_action(&mut e, Action::Floor(FloorAction::Toggle));
                    click_action(
                        &mut e,
                        Action::Floor(FloorAction::Page(FloorPage::Building)),
                    );
                    click_plan_tile(&mut e, [0, -4]);
                    click_action(&mut e, Action::Floor(FloorAction::Frame(Entrance::Arch)));
                    for _ in 0..2 {
                        click_action(&mut e, Action::Floor(FloorAction::Width(1)));
                    }
                    click_action(&mut e, Action::Floor(FloorAction::Toggle));
                }
                for (&p, c) in cells {
                    let Some(lamp) = c.light else { continue };
                    e.select(p);
                    if !e.light_panel {
                        click_action(&mut e, Action::LightPanel);
                    }
                    if e.light.radius != lamp.radius {
                        input(&mut e, Number::LightRadius, lamp.radius);
                    }
                    if e.light.intensity != lamp.intensity {
                        input(&mut e, Number::LightIntensity, lamp.intensity);
                    }
                    for _ in 0..lamp.tint {
                        click_action(&mut e, Action::Tint);
                    }
                    if e.light.flicker != lamp.flicker {
                        click_action(&mut e, Action::Flicker);
                    }
                }
            }
            for (level, cells) in m.layers() {
                e.floor_action(FloorAction::Switch(level));
                for (&p, c) in cells {
                    if let Some(f) = c.surface.incline
                        && c.surface.lift == 0
                    {
                        e.floor_action(FloorAction::Direction(f.direction));
                        e.build_region(if f.stairs { Build::Stairs } else { Build::Ramp }, p, p);
                        e.commit();
                    }
                }
            }
        }
        e.camera = m.arrival.camera();
        e.map_action(MapAction::SetArrival, r);
        let v = m.visual;
        if let Some(id) = v.style {
            if id == 5 {
                e.map_panel = true;
                e.map_action(MapAction::Edit, r);
                let a = target.styles.get(id);
                e.style_action(StyleAction::Duplicate, r);
                e.style_action(StyleAction::Rename, r);
                e.key(&a.name);
                e.key("Enter");
                for (&k, &value) in &a.settings().values {
                    let section = if Style::FirstLight.controls(true).contains(&k) {
                        Section::Atmosphere
                    } else {
                        Section::Rendering
                    };
                    click_action(&mut e, Action::Inspect(StyleAction::Section(section)));
                    input(&mut e, Number::Control(k), value);
                }
                click_action(
                    &mut e,
                    Action::Inspect(StyleAction::Section(Section::Rendering)),
                );
                for (&i, &col) in &a.settings().inks {
                    click_action(&mut e, Action::Inspect(StyleAction::Ink(i)));
                    input(&mut e, Number::Hex, format!("#{col:06X}"));
                }
                e.style_action(StyleAction::Apply, r);
            } else {
                for _ in 0..=id {
                    e.map_action(MapAction::Style(1), r);
                }
            }
        }
        e.map_action(MapAction::Kind(v.entry.kind), r);
        if v.entry.color != 0 {
            e.map_action(MapAction::Color(v.entry.color), r);
        }
        e.mouse[0] = (v.entry.duration_ms - 100) as f32 / 10.;
        e.map_action(MapAction::Duration, r);
        e.release();
        assert_eq!(e.map().visual, v, "{}", m.name);
        assert_eq!(e.map().arrival, m.arrival);
    }
    let mut bindings = vec![];
    for (i, m) in target.maps.iter().enumerate() {
        e.switch_map(i);
        for (&p, c) in &m.cells {
            if let Some(b) = c.binding {
                bindings.push((b.placement, i, p, b.behavior));
            }
            if let Some(g) = c.gate {
                e.select(p);
                for _ in 0..5 {
                    e.map_action(MapAction::Link(1), r);
                    if e.cells()[&p].gate.is_some_and(|t| t.map == g.map) {
                        break;
                    }
                }
                if g.walk_in {
                    e.map_action(MapAction::WalkIn, r);
                }
                if let Some(a) = g.arrival {
                    e.map_panel = true;
                    e.map_action(MapAction::Page(Page::Landing), r);
                    for j in 0..2 {
                        input(&mut e, Number::Coordinate(j), a.point[j]);
                    }
                    for _ in 0..4 {
                        if e.cells()[&p].gate.unwrap().arrival.unwrap().facing == a.facing {
                            break;
                        }
                        e.map_action(MapAction::Landing(3, 1), r);
                    }
                }
                assert_eq!(e.cells()[&p].gate, c.gate);
            }
        }
    }
    bindings.sort();
    for (_, i, p, b) in bindings {
        e.switch_map(i);
        e.map_panel = false;
        e.select(p);
        for _ in 0..6 {
            click_action(&mut e, Action::Behavior(1));
            if e.cells()[&p].binding.is_some_and(|t| t.behavior == b) {
                break;
            }
        }
    }
    // Blank projects don't include the Crypt's toll or directions.
    use crate::rpg_rules::{
        behavior::{Output, OutputPort},
        encounter::Trigger,
    };
    use encounter::Field;
    use events::Command as C;
    let t = Trigger::Interact;
    e.switch_map(1);
    e.select([0, -7]);
    e.events.layer = events::Layer::Object;
    e.event_command(C::Delete(t, 1));
    for (node, kind) in [(0, graph::Kind::Drain), (1, graph::Kind::Say)] {
        e.event_command(C::Append(
            t,
            OutputPort {
                node,
                output: Output::Next,
            },
        ));
        e.event_command(C::Insert(kind));
    }
    e.edit_rule(Field::Drain(3, t, 1), 5);
    e.commit_rule_text(
        Field::Dialogue(3, t, 2),
        "The brass key fits the east door.",
    );
    e.commit_rule_text(Field::Operand(4, t, 1), "Need a lantern for the crypt?");
    let mut reopened = Editor::new();
    reopened.load(&e.encode()).unwrap();
    for (map, m) in reopened.state.project.maps.iter().zip(&target.maps) {
        for (level, cells) in m.layers() {
            assert_eq!(map.layer(level).len(), cells.len());
            for (p, c) in cells {
                assert_eq!(map.layer(level).get(p), Some(c), "{} {level} {p:?}", m.name);
            }
        }
    }
    // Opening the graph saves its automatically calculated node positions.
    let event = reopened
        .state
        .project
        .rules
        .behaviors
        .get_mut(&3)
        .unwrap()
        .events
        .get_mut(&t)
        .unwrap();
    event.positions.clear();
    assert_eq!(*event, target.rules.behaviors[&3].events[&t]);
    assert!(reopened.state.project == target);
}

#[test]
fn bridge_from_pointer_strokes_is_walkable_above_and_below() {
    let mut e = Editor::new();
    e.mode = Mode::Plan;
    let drag = |e: &mut Editor, x, y, u, v| stroke(e, [x, y], [u, v]);
    click_action(&mut e, Action::Add);
    click_action(&mut e, Action::MapSettings(MapAction::Toggle));
    click_action(&mut e, Action::MapSettings(MapAction::Outdoors(true)));
    click_action(&mut e, Action::MapSettings(MapAction::Toggle));
    e.key("r");
    drag(&mut e, -3., -3., 3., 3.);
    click_action(&mut e, Action::Terrain);
    click_action(&mut e, Action::Tool(Tool::Sculpt(Shape::Raise)));
    for (a, hi) in [(Adjust::Radius, false), (Adjust::Strength, true)] {
        e.compose([1152, 740], 1., [0.; 3]);
        let b = e
            .hits
            .iter()
            .find(|h| h.action == Action::TerrainSetting(a))
            .unwrap()
            .rect;
        e.motion([if hi { b.right() - 1. } else { b.x + 1. }, b.cy()]);
        e.press(false);
        e.release();
    }
    assert_eq!((e.sculpt.strength, e.sculpt.radius), (1., 1));
    for z in [-3., 3.] {
        for _ in 0..3 {
            drag(&mut e, -3., z, 3., z);
        }
    }
    assert_eq!(e.map().terrain.patch([0, 3]).0, [3.; 4]);
    click_action(&mut e, Action::Terrain);
    click_action(&mut e, Action::Floor(FloorAction::Toggle));
    click_action(&mut e, Action::Floor(FloorAction::Page(FloorPage::Floors)));
    click_action(&mut e, Action::Floor(FloorAction::Paint(Build::Opening)));
    for z in [-2., 2.] {
        drag(&mut e, -1., z, 1., z);
    }
    assert_eq!(e.cells().len(), 43);
    click_action(&mut e, Action::Floor(FloorAction::Add(1)));
    click_action(&mut e, Action::Floor(FloorAction::Paint(Build::Deck)));
    drag(&mut e, -1., -2., 1., 2.);
    assert_eq!(e.cells().len(), 15);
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

pub(super) fn stroke(e: &mut Editor, from: [f32; 2], to: [f32; 2]) {
    e.compose([1152, 740], 1., [0.; 3]);
    e.motion(e.plan.xy(from[0], from[1]));
    assert_eq!(e.hit().unwrap().action, Action::Plan);
    e.press(false);
    e.motion(e.plan.xy(to[0], to[1]));
    e.release();
}

#[test]
fn authoring_edges_corner_and_timber_with_pointer() {
    let mut e = Editor::new();
    assert_eq!(e.shortcut('n', true), Some(Command::Blank));
    assert_eq!(e.shortcut('n', false), None);
    assert_eq!(e.launch, Some(Launch::Project));
    e.key("Escape");
    e.new_blank_project();
    let map = Action::MapSettings;
    let floor = Action::Floor;
    click_action(&mut e, map(MapAction::Toggle));
    click_action(&mut e, map(MapAction::Outdoors(true)));
    click_action(&mut e, map(MapAction::Toggle));
    stroke(&mut e, [-3., -3.], [3., 3.]);
    click_action(&mut e, Action::Terrain);
    click_action(&mut e, Action::Tool(Tool::Sculpt(Shape::Corner)));
    stroke(&mut e, [-1.5, -1.5], [-1.5, -1.5]);
    input(&mut e, Number::Height([-1, -1]), "-0.1875");
    assert_eq!(e.map().terrain.get([-1, -1]), -0.1875);
    e.history(false);
    assert_eq!(e.map().terrain.get([-1, -1]), 0.);
    click_action(&mut e, floor(FloorAction::Toggle));
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Edges)));
    click_action(&mut e, floor(FloorAction::Direction(1)));
    for b in [
        Boundary::Fence,
        Boundary::Rail,
        Boundary::LowWall,
        Boundary::Open,
        Boundary::Auto,
    ] {
        click_action(&mut e, floor(FloorAction::Paint(Build::Edge(b))));
        stroke(&mut e, [-1., -2.], [0., 2.]);
        assert_eq!(e.cells()[&[0, 0]].edges[1].kind(), b);
        assert_eq!(e.cells()[&[-1, 0]].edges[1].kind(), Boundary::Auto);
        assert_eq!(e.map().barrier(0, [1, 0], [0, 0]), b.solid());
        e.camera = Default::default();
        for i in 1..=10 {
            e.walk_to(i as f32 / 10., 0.);
        }
        assert_eq!(e.camera.point()[0], i32::from(!b.solid()));
    }
    click_action(&mut e, floor(FloorAction::Paint(Build::Wall)));
    e.key("/");
    e.type_query("#252");
    click_action(&mut e, Action::Brush(TIMBER));
    stroke(&mut e, [-2., -3.], [2., -1.]);
    assert_eq!(e.cells()[&[-2, -3]].wall, Some(TIMBER));
    assert!(!e.map().editable_corner([-2, -3]));
    click_action(&mut e, floor(FloorAction::Toggle));
    e.key("/");
    e.key("Escape");
    e.key("/");
    e.type_query("#389");
    click_action(&mut e, Action::Brush(art::OAK_DOOR));
    click_plan_tile(&mut e, [0, -1]);
    click_action(&mut e, floor(FloorAction::Toggle));
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Building)));
    click_plan_tile(&mut e, [0, -1]);
    for key in [
        Detail::Entrance,
        Detail::Facing,
        Detail::Height,
        Detail::Roof,
        Detail::Windows,
        Detail::Sign,
    ] {
        click_action(&mut e, floor(FloorAction::Appearance(key, -1)));
    }
    let mut saved = Editor::new();
    saved.load(&e.encode()).unwrap();
    assert_eq!(
        saved.cells()[&[0, -1]].facade,
        Facade {
            entrance: Entrance::Timber,
            facing: Some(3),
            roof: Roof::None,
            rise: -1,
            windows: Feature::Off,
            sign: Feature::Off,
            ..Default::default()
        }
    );
}

#[test]
fn authoring_light_precision() {
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Plan;
    e.light_panel = true;
    input(&mut e, Number::LightRadius, "7");
    input(&mut e, Number::LightIntensity, "1.45");
    let p = e.selected.unwrap();
    assert_eq!(e.cells()[&p].light.unwrap().intensity, 1.45);
    e.history(false);
    assert_eq!(e.cells()[&p].light.unwrap().radius, 7.);
    assert_eq!(e.cells()[&p].light.unwrap().intensity, 1.);
}

#[test]
fn authoring_manage_links_and_undo() {
    let mut e = Editor::new();
    e.mode = Mode::Plan;
    let map = |e: &mut Editor, a| click_action(e, Action::MapSettings(a));
    use MapAction::*;
    map(&mut e, Toggle);
    map(&mut e, Page(travel::Page::Manage));
    map(&mut e, Page(travel::Page::ConfirmDelete));
    map(&mut e, Delete);
    assert_eq!(e.state.project.maps.len(), 5);
    map(&mut e, Page(travel::Page::Manage));
    map(&mut e, Order(1));
    assert_eq!(e.state.map, 1);
    assert_eq!(e.map().name, "Overland");
    map(&mut e, Page(travel::Page::Main));
    map(&mut e, Mark);
    click_action(&mut e, Action::Map(0));
    e.key("v");
    click_plan_tile(&mut e, [0, 8]);
    map(&mut e, Toggle);
    map(&mut e, Page(travel::Page::Landing));
    map(&mut e, UseMark);
    let landing = |e: &Editor| e.cells()[&[0, 8]].gate.unwrap().arrival;
    assert_eq!(landing(&e), Some(e.state.project.maps[1].arrival));
    map(&mut e, DefaultArrival);
    assert_eq!(landing(&e), None);
    e.history(false);
    assert!(landing(&e).is_some());
    click_action(&mut e, Action::Add);
    if !e.map_panel {
        map(&mut e, Toggle);
    }
    map(&mut e, Page(travel::Page::Manage));
    map(&mut e, Valley);
    assert!(e.map().visual.outdoors);
    for p in [[6, 2], [4, -1], CRYPT_GATE] {
        assert_eq!(e.cells()[&p].object, Some(art::OAK_DOOR));
        assert!(e.cells()[&p].gate.is_none());
    }
    e.history(false);
    assert!(e.cells().is_empty());
    map(&mut e, Page(travel::Page::Manage));
    map(&mut e, Page(travel::Page::ConfirmDelete));
    map(&mut e, Delete);
    assert_eq!(e.state.project.maps.len(), 5);
    e.history(false);
    assert_eq!(e.state.project.maps.len(), 6);
}

#[test]
fn opening_width_controls_both_leaves_and_the_whole_threshold() {
    let mut e = Editor::crypt_fixture();
    let p = [0, -4];
    e.opened.clear();
    e.camera.y = -3.;
    for x in [-1, 1] {
        e.camera.x = x as f32;
        assert_eq!(e.interaction_ahead(), Some(p));
        assert!((-1..=1).all(|x| !e.passable([x, -4])));
        e.interact();
        assert!((-1..=1).all(|x| e.passable([x, -4])));
        assert!(!e.map().barrier(0, [x, -4], p));
        assert!(e.map().barrier(0, [x, -4], [2 * x, -4]));
        e.interact();
    }
}

#[test]
fn opening_from_a_wall_can_stand_alone_and_restores_both_sides() {
    use FloorAction::*;
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Plan;
    let p = [2, 0];
    let south = [2, 1];
    let north = [2, -1];
    let wall = Cell {
        wall: Some(WALL),
        ..Cell::default()
    };
    for q in [p, south, north] {
        e.cells_mut().insert(q, wall);
    }
    let floor = |e: &mut Editor, a| click_action(e, Action::Floor(a));
    floor(&mut e, Toggle);
    floor(&mut e, Page(FloorPage::Building));
    click_plan_tile(&mut e, p);
    floor(&mut e, Frame(Entrance::Lintel));
    floor(&mut e, Appearance(Detail::Facing, 1));
    floor(&mut e, Appearance(Detail::Facing, 1));
    floor(&mut e, Width(1));
    assert_eq!(opening::anchor(e.cells(), south), p);
    assert_eq!(e.cells()[&north], wall);
    click_plan_tile(&mut e, south);
    assert_eq!(e.selected, Some(p));
    floor(&mut e, Width(1));
    floor(&mut e, Frame(Entrance::Arch));
    assert!(e.passable(north) && e.passable(south) && e.passable(p));
    assert_eq!(e.cells()[&p].object, None);
    floor(&mut e, Width(-1));
    assert_eq!(e.cells()[&north], wall);
    e.history(false);
    assert_eq!(opening::width(e.cells(), p), 3);
    let mut loaded = Editor::new();
    loaded.load(&e.encode()).unwrap();
    loaded.switch_map(1);
    loaded.brush = 389;
    loaded.tool = Tool::Paint;
    loaded.paint(p);
    assert!(!loaded.passable(north));
    loaded.tool = Tool::Erase;
    loaded.paint(p);
    assert_eq!(opening::width(loaded.cells(), p), 3);
    assert!(loaded.passable(north));
    loaded.paint(p);
    assert_eq!(loaded.cells()[&south], wall);
    assert_eq!(loaded.cells()[&north], wall);
    assert_eq!(loaded.cells()[&p].wall, None);
}

#[test]
fn opening_keeps_the_link_when_widened_or_removed() {
    let mut e = Editor::crypt_fixture();
    let door = [0, -4];
    let mut gate = e.cells()[&[0, 8]].gate.unwrap();
    gate.walk_in = true;
    e.cells_mut().get_mut(&door).unwrap().gate = Some(gate);
    e.select(door);
    e.set_frame(Entrance::Plain);
    assert_eq!(e.cells()[&door].gate, Some(gate));
    assert!(!e.cells().contains_key(&[1, -4]));
    e.cells_mut().get_mut(&door).unwrap().facade.entrance = Entrance::Auto;
    e.set_frame(Entrance::Plain);
    assert_eq!(e.cells()[&door].object, Some(389));
    e.set_frame(Entrance::Lintel);
    e.change_width(1);
    e.play();
    e.camera.x = 1.;
    e.camera.y = -3.;
    e.walk_to(1., -3.4);
    assert_eq!(e.map().id, gate.map);
}

#[test]
fn opening_cannot_overwrite_an_occupied_cell() {
    let mut e = Editor::crypt_fixture();
    let p = [0, -4];
    e.select(p);
    e.change_width(-1);
    e.change_width(-1);
    e.cells_mut().insert(
        [1, -4],
        Cell {
            object: Some(TORCH),
            ..Cell::default()
        },
    );
    let before = e.encode();
    e.change_width(1);
    assert_eq!(e.encode(), before);
}

#[test]
#[ignore]
fn render_authoring_materials() {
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
    let mut crypt = Editor::crypt_fixture();
    crypt.mode = Mode::Mixed;
    crypt.center = [0., -4.];
    crypt.zoom = 1.5;
    crypt.floor_action(FloorAction::Toggle);
    crypt.floor_action(FloorAction::Page(FloorPage::Building));
    crypt.select([0, -4]);
    capture(&mut crypt, "openings");
    let mut e = Editor::new();
    write_plans(&e);
    e.mode = Mode::Three;
    e.camera = Camera {
        y: 2.,
        yaw: std::f32::consts::FRAC_PI_2,
        pitch: 0.16,
        ..Default::default()
    };
    e.floor_action(FloorAction::Toggle);
    e.floor_action(FloorAction::Page(FloorPage::Building));
    e.mode = Mode::Three;
    e.select([6, 2]);
    e.camera.y = 3.25;
    e.camera.x = -1.55;
    e.camera.yaw = 1.16;
    e.camera.pitch = 0.1;
    e.floor_action(FloorAction::Page(FloorPage::Houses));
    e.mode = Mode::Three;
    e.center = [5., 2.];
    e.zoom = 2.2;
    capture(&mut e, "timber-house");

    use materials::Slot;
    e.floor_action(FloorAction::Page(FloorPage::Houses));
    for (slot, id) in [(Slot::Roof, 113), (Slot::Gable, 115)] {
        e.floor_action(FloorAction::Material(slot));
        e.use_material(Some(id));
    }
    e.floor_action(FloorAction::Page(FloorPage::Materials));
    e.mode = Mode::Three;
    for (slot, id) in [
        (Slot::Door, 390),
        (Slot::Trim, 223),
        (Slot::Window, 155),
        (Slot::Sign, 427),
    ] {
        e.floor_action(FloorAction::Material(slot));
        e.use_material(Some(id));
    }
    capture(&mut e, "house-materials");
    e.floor_action(FloorAction::Page(FloorPage::Edges));
    e.floor_action(FloorAction::Direction(1));
    let fence = Build::Edge(Boundary::Fence);
    e.floor_action(FloorAction::Paint(fence));
    for (slot, id) in [(Slot::Posts, 211), (Slot::Boards, 207)] {
        e.floor_action(FloorAction::Material(slot));
        e.use_material(Some(id));
    }
    for z in [0, 3] {
        e.build_region(fence, [3, z], [3, z + 1]);
    }
    e.commit();
    e.camera.x = 0.;
    e.camera.y = 2.;
    e.camera.yaw = std::f32::consts::FRAC_PI_2;
    e.camera.pitch = 0.10;
    capture(&mut e, "fencing");
    e.close_floors();
    e.mode = Mode::Plan;
    e.switch_map(1);
    e.select([0, 8]);
    e.map_panel = true;
    e.map_page = Page::Landing;
    capture(&mut e, "door-landing");

    // Replay the drag just before release on the starter site.
    let mut preview = Editor::new();
    preview.mode = Mode::Three;
    preview.state.project.perspective = Perspective::Isometric;
    preview.camera.x = 4.;
    preview.camera.y = 1.35;
    preview.view_zoom = 1.03;
    preview.floor_action(FloorAction::Toggle);
    capture(&mut preview, "build-tools");
    preview.inset_size = Some([332., 357.]);
    preview.center = [5.5, 0.4];
    preview.zoom = 2.98;
    preview.floor_action(FloorAction::Page(FloorPage::Houses));
    preview.select([3, -2]);
    capture(&mut preview, "tavern-edit-wing");
    preview.motion(preview.plan.xy(1.5, -2.5));
    preview.press(false);
    preview.motion(preview.plan.xy(2.5, -2.5));
    capture(&mut preview, "tavern-resize-wing");
    assert_eq!(
        preview
            .site_preview
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap()
            .0
            .roof_partner(0),
        Some(1)
    );
    preview.key("Escape");
    preview.release();
    let wing = preview.map_mut().sections.pop().unwrap();
    for p in wing.points() {
        let c = preview.map_mut().cells.get_mut(&p).unwrap();
        *c = Cell {
            floor: c.floor,
            ..Default::default()
        };
    }
    preview.direction = 0;
    preview.floor_action(FloorAction::Page(FloorPage::Houses));
    preview.select([6, 1]);
    preview.site_action(construction::Edit::Start(construction::Kind::Wing));
    preview.compose([1472, 920], 1.1, [0.; 3]);
    preview.motion(preview.plan.xy(2., -4.));
    preview.press(false);
    preview.motion(preview.plan.xy(5., -1.));
    capture(&mut preview, "tavern-add-wing");
    assert!(preview.site_preview.as_ref().unwrap().result.is_ok());
    preview.release();
    assert_eq!(preview.map().roof_partner(0), Some(1));
}

fn write_plans(e: &Editor) {
    use std::fmt::Write;
    let mut out = String::from(
        "ELDIRON   /   FIRST LIGHT                             STARTER PLANS

Use Tiles and search by #number. North is up. X increases to the right,
Z down. Each grid shows the underlying floor before walls and objects.
A dot leaves a hole. Each grid has its own key.

Overland comes from Map > Manage > Build Overland valley. Link all three
doors after adding the interiors. For a hand-built valley, start with
one solid outdoor room. Enter heights before drawing the bridge.
In Build > Bridges, set Width to 3 and drag from (0,10) to (0,4).
The deck and bank cuts are automatic. Click the span to edit it.
In Terrain > Water click (-3,7), enter level 2.25 and Apply. The water
reaches the open ends of the canyon and stays below the bridge.
Turn on Auto rock on cliffs in Terrain > Paint and use Radius 1 for the grid.
Before props, open Build > Houses > Draw house. Face N, solid exterior.
Draw (6,-4) to (9,4). Add wing from (2,-4) to (5,-1) for one L-shaped roof.
Use Roof #105. Add door at (6,2) and (4,-1). The #252 walls and these two
doors in the list are already part of the house.
In Crypt, choose Map > Ceilings, tile #171 and No beams.
After placing the door at (0,-4), choose Build > Doors & arches > Arch.
Press + twice to cut a three-tile opening centered on that door.
On Tavern Ground, apply Double height only to the main hall (-6,-6) to (6,5).
Keep the cask room (-12,0) to (-8,4) and passage (-7,4) at normal height.
Build the gallery and basement first. Add stairs at (-4,0) and (-3,0)
on Ground and a ramp at (5,4) on Floor -1, all heading north.

Lights give radius, intensity, tint and flicker. Bind numbered events
in order using Select. See the guide for styles and transitions.
",
    );
    let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let dir = |a: Arrival| ["N", "E", "S", "W"][a.facing as usize];
    let project = &e.state.project;
    for m in &project.maps {
        let a = m.arrival;
        writeln!(out,"\n====================================================================\n{}     Arrival ({}, {}) facing {}\n",m.name,a.point[0],a.point[1],dir(a)).unwrap();
        let [left, top, right, bottom] = m.bounds();
        if !m.terrain.is_empty() {
            writeln!(out,"Ground corner heights in tiles. Enter the values along each row.\nThe first column is Z. Column headers show X.").unwrap();
            for start in (left..=right + 1).step_by(8) {
                let end = (start + 7).min(right + 1);
                write!(out, "\n   Z ").unwrap();
                for x in start..=end {
                    write!(out, "{x:>8}").unwrap();
                }
                out.push('\n');
                for z in top..=bottom + 1 {
                    write!(out, "{z:>4} ").unwrap();
                    for x in start..=end {
                        write!(out, "{:>8}", m.terrain.get([x, z])).unwrap();
                    }
                    out.push('\n');
                }
            }
            out.push('\n');
        }
        for (l, cells) in m.layers() {
            let ids = cells.values().map(|c| c.floor).collect::<BTreeSet<_>>();
            writeln!(
                out,
                "Floor {l:+}     X = {left} through {right}     Z = {top} through {bottom}"
            )
            .unwrap();
            for (&id, &letter) in ids.iter().zip(letters) {
                writeln!(
                    out,
                    "  {}    #{id} {}",
                    letter as char,
                    e.lib.brush(id).name
                )
                .unwrap();
            }
            write!(out, "\n   Z   ").unwrap();
            for x in left..=right {
                write!(out, "{}", if x == 0 { '|' } else { ' ' }).unwrap();
            }
            writeln!(out, "  | marks X = 0").unwrap();
            for z in top..=bottom {
                write!(out, "{z:>4}   ").unwrap();
                for x in left..=right {
                    out.push(
                        cells
                            .get(&[x, z])
                            .filter(|c| c.wing.is_none())
                            .map_or('.', |c| {
                                letters[ids.iter().position(|&f| f == c.floor).unwrap()] as char
                            }),
                    );
                }
                out.push('\n');
            }
            writeln!(out, "\n   X    Z      Brush and properties").unwrap();
            for (&[x, z], c) in cells {
                for id in [c.wall, c.object].into_iter().flatten() {
                    write!(out, "{x:>4} {z:>4}      #{id} {}", e.lib.brush(id).name).unwrap();
                    if c.wall.is_some() {
                        out.push_str("  (wall)");
                    }
                    if c.object.is_some_and(|id| e.lib.rotatable_prop(id)) && c.heading != 4 {
                        write!(out, "  /  faces {}", direction::COMPASS[c.heading as usize])
                            .unwrap();
                    }
                    if let Some(a) = c.light {
                        write!(
                            out,
                            "  /  {}  {}  {}  {}",
                            a.radius,
                            a.intensity,
                            ["amber", "cyan", "purple", "green"][a.tint],
                            if a.flicker { "flicker" } else { "steady" }
                        )
                        .unwrap();
                    }
                    if let Some(b) = c.binding {
                        write!(
                            out,
                            "  /  {}. {}",
                            b.placement, project.rules.behaviors[&b.behavior].prompt
                        )
                        .unwrap();
                    }
                    if let Some(g) = c.gate {
                        write!(
                            out,
                            "  ->  {}",
                            project.maps[project.index(g.map).unwrap()].name
                        )
                        .unwrap();
                        if let Some(a) = g.arrival {
                            write!(out, " ({}, {}) {}", a.point[0], a.point[1], dir(a)).unwrap();
                        }
                        if g.walk_in {
                            out.push_str("  (walk in)");
                        }
                    }
                    out.push('\n');
                }
            }
            out.push('\n');
        }
    }
    std::fs::write("target/starter-plans.txt", out.trim_end().to_owned() + "\n").unwrap();
}

pub(super) fn choose_tile(e: &mut Editor, id: BrushId) {
    e.key("/");
    e.key("Escape");
    e.key("/");
    e.type_query(&format!("#{id}"));
    click_action(e, Action::Brush(id));
}

#[test]
fn material_edits_keep_the_door_and_target_one_entrance() {
    use materials::Slot;
    let mut e = Editor::new();
    let floor = Action::Floor;
    e.mode = Mode::Plan;
    let p = [6, 2];
    let gate = e.cells()[&p].gate;
    click_action(&mut e, floor(FloorAction::Toggle));
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Building)));
    click_plan_tile(&mut e, p);
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Houses)));
    for (slot, id) in [(Slot::Roof, 113), (Slot::Gable, 115)] {
        click_action(&mut e, floor(FloorAction::Material(slot)));
        choose_tile(&mut e, id);
        assert_eq!(e.current_material(), Some(id));
    }
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Tools)));
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Building)));
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Materials)));
    for (slot, id) in Slot::HOUSE
        .into_iter()
        .zip([390, 113, 115, 177, 207, 211, 155, 115, 427, 223, 105, 113])
        .filter(|(slot, _)| !matches!(slot, Slot::Roof | Slot::Gable))
    {
        click_action(&mut e, floor(FloorAction::Material(slot)));
        if slot == Slot::Door {
            choose_tile(&mut e, 113);
            assert_eq!(e.cells()[&p].object, Some(389));
        }
        choose_tile(&mut e, id);
        assert_eq!(slot.on_door(&e.cells()[&p]), Some(id));
        assert_eq!(e.artwork_target(), (id, 0));
        assert_eq!(e.selected, Some(p));
        assert_eq!(e.cells()[&p].gate, gate);
        assert_eq!(e.tool, Tool::Select);
    }
    let image = e.copy();
    e.paste(image);
    assert_eq!(e.state.project.art.last().unwrap().brush, 113);
    e.history(false);
    click_action(&mut e, floor(FloorAction::PaneLight));
    let c = e.cells()[&p];
    assert!(!c.facade.tiles.lit);
    assert_eq!(e.cells()[&CRYPT_GATE].facade, Facade::default());
    let mut loaded = Editor::new();
    loaded.load(&e.encode()).unwrap();
    assert_eq!(loaded.cells()[&p], c);
    click_action(&mut e, floor(FloorAction::ResetTiles));
    assert_eq!(e.cells()[&p].facade.tiles.arch, WALL);
    assert_eq!(e.map().section(p).unwrap().tiles.roof, 113);
    e.history(false);
    assert_eq!(e.cells()[&p], c);
    click_action(&mut e, floor(FloorAction::Material(Slot::Arch)));
    click_action(&mut e, floor(FloorAction::ResetTiles));
    assert_eq!(e.cells()[&p].facade.tiles, HouseTiles::default());
    assert_eq!(e.cells()[&p].object, Some(390));
    assert_eq!(e.cells()[&p].gate, gate);
    e.switch_map(1);
    let old = e.cells()[&[6, 0]].binding;
    e.select([6, 0]);
    e.floor_action(FloorAction::Material(Slot::Door));
    choose_tile(&mut e, 390);
    assert_eq!(e.cells()[&[6, 0]].binding, old);
    assert!(old.is_some());
}

#[test]
fn material_edge_brush_samples_the_far_side_and_paints_independent_runs() {
    use materials::Slot;
    let mut e = Editor::new();
    let floor = Action::Floor;
    e.new_blank_project();
    stroke(&mut e, [-3., -3.], [3., 3.]);
    click_action(&mut e, floor(FloorAction::Toggle));
    click_action(&mut e, floor(FloorAction::Page(FloorPage::Edges)));
    click_action(&mut e, floor(FloorAction::Direction(1)));
    for (i, b) in [
        Boundary::Fence,
        Boundary::Rail,
        Boundary::Auto,
        Boundary::LowWall,
    ]
    .into_iter()
    .enumerate()
    {
        let x = i as i32 - 2;
        click_action(&mut e, floor(FloorAction::Paint(Build::Edge(b))));
        let t = EdgeTiles {
            posts: if b == Boundary::LowWall { 115 } else { 113 },
            boards: 115,
        };
        if b != Boundary::LowWall {
            click_action(&mut e, floor(FloorAction::Material(Slot::Posts)));
            choose_tile(&mut e, t.posts);
        }
        click_action(
            &mut e,
            floor(FloorAction::Material(if b == Boundary::LowWall {
                Slot::Block
            } else {
                Slot::Boards
            })),
        );
        choose_tile(&mut e, t.boards);
        stroke(&mut e, [x as f32, -2.], [x as f32, 2.]);
        let expected = CellEdge::new(b, t);
        assert_eq!(e.cells()[&[x, 1]].edges[1], expected);
        assert_eq!(e.map().barrier(0, [x, 0], [x + 1, 0]), b.solid());
        click_action(&mut e, floor(FloorAction::ResetTiles));
        click_plan_tile(&mut e, [x, 1]);
        assert_eq!(e.cells()[&[x, 1]].edges[1], CellEdge::Plain(b));
        assert_eq!(e.cells()[&[x, 0]].edges[1], expected);
        click_action(&mut e, floor(FloorAction::Direction(3)));
        click_action(&mut e, floor(FloorAction::SampleEdge));
        click_plan_tile(&mut e, [x + 1, 0]);
        assert_eq!(e.materials.tiles(b), t);
        click_plan_tile(&mut e, [x + 1, 1]);
        assert_eq!(e.cells()[&[x + 1, 1]].edges[3], expected);
        assert_eq!(e.cells()[&[x, 1]].edges[1], CellEdge::default());
        e.history(false);
        assert_eq!(e.cells()[&[x, 1]].edges[1], CellEdge::Plain(b));
        e.history(true);
        click_action(&mut e, floor(FloorAction::Direction(1)));
    }
    let mut loaded = Editor::new();
    loaded.load(&e.encode()).unwrap();
    assert_eq!(loaded.cells(), e.cells());
    e.cells_mut().get_mut(&[0, 0]).unwrap().edges[2] = CellEdge::new(
        Boundary::Rail,
        EdgeTiles {
            posts: u32::MAX,
            boards: 105,
        },
    );
    assert!(loaded.load(&e.encode()).is_err());
}

#[test]
fn ceiling_tools_round_trip_and_reject_bad_tiles() {
    use ceiling::{Beams, Edit::*};
    let mut e = Editor::new();
    e.new_blank_project();
    stroke(&mut e, [-4., -4.], [4., 4.]);
    let floor = Action::Floor;
    let edit = |e| floor(FloorAction::Ceiling(e));
    click_action(&mut e, Action::MapSettings(MapAction::Toggle));
    click_action(&mut e, Action::MapSettings(MapAction::Page(Page::Ceilings)));
    choose_tile(&mut e, WALL);
    click_action(&mut e, edit(Height(1)));
    click_action(&mut e, edit(Direction));
    click_action(&mut e, edit(Spacing(1)));
    click_action(&mut e, edit(Slot(true)));
    choose_tile(&mut e, 392);
    let style = e.map().ceiling;
    assert_eq!(style.finish.tile, WALL);
    assert_eq!(style.finish.beam_tile, 392);
    e.history(false);
    assert_eq!(e.map_page, Page::Ceilings);
    assert_eq!(e.map().ceiling.finish.beam_tile, art::PLANKS);
    e.history(true);
    assert!(style.finish.runs([0, -2], true));
    assert!(!style.finish.runs([1, 1], false));
    let cap = |e: &Editor, p| e.map().cap(0, p, e.cells()[&p]);
    assert_eq!(cap(&e, [0, 0]), 2.75);
    click_action(&mut e, edit(Room));
    click_action(&mut e, edit(Pattern(1)));
    click_action(&mut e, edit(Height(-1)));
    choose_tile(&mut e, art::PLANKS);
    stroke(&mut e, [0., 0.], [1., 1.]);
    let local = e.map().ceiling_at(e.cells()[&[0, 0]]);
    assert_eq!(local.finish.beams, Beams::Crossed);
    assert!(local.finish.runs([1, 1], true) && local.finish.runs([1, 1], false));
    assert_eq!(local.finish.tile, art::PLANKS);
    assert_eq!(cap(&e, [1, 1]), 2.5);
    assert_eq!(cap(&e, [2, 1]), 2.75);
    click_action(&mut e, edit(Open));
    stroke(&mut e, [-1., 0.], [-1., 1.]);
    assert!(cap(&e, [-1, 0]).is_infinite());
    e.history(false);
    assert_eq!(cap(&e, [-1, 0]), 2.75);
    e.history(true);
    click_action(&mut e, edit(Sample));
    click_plan_tile(&mut e, [0, 0]);
    assert_eq!(e.ceiling_brush.settings, local);
    click_action(&mut e, floor(FloorAction::Paint(Build::InheritCeiling)));
    click_plan_tile(&mut e, [1, 1]);
    assert_eq!(cap(&e, [1, 1]), 2.75);
    e.floor_action(FloorAction::Add(1));
    e.build_region(Build::Deck, [-1, 0], [-1, 0]);
    e.commit();
    assert_eq!(cap(&e, [-1, 0]), 2.75);
    let mut other = Editor::new();
    other.load(&e.encode()).unwrap();
    assert_eq!(other.map().ceiling, style);
    assert_eq!(other.map().ceiling_at(other.cells()[&[0, 0]]), local);
    assert!(cap(&other, [-1, 1]).is_infinite());
    e.map_mut().ceiling.finish.spacing = 0;
    assert!(other.load(&e.encode()).is_err());
    e.map_mut().ceiling = style;
    e.map_mut()
        .cells
        .get_mut(&[0, 0])
        .unwrap()
        .ceiling
        .as_mut()
        .unwrap()
        .tile = u32::MAX;
    assert!(other.load(&e.encode()).is_err());
}

#[test]
#[ignore = "requires GPU"]
fn render_ceilings() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    e.selected = None;
    e.mode = Mode::Mixed;
    e.camera.pitch = 0.29;
    e.camera.y = 2.;
    let mut capture = |e: &mut Editor, name: &str| {
        e.motion([0., 0.]);
        e.compose([1280, 810], 1., [0.; 3]);
        let pixels = read_frame(&mut gpu, &mut e.canvas, 1280, 810);
        RgbaImage::from_raw(1280, 810, pixels)
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    };
    click_action(&mut e, Action::MapSettings(MapAction::Toggle));
    click_action(&mut e, Action::MapSettings(MapAction::Page(Page::Ceilings)));
    capture(&mut e, "crypt-ceiling");
    let edit = |e| Action::Floor(FloorAction::Ceiling(e));
    click_action(&mut e, edit(ceiling::Edit::Room));
    click_action(&mut e, edit(ceiling::Edit::Pattern(-1)));
    e.build_region(Build::Ceiling, [-3, -3], [3, 3]);
    e.commit();
    capture(&mut e, "ceiling-brush");
    click_action(&mut e, edit(ceiling::Edit::Open));
    e.build_region(Build::Ceiling, [-1, -2], [1, 1]);
    e.commit();
    e.camera.pitch = 0.6;
    capture(&mut e, "ceiling-open");
}

#[test]
fn prop_blocking_defaults_apply_when_walking_in_both_artwork_modes() {
    let mut e = Editor::crypt_fixture();
    let p = [0, -2];
    let start = e.camera;
    for mode in [PropMode::Objects, PropMode::Billboards] {
        e.state.project.props = mode;
        e.sync_art();
        e.play();
        for (blocked, ids) in [
            (
                true,
                &[
                    312, 313, 363, 438, FIREPLACE, 468, 469, 470, 475, 508, 551, 553, 641, 681,
                    682, 708, 709, 710, 712, 713,
                ][..],
            ),
            (false, &[22, 28, 42, TORCH, 311, 509][..]),
        ] {
            for &id in ids {
                e.cells_mut().get_mut(&p).unwrap().object = Some(id);
                e.camera = Camera {
                    x: 0.,
                    y: -1.,
                    ..start
                };
                for _ in 0..10 {
                    e.walk_to(0., e.camera.y - 0.1);
                }
                assert_eq!(e.camera.point() == p, !blocked, "brush {id} in {mode:?}");
            }
        }
        e.play();
    }
    assert!(e.lib.is_light(FIREPLACE));
}

#[test]
fn table_blocking_can_be_overridden_and_reset() {
    let mut e = Editor::crypt_fixture();
    let table = [10, -2];
    assert_eq!(e.cells()[&table].object, Some(475));
    assert!(!e.passable(table));
    choose_tile(&mut e, 475);
    click_action(&mut e, Action::ToggleBlocking);
    assert!(e.passable(table));
    e.load(&e.encode()).unwrap();
    e.switch_map(1);
    assert!(e.passable(table));
    choose_tile(&mut e, 475);
    click_action(&mut e, Action::ToggleBlocking);
    assert!(!e.passable(table));
    assert!(!e.state.project.blocking.contains_key(&475));
}

#[test]
fn tile_blocking_follows_the_brush_across_maps_and_history() {
    let mut e = Editor::crypt_fixture();
    let chest = [2, -2];
    assert_eq!(e.cells()[&chest].object, Some(712));
    assert!(!e.passable(chest));
    choose_tile(&mut e, 712);
    click_action(&mut e, Action::ToggleBlocking);
    assert!(e.passable(chest));
    e.history(false);
    assert!(!e.passable(chest));
    e.history(true);
    assert!(e.passable(chest));
    let bytes = e.encode();
    e.new_project();
    e.load(&bytes).unwrap();
    e.switch_map(1);
    assert!(e.passable(chest));
    e.switch_map(0);
    let p = e.camera.point();
    assert!(e.passable(p));
    e.cells_mut().get_mut(&p).unwrap().object = Some(712);
    assert!(e.passable(p));
    choose_tile(&mut e, 712);
    click_action(&mut e, Action::ToggleBlocking);
    assert!(!e.passable(p));
    assert!(e.state.project.blocking.is_empty());
}

#[test]
fn blocking_respects_floor_tiles_doors_and_runtime_overrides() {
    let mut e = Editor::crypt_fixture();
    let chest = [2, -2];
    let other = [8, -4];
    choose_tile(&mut e, 712);
    click_action(&mut e, Action::ToggleBlocking);
    e.play();
    assert!(e.passable(chest) && e.passable(other));
    e.playing
        .as_mut()
        .unwrap()
        .fixtures
        .blocking
        .insert(1, true);
    assert!(!e.passable(chest) && e.passable(other));
    e.play();
    assert!(e.passable(chest));
    let floor = e.cells()[&chest].floor;
    choose_tile(&mut e, floor);
    click_action(&mut e, Action::ToggleBlocking);
    assert!(!e.passable(chest));
    e.history(false);
    assert!(e.passable(chest));
    let door = [0, -4];
    let door_id = e.cells()[&door].object.unwrap();
    e.opened.clear();
    assert!(!e.passable(door));
    e.opened.insert((0, door));
    assert!(e.passable(door));
    for id in [WALL, door_id] {
        choose_tile(&mut e, id);
        e.compose([1152, 740], 1., [0.; 3]);
        assert!(!e.hits.iter().any(|h| h.action == Action::ToggleBlocking));
    }
    for id in [WALL, door_id, BrushId::MAX] {
        let mut project = e.state.project.clone();
        project.blocking.insert(id, false);
        assert!(e.validate_project(&mut project, false).is_err());
    }
}

#[test]
#[ignore = "renders the brush inspector for the guide"]
fn render_tile_blocking() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Mixed;
    e.camera.x = 8.10;
    e.camera.y = 0.05;
    e.camera.yaw = 0.785;
    e.camera.pitch = -0.21;
    e.center = [10., -2.];
    e.zoom = 2.5;
    choose_tile(&mut e, 475);
    e.motion([0., 0.]);
    e.compose([1152, 740], 1., [0.; 3]);
    RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
        .unwrap()
        .save("target/tile-blocking.png")
        .unwrap();
}
