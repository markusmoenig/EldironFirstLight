use super::super::world::Perspective::{FirstPerson, Isometric, TopDown};
use super::*;
use travel::{MapAction::*, Page};

fn view_page(e: &mut Editor) {
    click_action(e, Action::MapSettings(Toggle));
    click_action(e, Action::MapSettings(MapAction::Page(Page::Perspective)));
}

#[test]
fn perspective_inherits_and_survives_travel_and_history() {
    let mut e = Editor::new();
    e.mode = Mode::Three;
    assert!(e.view_angle() == Perspective::FirstPerson);
    view_page(&mut e);
    click_action(&mut e, Action::MapSettings(ProjectView(Isometric)));
    assert!(e.view_angle() == Perspective::Isometric);
    click_action(&mut e, Action::MapSettings(MapView(Some(FirstPerson))));
    assert!(e.view_angle() == Perspective::FirstPerson);
    click_action(&mut e, Action::MapSettings(MapView(None)));
    assert!(e.view_angle() == Perspective::Isometric);
    e.history(false);
    assert!(e.view_angle() == Perspective::FirstPerson);
    e.history(true);
    assert!(e.view_angle() == Perspective::Isometric);
    e.switch_map(1);
    assert!(e.view_angle() == Perspective::Isometric);
    e.map_action(MapView(Some(FirstPerson)), Rect::default());
    let bytes = e.encode();
    e.load(&bytes).unwrap();
    let gate = e.cells()[&CRYPT_GATE].gate.unwrap();
    for mode in [PlayMode::Full, PlayMode::Editor] {
        e.start_play(mode, Origin::Start);
        e.compose([1152, 740], 1., [0.; 3]);
        assert!(e.view_angle() == Perspective::Isometric && !e.canvas.ortho_hits.is_empty());
        e.travel(gate);
        e.compose([1152, 740], 1., [0.; 3]);
        assert!(e.view_angle() == Perspective::FirstPerson && e.canvas.ortho_hits.is_empty());
        assert_eq!(e.state.map, 1);
        e.play();
        assert!(e.view_angle() == Perspective::Isometric);
        assert_eq!(e.encode(), bytes);
    }
}

#[test]
fn top_down_is_a_saved_project_choice_and_a_map_override() {
    for (project, local) in [(TopDown, FirstPerson), (Isometric, TopDown)] {
        let mut e = Editor::new();
        e.mode = Mode::Three;
        view_page(&mut e);
        click_action(&mut e, Action::MapSettings(ProjectView(project)));
        assert_eq!(e.view_angle(), project);
        e.switch_map(1);
        click_action(
            &mut e,
            Action::MapSettings(MapAction::Page(Page::Perspective)),
        );
        click_action(&mut e, Action::MapSettings(MapView(Some(local))));
        assert_eq!(e.view_angle(), local);
        e.history(false);
        assert_eq!(e.view_angle(), project);
        e.history(true);
        let bytes = e.encode();
        e.load(&bytes).unwrap();
        assert_eq!(e.state.project.perspective_for(0), project);
        assert_eq!(e.state.project.perspective_for(1), local);
        e.mode = Mode::Three;
        let gate = e.cells()[&CRYPT_GATE].gate.unwrap();
        click_action(&mut e, Action::PreviewView(FirstPerson));
        for mode in [PlayMode::Editor, PlayMode::Full] {
            e.start_play(mode, Origin::Start);
            assert_eq!(e.view_angle(), project);
            e.travel(gate);
            e.compose([1152, 740], 1., [0.; 3]);
            assert_eq!(e.view_angle(), local);
            assert_eq!(!e.canvas.ortho_hits.is_empty(), local.orthographic());
            let exit = e.cells()[&[0, 8]].gate.unwrap();
            e.travel(exit);
            e.compose([1152, 740], 1., [0.; 3]);
            assert_eq!(e.view_angle(), project);
            e.play();
            assert_eq!(e.view_angle(), FirstPerson);
            assert_eq!(e.encode(), bytes);
        }
    }
}

#[test]
fn top_down_spell_target_stays_on_the_upright_actor() {
    let mut e = Editor::crypt_fixture();
    e.state.project.perspective = TopDown;
    e.play();
    e.camera = Camera {
        y: -4.,
        ..Default::default()
    };
    e.playing.as_mut().unwrap().player.spells.insert(100);
    e.play_cmd(adventure::Cmd::Aim(100));
    e.compose([1200, 810], 1., [0.; 3]);
    let hit = e
        .hits
        .iter()
        .find(|h| h.action == Action::Game(adventure::Cmd::Choose([0, -7])))
        .unwrap();
    let screen = e.canvas.screen;
    let feet = scene(&e).projection(screen).screen([0., -1., -7.]).unwrap();
    assert!((hit.rect.cx() - feet[0]).abs() < 0.01);
    assert!(hit.rect.cy() < feet[1]);
}

