use super::*;
use crate::rpg_rules::{
    behavior::{Output, OutputPort},
    encounter::Kind as Op,
};
use adventure::Cmd as A;
use encounter::Field;
use graph::{Command as G, Kind};
use playtest::Edit;

fn facing(e: &mut Editor, point: Point) {
    e.camera = Arrival {
        point,
        level: 0,
        facing: 0,
    }
    .camera();
}

fn brass_seal() -> Editor {
    let mut e = Editor::new();
    e.new_blank_project();
    authoring::stroke(&mut e, [-4., -5.], [4., 5.]);
    assert_eq!(e.cells().len(), 99);
    e.key("v");
    let [x, y] = e.camera.point();
    authoring::stroke(&mut e, [x as f32, y as f32], [0., 3.]);
    assert_eq!(e.camera.point(), [0, 3]);
    click_action(&mut e, Action::MapSettings(MapAction::Toggle));
    click_action(&mut e, Action::MapSettings(MapAction::Rename));
    assert_eq!(e.input_value(), Some("Map 1"));
    e.key("The Brass Seal");
    e.key("Enter");
    assert_eq!(e.map().name, "The Brass Seal");
    e.map_action(MapAction::SetArrival, Rect::default());
    click_action(&mut e, Action::MapSettings(MapAction::Toggle));
    for (id, points) in [
        (
            171,
            (-4..=4)
                .filter(|x| *x != 0)
                .map(|x| [x, -2])
                .collect::<Vec<_>>(),
        ),
        (389, vec![[0, -2]]),
        (712, vec![[1, -1]]),
        (TORCH, vec![[-2, -2], [2, -2], [-2, -5], [2, -5]]),
    ] {
        e.key("/");
        e.type_query(&format!("#{id}"));
        click_action(&mut e, Action::Brush(id));
        e.key("b");
        for p in points {
            click_plan_tile(&mut e, p);
        }
    }
    assert_eq!(e.cells()[&[-2, -2]].wall, Some(171));
    assert_eq!(e.cells()[&[-2, -1]].object, Some(TORCH));
    assert!(e.cells()[&[2, -1]].light.is_some());
    click_plan_tile(&mut e, [1, -2]);
    assert_eq!(e.cells()[&[1, -1]].object, Some(712));
    e.key("v");
    for (p, behavior) in [([1, -1], 1), ([0, -2], 2)] {
        click_plan_tile(&mut e, p);
        click_action(&mut e, Action::Behavior(1));
        assert_eq!(e.cells()[&p].binding.unwrap().behavior, behavior);
    }
    click_action(
        &mut e,
        Action::Book(library::Cmd::Tab(library::Tab::Actors)),
    );
    click_action(&mut e, Action::Book(library::Cmd::Select(2)));
    click_plan_tile(&mut e, [0, -5]);
    e.key("v");
    click_plan_tile(&mut e, [0, -5]);
    e.graph_command(G::Open(Interact, 0));
    graph_click(&mut e, G::Fork);
    let g = e.graph.as_ref().unwrap();
    let id = g.id();
    assert_ne!(id, 3);
    assert_eq!(g.behavior().prompt, "Talk to Warden");
    let prompt = Action::Rule(Field::Prompt(id), 0);
    click_action(&mut e, prompt);
    assert_eq!(e.input_value(), Some("Talk to Warden"));
    e.key("Right");
    e.key("!");
    assert_eq!(e.input_value(), Some("Talk to Warden!"));
    e.key("Escape");
    click_action(&mut e, prompt);
    assert_eq!(e.input_value(), Some("Talk to Warden"));
    e.key("Free the Warden");
    e.key("Enter");
    graph_click(&mut e, G::Node(1));
    graph_click(&mut e, G::Delete);
    e.graph_command(G::Add(Kind::Op(Op::Choice)));
    let q = e.graph.as_ref().unwrap().focus;
    click_action(&mut e, Action::Rule(Field::Operand(id, Interact, q), 0));
    e.key("Break the brass seal?");
    e.key("Enter");
    for (output, kind, line) in [
        (Output::Yes, Kind::Say, "The Warden is free."),
        (Output::No, Kind::Say, "Another century, then."),
    ] {
        e.graph_command(G::Port(OutputPort { node: q, output }));
        e.graph_command(G::Add(kind));
        let node = e.graph.as_ref().unwrap().focus;
        click_action(&mut e, Action::Rule(Field::Dialogue(id, Interact, node), 0));
        e.key(line);
        e.key("Enter");
        if output == Output::Yes {
            e.graph_command(G::Add(Kind::Op(Op::Win)));
        }
    }
    e.graph_command(G::Arrange);
    e.graph_command(G::Preview(Some(false)));
    e.graph_command(G::Preview(Some(true)));
    graph_click(&mut e, G::Apply);
    assert!(e.graph.is_none());
    assert_eq!(
        e.state.project.rules.behaviors[&id].prompt,
        "Free the Warden"
    );
    assert_eq!(e.state.project.rules.behaviors[&3].prompt, "Talk to Warden");
    let mut reopened = Editor::new();
    reopened.load(&e.encode()).unwrap();
    reopened
}

fn unlock(e: &mut Editor) {
    facing(e, [0, -1]);
    e.key("f");
    assert!(!e.passable([0, -2]));
    facing(e, [1, 0]);
    e.key("f");
    e.key("f");
    assert_eq!(e.playing.as_ref().unwrap().player.inventory[&1], 1);
    facing(e, [0, -1]);
    e.key("f");
    assert!(e.passable([0, -2]));
    facing(e, [0, -3]);
    assert_eq!(e.focus_hint().as_deref(), Some("Free the Warden"));
}

#[test]
fn tutorial_both_branches_and_ending() {
    let mut e = brass_seal();
    let before = e.encode();
    for key in ["Enter", "Shift+Enter"] {
        e.key(key);
        assert_eq!(e.camera.point(), [0, 3]);
        unlock(&mut e);
        e.key("f");
        click_action(&mut e, Action::Game(A::Answer(false)));
        assert!(!e.playing.as_ref().unwrap().player.won);
        assert!(
            e.notice
                .as_ref()
                .unwrap()
                .1
                .text
                .contains("Another century")
        );
        e.key("f");
        click_action(&mut e, Action::Game(A::Answer(true)));
        let s = e.playing.as_ref().unwrap();
        assert!(s.player.won);
        assert_eq!(s.player.hp, 20);
        assert!(
            s.adventure
                .lines
                .front()
                .unwrap()
                .text
                .contains("The Warden is free.")
        );
        click_action(&mut e, Action::Game(A::Continue));
        assert!(e.playing.as_ref().unwrap().adventure.lines.is_empty());
        e.play();
        assert_eq!(e.encode(), before);
    }
}

#[test]
fn play_modes_and_origin_are_independent() {
    let mut e = Editor::crypt_fixture();
    let original = e.encode();
    let here = e.camera.point();
    for mode in [PlayMode::Editor, PlayMode::Full] {
        for origin in [Origin::Start, Origin::Here] {
            click_action(&mut e, Action::Launch(Some(Launch::Play)));
            click_action(&mut e, Action::Start(mode, origin));
            assert_eq!(e.playing.as_ref().unwrap().test.mode, mode);
            assert_eq!(e.state.map, usize::from(origin == Origin::Here));
            assert_eq!(
                e.camera.point(),
                if origin == Origin::Here {
                    here
                } else {
                    e.map().arrival.point
                }
            );
            if mode == PlayMode::Editor {
                click_action(&mut e, Action::Test(Edit::Hour(1)));
                click_action(&mut e, Action::Test(Edit::Mode));
                assert_eq!(e.playing.as_ref().unwrap().test.mode, PlayMode::Full);
            }
            click_action(&mut e, Action::Play);
            assert_eq!(e.state.map, 1);
            assert_eq!(e.camera.point(), here);
            assert_eq!(e.encode(), original);
        }
    }
}