#[test]
fn isometric_zoom_picking_and_cutaways() {
    let mut e = Editor::new();
    e.switch_map(1);
    e.mode = Mode::Three;
    e.camera.x = 0.;
    e.camera.y = 0.;
    e.state.project.perspective = Isometric;
    let original = e.encode();
    let compose = |e: &mut Editor| e.compose([1152, 740], 1., [0.; 3]);
    compose(&mut e);
    let r = e
        .hits
        .iter()
        .find(|h| h.action == Action::Look)
        .unwrap()
        .rect;
    e.motion([r.cx(), r.cy()]);
    e.magnify(1.5);
    assert_eq!(e.view_zoom, 1.5);
    compose(&mut e);
    let view = scene(&e);
    let lens = view.projection(r);
    let chest = lens.screen([2., -0.55, -2.]).unwrap();
    e.motion(chest);
    assert_eq!(e.pick_scene(r), Some([2, -2]));
    let floor = lens.screen([1., -1., 1.]).unwrap();
    e.motion(floor);
    assert_eq!(e.pick_scene(r), Some([1, 1]));
    e.set_tool(Tool::Select);
    e.motion(chest);
    e.press(false);
    e.release();
    assert_eq!(e.selected, Some([2, -2]));
    assert!(!e.passable([2, -2]));
    assert_eq!(original, e.encode());
    e.switch_map(4);
    e.view_zoom = 0.85;
    compose(&mut e);
    let visible = |e: &Editor, level| e.canvas.ortho_hits.iter().any(|(_, l, _)| *l == level);
    assert!(visible(&e, 0) && visible(&e, 1) && !visible(&e, -1));
    // Clicking visible gallery planks while on the ground level must
    // never paint the floor or the keeper underneath them.
    let upstairs = scene(&e)
        .projection(r)
        .screen([3., STOREY - 1., -5.])
        .unwrap();
    assert!(r.has(upstairs));
    e.motion(upstairs);
    assert_eq!(e.pick_scene(r), None);
    e.camera = Camera {
        x: 4.,
        y: -4.,
        ..Default::default()
    };
    compose(&mut e);
    assert!(
        !e.canvas
            .ortho_hits
            .iter()
            .any(|(_, l, p)| *l == 1 && *p == [4, -4])
    );
    assert!(visible(&e, 1));
    e.camera = Camera {
        x: 4.,
        y: 3.,
        level: -1,
        ..Default::default()
    };
    compose(&mut e);
    assert!(visible(&e, -1) && !visible(&e, 0));
}

#[test]
fn mixed_view_keeps_plan_gestures_separate_and_facing_controls_interaction() {
    let mut e = Editor::new();
    e.mode = Mode::Mixed;
    e.camera = Arrival {
        point: CRYPT_APPROACH,
        ..Default::default()
    }
    .camera();
    e.state.project.perspective = Isometric;
    e.compose([1152, 740], 1., [0.; 3]);
    assert_eq!(e.interaction_ahead(), Some(CRYPT_GATE));
    let plan = e.plan.area;
    e.motion([plan.cx(), plan.cy()]);
    e.magnify(1.4);
    assert_eq!(e.zoom, 1.4);
    assert_eq!(e.view_zoom, 1.);
    let r = e
        .hits
        .iter()
        .find(|h| h.action == Action::Look)
        .unwrap()
        .rect;
    let [u, v] = [r.cx() + 56., r.cy() - 61.];
    e.motion([u, v]);
    e.scroll([0., 40.], true);
    assert!(e.view_zoom > 1.);
    e.press(false);
    e.motion([u + 200., v + 70.]);
    e.release();
    assert_eq!(e.camera.pitch, 0.);
    assert!(e.camera.yaw > 1.3);
    assert_ne!(e.interaction_ahead(), Some(CRYPT_GATE));
}

fn scene(e: &Editor) -> view::View<'_> {
    view::View {
        lib: &e.lib,
        map: e.map(),
        camera: e.camera,
        angle: e.view_angle(),
        zoom: e.view_zoom,
        rules: &e.state.project.rules,
        time: 0.,
        opened: &e.opened,
        preview: None,
    }
}

#[test]
#[ignore = "Renders the isometric guide and gallery on WGPU"]
fn render_isometric() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    e.mode = Mode::Three;
    view_page(&mut e);
    click_action(&mut e, Action::MapSettings(ProjectView(TopDown)));
    e.camera.x = 1.9;
    e.camera.y = 1.45;
    e.state.project.clock.minute = 1099;
    e.view_zoom = 0.84;
    e.motion([0., 0.]);
    e.compose([1280, 820], 1., [0.; 3]);
    RgbaImage::from_raw(1280, 820, read_frame(&mut gpu, &mut e.canvas, 1280, 820))
        .unwrap()
        .save("target/perspective.png")
        .unwrap();
    for (i, name, x, z, width, minute) in [
        (0, "overland", 1.9, 1.45, 20.25, 1099.),
        (1, "crypt", 0., -3., 20.5, 720.),
        (4, "tavern", 1.25, -1.75, 22.45, 720.),
    ] {
        e.switch_map(i);
        e.camera.x = x;
        e.camera.y = z;
        e.view_zoom = 17. / width;
        assert!(e.passable(e.camera.point()), "{name}");
        e.sync_colors();
        let (w, h) = (1536, 1024);
        e.canvas.begin([w, h], 1.);
        e.canvas.minute = minute;
        let screen = e.canvas.screen;
        let view = view::View {
            lib: &e.lib,
            map: &e.state.project.maps[i],
            camera: e.camera,
            angle: Perspective::Isometric,
            zoom: e.view_zoom,
            rules: &e.state.project.rules,
            time: 0.,
            opened: &e.opened,
            preview: None,
        };
        view.scene(
            &mut e.canvas,
            screen,
            None,
            e.state.project.styles.get(e.preview),
        );
        RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
            .unwrap()
            .save(format!("target/iso-{name}.png"))
            .unwrap();
    }
}

#[test]
#[ignore = "Renders the same Overland scene in all three views for the homepage"]
fn render_three_views() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    e.switch_map(4);
    e.camera = Camera {
        x: 0.,
        y: -0.85,
        yaw: 0.14,
        pitch: 0.01,
        level: 0,
    };
    assert!(e.passable(e.camera.point()));
    e.mode = Mode::Three;
    click_action(&mut e, Action::PreviewView(Perspective::TopDown));
    e.motion([0., 0.]);
    e.compose([1280, 820], 1., [0.; 3]);
    RgbaImage::from_raw(1280, 820, read_frame(&mut gpu, &mut e.canvas, 1280, 820))
        .unwrap()
        .save("target/viewport-cameras.png")
        .unwrap();

    e.switch_map(0);
    // Same bridge plank, facing and light in all three captures.
    e.camera = Camera {
        x: -1.15,
        y: 9.42,
        yaw: 0.10,
        level: 1,
        pitch: 0.045,
    };
    assert!(e.passable(e.camera.point()));
    e.sync_colors();
    let canvas = &mut e.canvas;
    let mut view = view::View {
        lib: &e.lib,
        map: &e.state.project.maps[e.state.map],
        camera: e.camera,
        angle: Perspective::FirstPerson,
        zoom: 1.,
        rules: &e.state.project.rules,
        time: 0.,
        opened: &e.opened,
        preview: None,
    };
    // Frame the road ahead of the player. Render extra space around the
    // overhead shots, keeping both branches of the fork visible above the bridge.
    for (name, angle, w, h, left, zoom) in [
        ("first-person", Perspective::FirstPerson, 1280, 800, 0, 1.),
        ("top-down", Perspective::TopDown, 1536, 1424, 246, 0.54),
        ("isometric", Perspective::Isometric, 1792, 1328, 0, 0.66),
    ] {
        canvas.begin([w, h], 1.);
        canvas.minute = 1092.;
        let area = canvas.screen;
        view.angle = angle;
        view.zoom = zoom * 1280. / w as f32;
        view.scene(canvas, area, None, e.state.project.styles.get(e.preview));
        let image = RgbaImage::from_raw(w, h, read_frame(&mut gpu, canvas, w, h)).unwrap();
        image::imageops::crop_imm(&image, left, 0, 1280, 800)
            .to_image()
            .save(format!("target/bridge-{name}.png"))
            .unwrap();
    }
}

#[test]
fn top_down_preview_preserves_square_tiles_projects_height_and_picks_the_chest() {
    let mut e = Editor::new();
    e.switch_map(1);
    e.mode = Mode::Three;
    e.camera = Camera::default();
    click_action(&mut e, Action::PreviewView(Perspective::TopDown));
    e.compose([1152, 740], 1., [0.; 3]);
    let r = e
        .hits
        .iter()
        .find(|h| h.action == Action::Look)
        .unwrap()
        .rect;
    let lens = scene(&e).projection(r);
    let point = |x, y, z| lens.screen([x, y, z]).unwrap();
    let origin = point(0., -1., 0.);
    let east = point(1., -1., 0.);
    let south = point(0., -1., 1.);
    let high = point(0., 0., 0.);
    assert_eq!(east[1], origin[1]);
    assert_eq!(south[0], origin[0]);
    assert!(((east[0] - origin[0]) - (south[1] - origin[1])).abs() < 0.001);
    assert!(high[0] > origin[0] && high[1] < origin[1]);
    let chest = point(2., -0.55, -2.);
    e.motion(chest);
    assert_eq!(e.pick_scene(r), Some([2, -2]));
}