#[test]
#[ignore = "requires GPU"]
fn render_brass_seal() {
    let mut e = brass_seal();
    std::fs::write("target/the-brass-seal.efl", e.encode()).unwrap();
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut capture = |e: &mut Editor, name: &str| {
        e.motion([0., 0.]);
        e.compose([1152, 740], 1., [0.; 3]);
        RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    };
    e.mode = Mode::Mixed;
    e.select([1, -1]);
    capture(&mut e, "brass-plan");
    e.select([0, -5]);
    e.graph_command(G::Open(Interact, 2));
    capture(&mut e, "brass-graph");
    graph_click(&mut e, G::Node(3));
    let id = e.graph.as_ref().unwrap().id();
    click_action(&mut e, Action::Rule(Field::Dialogue(id, Interact, 3), 0));
    e.key("Home");
    for _ in 0..4 {
        e.key("Right");
    }
    for _ in 0..6 {
        e.key("Shift+Right");
    }
    capture(&mut e, "brass-text");
    e.key("Escape");
    e.graph_command(G::Cancel);
    e.key("Enter");
    capture(&mut e, "brass-editor");
    unlock(&mut e);
    e.test_edit(Edit::Mode);
    e.key("f");
    capture(&mut e, "brass-choice");
}

#[test]
fn text_ranges_mouse_keyboard_and_multiline() {
    let mut e = Editor::crypt_fixture();
    e.select([0, -7]);
    e.graph_command(G::Open(Interact, 2));
    let field = Field::Dialogue(3, Interact, 2);
    click_action(&mut e, Action::Rule(field, 0));
    assert_eq!(e.selected_text(), "The brass key fits the east door.");
    e.compose([1152, 740], 1., [0.; 3]);
    let line = &e.cursor.rows[0];
    let (a, b, y) = (line[4].1, line[9].1, e.cursor.field.y + 8.);
    e.motion([b, y]);
    e.press(false);
    e.motion([a, y]);
    e.release();
    assert_eq!(e.selected_text(), "brass");
    e.insert_text("silver");
    assert_eq!(e.input_value(), Some("The silver key fits the east door."));
    e.key("Undo");
    e.key("Redo");
    e.key("Shift+Home");
    assert_eq!(e.selected_text(), "The silver");
    e.key("SelectAll");
    e.insert_text("A🗝e\u{301}");
    e.key("Shift+Left");
    assert_eq!(e.selected_text(), "e\u{301}");
    e.key("Backspace");
    e.key("Backspace");
    assert_eq!(e.input_value(), Some("A"));
    e.key("Shift+Enter");
    e.insert_text("Second line");
    assert_eq!(e.input_value(), Some("A\nSecond line"));
    e.compose([1152, 740], 1., [0.; 3]);
    let apply = e.cursor.apply;
    e.motion([apply.cx(), apply.cy()]);
    e.press(false);
    e.release();
    assert!(!e.renaming());
    e.graph_command(G::Apply);
    e.play();
    facing(&mut e, [0, -6]);
    e.key("f");
    let text = e.playing.as_ref().unwrap().adventure.lines.front().unwrap();
    assert_eq!(text.text, "A\nSecond line");
}

#[test]
fn editor_play_tools_are_temporary() {
    let mut e = brass_seal();
    let before = e.encode();
    let undo = e.undo.len();
    click_action(&mut e, Action::Play);
    let select = |e: &mut Editor, x, y| {
        e.compose([1152, 740], 1., [0.; 3]);
        e.motion(e.plan.xy(x, y));
        assert_eq!(e.hit().unwrap().action, Action::Test(Edit::Plan));
        e.press(false);
        e.release();
    };
    select(&mut e, 2., -1.);
    let intensity = e.cells()[&[2, -1]].light.unwrap().intensity;
    click_action(&mut e, Action::Test(Edit::Light(-1)));
    assert!(e.cells()[&[2, -1]].light.unwrap().intensity < intensity);
    select(&mut e, 1., -1.);
    click_action(&mut e, Action::Game(A::InspectAt([1, -1], Interact)));
    assert!(e.graph.as_ref().unwrap().live.is_some());
    e.graph_command(G::Cancel);
    let brush = e.lib.groups[0].all[0];
    click_action(&mut e, Action::Test(Edit::Brush(brush)));
    select(&mut e, 2., 1.);
    assert_eq!(e.cells()[&[2, 1]].top(), brush);
    e.key("Shift+Enter");
    assert_eq!(e.playing.as_ref().unwrap().test.mode, PlayMode::Full);
    e.key("Shift+Enter");
    assert_eq!(e.playing.as_ref().unwrap().test.mode, PlayMode::Editor);
    e.key("Escape");
    assert_eq!(e.undo.len(), undo);
    assert_eq!(e.encode(), before);
}