#[test]
fn viewport_icons_only_change_the_editor_preview() {
    let mut e = Editor::new();
    let original = e.encode();
    let frame = |e: &mut Editor| e.compose([1200, 810], 1., [0.; 3]);
    let buttons = |e: &Editor| {
        e.hits
            .iter()
            .filter(|h| matches!(h.action, Action::PreviewView(_)))
            .count()
    };
    e.mode = Mode::Plan;
    frame(&mut e);
    assert_eq!(buttons(&e), 0);
    for mode in [Mode::Three, Mode::Mixed] {
        e.mode = mode;
        for angle in [
            Perspective::FirstPerson,
            Perspective::Isometric,
            Perspective::TopDown,
        ] {
            click_action(&mut e, Action::PreviewView(angle));
            frame(&mut e);
            assert_eq!(e.mode, mode);
            assert_eq!(e.view_angle(), angle);
            assert_eq!(buttons(&e), 3);
            assert_eq!(original, e.encode());
            assert_eq!(e.state.revision, 0);
            for h in e
                .hits
                .iter()
                .filter(|h| matches!(h.action, Action::PreviewView(_) | Action::Tool(_)))
            {
                let r = h.rect;
                if matches!(h.action, Action::PreviewView(_)) {
                    assert!(r.cy() < 200.);
                } else {
                    assert!(r.cy() > 500.);
                }
                assert_eq!(
                    e.hits
                        .iter()
                        .rev()
                        .find(|other| other.rect.has([r.cx(), r.cy()]))
                        .unwrap()
                        .action,
                    h.action
                );
            }
        }
    }
    e.view_zoom = 1.65;
    for mode in [PlayMode::Full, PlayMode::Editor] {
        e.start_play(mode, Origin::Here);
        assert_eq!(e.playing.as_ref().unwrap().view_zoom, 1.);
        frame(&mut e);
        assert_eq!(buttons(&e), 0);
        assert_eq!(e.view_angle(), Perspective::FirstPerson);
        e.play();
        assert_eq!(e.view_angle(), Perspective::TopDown);
        assert_eq!(e.view_zoom, 1.65);
    }
    assert_eq!(original, e.encode());
    e.state.project.maps[0].perspective = Some(Isometric);
    click_action(&mut e, Action::PreviewView(Perspective::FirstPerson));
    e.play();
    assert_eq!(e.view_angle(), Perspective::Isometric);
    e.play();
    assert_eq!(e.view_angle(), Perspective::FirstPerson);
}

#[test]
#[ignore = "renders the bridge landing on a GPU"]
fn render_terrain_joins() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    e.camera = Camera {
        x: 0.52,
        y: 7.8,
        yaw: 3.38,
        pitch: -0.35,
        level: 1,
    };
    e.sync_colors();
    let view = view::View {
        lib: &e.lib,
        map: &e.state.project.maps[e.state.map],
        camera: e.camera,
        angle: Perspective::FirstPerson,
        zoom: 1.,
        rules: &e.state.project.rules,
        time: 0.,
        opened: &e.opened,
        preview: None,
    };
    let canvas = &mut e.canvas;
    let (w, h) = (960, 540);
    canvas.begin([w, h], 1.);
    canvas.minute = 720.;
    view.scene(
        canvas,
        canvas.screen,
        None,
        e.state.project.styles.get(e.preview),
    );
    let joined = RgbaImage::from_raw(w, h, read_frame(&mut gpu, canvas, w, h)).unwrap();
    joined.save("target/terrain-joins.png").unwrap();
    for v in &mut canvas.vertices {
        v.terrain = [0; 4];
    }
    let plain = RgbaImage::from_raw(w, h, read_frame(&mut gpu, canvas, w, h)).unwrap();
    plain.save("target/terrain-plain.png").unwrap();
    // Check the landing below the bank, and the uninterrupted planks
    // closer to the viewer. Both captures use the exact same geometry.
    let changed = |rows: std::ops::Range<u32>| {
        rows.flat_map(|y| (w / 3..2 * w / 3).map(move |x| (x, y)))
            .filter(|&(x, y)| plain.get_pixel(x, y) != joined.get_pixel(x, y))
            .count()
    };
    assert!(changed(300..440) > 100);
    assert_eq!(changed(480..540), 0);
}
