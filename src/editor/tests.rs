use super::*;
mod artwork;
mod authoring;
mod construction_tools;
mod gameplay;
mod perspective;
mod preview;
mod spells;
use crate::rpg_rules::encounter::Trigger::Interact;

impl Editor {
    pub(super) fn crypt_fixture() -> Self {
        let mut e = Self::new();
        e.switch_map(1);
        e.opened.insert((0, [0, -4]));
        e.camera.y = 1.;
        e.select([-2, -3]);
        e
    }
}

#[test]
fn edits_round_trip_and_undo_together() {
    let mut e = Editor::crypt_fixture();
    let initial = e.encode();
    e.choose(469);
    e.begin();
    e.paint([2, 0]);
    e.paint([1, 0]);
    e.commit();
    assert!(e.dirty());
    e.history(false);
    assert_eq!(e.encode(), initial);
    e.history(true);
    let pixels = RgbaImage::from_pixel(32, 32, image::Rgba([48, 250, 120, 255]));
    e.paste(pixels.clone());
    let mut reopened = Editor::new();
    reopened.load(&e.encode()).unwrap();
    reopened.choose(469);
    assert_eq!(reopened.copy(), pixels);
    assert_eq!(reopened.state.project.maps.len(), 5);
    assert_eq!(
        reopened.state.project.maps[1].cells[&[1, 0]].object,
        Some(469)
    );
    e.history(false);
    assert_ne!(e.copy(), pixels);
}
#[test]
fn starter_crypt_is_connected_with_doors_open() {
    let mut e = Editor::crypt_fixture();
    e.opened = e
        .map()
        .cells
        .iter()
        .filter_map(|(&p, cell)| cell.object.filter(|&id| e.lib.is_door(id)).map(|_| (0, p)))
        .collect();
    let mut seen = BTreeSet::new();
    let mut todo = vec![e.camera.point()];
    while let Some(p @ [x, y]) = todo.pop() {
        if e.passable(p) && seen.insert(p) {
            todo.extend([[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]);
        }
    }
    for &p in e.map().cells.keys() {
        assert!(
            !e.passable(p) || seen.contains(&p),
            "Unreachable Crypt tile {p:?}"
        );
    }
}

#[test]
fn play_does_not_change_the_project() {
    let mut e = Editor::crypt_fixture();
    let before = e.encode();
    e.play();
    e.camera.y = -3.;
    assert!(!e.passable([0, -4]));
    e.interact();
    assert!(e.passable([0, -4]));
    e.play();
    assert!(e.passable([0, -4]));
    assert_eq!(before, e.encode());
    assert_eq!(e.camera.point(), [0, 1]);
}

#[test]
fn palette_and_canvas_use_the_same_brush() {
    let mut e = Editor::crypt_fixture();
    let draw = |e: &mut Editor| e.compose([1536, 960], 1.2, [0.; 3]);
    draw(&mut e);
    let click = |e: &mut Editor, p| {
        e.motion(p);
        e.press(false);
        e.release();
    };
    let hit = &e
        .hits
        .iter()
        .find(|hit| hit.action == Action::Brush(712))
        .unwrap()
        .rect;
    let point = [hit.cx(), hit.cy()];
    click(&mut e, point);
    assert_eq!(e.brush, 712);
    let dest = e.plan.xy(2., 2.);
    click(&mut e, dest);
    assert_eq!(e.map().cells[&[2, 2]].top(), 712);
    e.history(false);
    assert_eq!(e.map().cells[&[2, 2]].top(), FLOOR);
    e.key("/");
    e.key("goblin");
    draw(&mut e);
    assert!(e.hits.iter().any(|h| h.action == Action::Brush(754)));
}

#[test]
fn compact_editor_keeps_view_tabs_and_map_paging_accessible() {
    let mut e = Editor::new();
    let click = |e: &mut Editor, action| {
        e.compose([1024, 700], 1., [0.; 3]);
        let r = e.hits.iter().find(|h| h.action == action).unwrap().rect;
        assert!(e.canvas.screen.has([r.cx(), r.cy()]));
        e.motion([r.cx(), r.cy()]);
        assert!(e.hit().unwrap().action == action);
        e.press(false);
        e.release();
    };
    for mode in [Mode::Mixed, Mode::Three, Mode::Plan] {
        click(&mut e, Action::Mode(mode));
        assert!(e.mode == mode);
    }
    click(&mut e, Action::Add);
    assert_eq!(e.state.map, 5);
    click(&mut e, Action::Maps(-1));
    click(&mut e, Action::Maps(-1));
    click(&mut e, Action::Maps(-1));
    click(&mut e, Action::Map(0));
    assert_eq!(e.state.map, 0);
    click(&mut e, Action::Maps(1));
    click(&mut e, Action::Map(3));
    assert_eq!(e.state.map, 3);
}

#[test]
fn bundled_font_has_the_navigation_glyphs() {
    let font =
        swash::FontRef::from_index(include_bytes!("../../assets/fonts/Roboto-Variable.ttf"), 0)
            .unwrap();
    for ch in "‹›−×…•".chars() {
        assert_ne!(font.charmap().map(ch), 0, "Missing {ch}");
    }
}

#[test]
#[ignore = "Requires a GPU. Writes native editor and Play previews to target/."]
fn render_previews() {
    use wgpu::*;
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&Instance::default(), None).unwrap(),
        TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    let mut red_when_lit = 0;
    for (name, mode, width, height, dpi) in [
        ("plan", Mode::Plan, 1536, 960, 1.14),
        ("mixed", Mode::Mixed, 1536, 960, 1.14),
        ("three", Mode::Three, 1536, 960, 1.14),
        ("unlit", Mode::Three, 1536, 960, 1.14),
        ("skeleton", Mode::Three, 1536, 960, 1.14),
        ("compact", Mode::Plan, 1024, 700, 1.),
        ("play", Mode::Three, 1280, 800, 1.),
        ("approach", Mode::Three, 1280, 800, 1.),
        ("side", Mode::Three, 1280, 800, 1.),
    ] {
        e.mode = mode;
        match name {
            "unlit" => {
                e.light.intensity = 0.;
                e.edit_light();
            }
            "skeleton" => {
                e.light = Light::default();
                e.edit_light();
                e.select([0, -7]);
                e.art_panel = true;
            }
            "compact" => {
                e.select([-2, -3]);
                e.light = Light::default();
                e.edit_light();
            }
            "play" => e.play(),
            "approach" => {
                e.camera.y = -2.;
                e.interact();
            }
            "side" => {
                e.camera.x = 0.9;
                e.camera.y = 0.;
                e.camera.yaw = -0.53;
            }
            _ => {}
        }
        e.compose([width, height], dpi, [0.; 3]);
        let pixels = read_frame(&mut gpu, &mut e.canvas, width, height);
        // Sample the stone to the right of the flame, clear of the sprite.
        if name == "three" || name == "unlit" {
            let red: u32 = (330..385)
                .flat_map(|y| (555..590).map(move |x| (y * 1536 + x) * 4))
                .map(|i: usize| u32::from(pixels[i]))
                .sum();
            if name == "three" {
                red_when_lit = red;
            } else {
                assert!(
                    red_when_lit > 2 * red,
                    "torch should illuminate adjacent masonry"
                );
            }
        }
        image::save_buffer(
            format!("target/{name}.png"),
            &pixels,
            width,
            height,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
}

#[test]
fn room_drag_and_scene_selection() {
    let mut e = Editor::crypt_fixture();
    e.compose([1536, 960], 1.14, [0.; 3]);
    e.key("r");
    let grid = e.plan;
    e.motion(grid.xy(3., -6.));
    e.press(false);
    e.motion(grid.xy(6., -8.));
    e.release();
    for x in 3..=6 {
        for y in -8..=-6 {
            assert!(e.passable([x, y]));
        }
    }
    e.compose([1536, 960], 1.14, [0.; 3]);
    assert_eq!(grid.xy(0., 0.), e.plan.xy(0., 0.));
    e.history(false);
    assert!(!e.passable([5, -7]));
    e.key("Tab");
    e.compose([1536, 960], 1.14, [0.; 3]);
    let area = e
        .hits
        .iter()
        .find(|hit| hit.action == Action::Look)
        .unwrap()
        .rect;
    e.motion([area.cx(), area.cy()]);
    e.press(false);
    e.release();
    assert_eq!(e.selected, Some([0, -7]));
    assert_eq!(e.brush, 737);
}

fn read_frame(gpu: &mut gpu::Gpu, canvas: &mut Canvas, width: u32, height: u32) -> Vec<u8> {
    use wgpu::*;
    assert_eq!(width % 64, 0);
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let target = gpu.device.create_texture(&TextureDescriptor {
        label: None,
        size,
        format: gpu.format,
        dimension: TextureDimension::D2,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        mip_level_count: 1,
        sample_count: 1,
        view_formats: &[],
    });
    gpu.draw(canvas, &target);
    let output = gpu.device.create_buffer(&BufferDescriptor {
        label: None,
        size: (width * height * 4) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &output,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
        },
        size,
    );
    gpu.queue.submit([encoder.finish()]);
    let slice = output.slice(..);
    slice.map_async(MapMode::Read, |r| r.unwrap());
    gpu.device.poll(PollType::wait_indefinitely()).unwrap();
    let pixels = slice.get_mapped_range().unwrap();

    pixels.to_vec()
}

const ART_TRIAL: [(BrushId, &str, u32); 4] = [
    (WALL, "wall", 32),
    (TORCH, "torch", 32),
    (712, "chest", 32),
    (737, "skeleton", 64),
];

fn trial_art(name: &str) -> RgbaImage {
    image::open(format!("assets/trials/light-01/{name}.png"))
        .unwrap()
        .into_rgba8()
}

#[test]
fn trial_colors_match_the_shared_palette() {
    let original = art::atlas(true);
    // Exclude the new strips when deriving the source palette.
    let original = image::imageops::crop_imm(original, 0, 0, 512 + 576, 704).to_image();
    let colors: BTreeSet<_> = original
        .pixels()
        .filter(|p| p[3] == 255)
        .map(|p| p.0)
        .collect();
    assert_eq!(colors.len(), 49);
    let palette = trial_art("palette");
    assert_eq!(
        palette.pixels().map(|p| p.0).collect::<BTreeSet<_>>(),
        colors
    );
    for (id, name, height) in ART_TRIAL {
        let art = trial_art(name);
        assert_eq!(art.dimensions(), (32, height));
        assert!(art.pixels().any(|p| p[3] == 255));
        assert_eq!(art.pixels().any(|p| p[3] == 0), id != WALL);
        for pixel in art.pixels().filter(|p| p[3] != 0) {
            assert!(colors.contains(&pixel.0), "{name} uses {pixel:?}");
        }
    }
}

// Use the running editor's atlas layout, swapping only the four first frames
// in an isolated test instance. Original brush data and projects stay intact.
#[test]
#[ignore = "Requires a GPU. Writes matched Crypt views under target/art-trial/."]
fn render_art_trial() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    std::fs::create_dir_all("target/art-trial").unwrap();
    let mut editor = Editor::crypt_fixture();
    editor.state.project.classic = true;
    editor.lib.apply(&editor.state.project, &mut editor.canvas);
    for version in ["before", "after"] {
        if version == "after" {
            // Isolate the original four-frame experiment from later artwork.
            let mut x = ART_WIDTH - ART_TRIAL.len() as u32 * 32;
            for (id, name, height) in ART_TRIAL {
                let b = &mut editor.lib.catalog.entries[editor.lib.indices[&id]];
                let origin = if b.sheet == "actors" { 512 } else { 0 };
                b.frames[0] = [(x - origin) / 16, 0, 2, height / 16];
                editor.canvas.uploads.push((x, 0, trial_art(name)));
                x += 32;
            }
        }
        for (shot, camera, width, height) in [
            ("crypt", editor.camera, 1536, 960),
            (
                "doorway",
                Camera {
                    y: -2.,
                    pitch: -0.02,
                    ..Camera::default()
                },
                1024,
                768,
            ),
            (
                "torch",
                Camera {
                    level: 0,
                    x: -1.1,
                    y: -1.4,
                    yaw: -0.48,
                    pitch: 0.13,
                },
                768,
                768,
            ),
            (
                "chest",
                Camera {
                    level: 0,
                    x: 1.6,
                    y: -0.7,
                    yaw: 0.28,
                    pitch: -0.45,
                },
                768,
                768,
            ),
        ] {
            let scene = view::View {
                angle: Perspective::FirstPerson,
                zoom: 1.,
                lib: &editor.lib,
                rules: &editor.state.project.rules,
                map: &editor.state.project.maps[editor.state.map],
                camera,
                time: 0.,
                opened: &editor.opened,
                preview: None,
            };
            editor.canvas.begin([width, height], 1.);
            let area = editor.canvas.screen;
            scene.scene(
                &mut editor.canvas,
                area,
                None,
                editor.state.project.styles.get(0),
            );
            let pixels = read_frame(&mut gpu, &mut editor.canvas, width, height);
            image::save_buffer(
                format!("target/art-trial/{shot}-{version}.png"),
                &pixels,
                width,
                height,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
    std::fs::copy(
        "assets/trials/light-01/compare.html",
        "target/art-trial/compare.html",
    )
    .unwrap();
}

#[test]
fn native_art_uses_the_shared_palette_and_preserves_approved_frames() {
    let mut editor = Editor::new();
    let palette: BTreeSet<_> = trial_art("palette").pixels().map(|p| p.0).collect();
    for &(id, png) in art::STRIPS {
        let strip = image::load_from_memory(png).unwrap().into_rgba8();
        editor.choose(id);
        let mut unique = BTreeSet::new();
        for frame in 0..editor.lib.brush(id).frames.len() {
            editor.frame = frame;
            let img = editor.copy();
            assert_eq!(
                img,
                image::imageops::crop_imm(&strip, frame as u32 * 32, 0, 32, strip.height())
                    .to_image(),
                "Changed approved frame {id}.{frame}"
            );
            assert_eq!(
                img.dimensions(),
                (
                    32,
                    if matches!(id, SKELETON | art::OAK_DOOR) {
                        64
                    } else {
                        32
                    }
                )
            );
            for p in img.pixels() {
                assert!(p[3] == 0 || palette.contains(&p.0));
                if matches!(id, WALL | FLOOR | art::PLANKS | art::OAK_DOOR) {
                    assert_eq!(p[3], 255)
                }
            }
            assert!(unique.insert(img.into_raw()), "duplicate frame for {id}");
        }
    }
    for (id, name, _) in ART_TRIAL {
        editor.choose(id);
        assert_eq!(editor.copy(), trial_art(name));
    }
}

#[test]
fn clips_keep_their_anchors_and_end_on_the_right_pose() {
    let mut e = Editor::new();
    e.choose(TORCH);
    let base = e.copy();
    for i in 0..=4 {
        e.frame = e.lib.animation_frame(TORCH, i as f32 * 0.16).unwrap();
        assert_eq!(e.frame, i % 4);
        assert_eq!(
            &e.copy().as_raw()[32 * 4 * 12..],
            &base.as_raw()[32 * 4 * 12..]
        );
    }
    e.choose(SKELETON);
    let standing = e.copy();
    for (i, frame) in [0, 2, 4, 2, 0].into_iter().enumerate() {
        e.frame = e.lib.animation_frame(SKELETON, i as f32 * 0.32).unwrap();
        assert_eq!(e.frame, frame);
        assert_eq!(
            &e.copy().as_raw()[32 * 4 * 44..],
            &standing.as_raw()[32 * 4 * 44..]
        );
    }
    assert_eq!(CLIPS[3].at(10.), 11);
    let poses: BTreeSet<_> = CLIPS
        .iter()
        .flat_map(|c| c.frames.iter().copied())
        .collect();
    assert_eq!(poses, (0..12).collect());
}

#[test]
fn skeleton_inspector_edits_one_pose_and_keeps_it_selected_on_undo() {
    let mut e = Editor::crypt_fixture();
    e.select([0, -7]);
    let click = |e: &mut Editor, action| {
        e.compose([1536, 960], 1.14, [0.; 3]);
        let r = e.hits.iter().find(|h| h.action == action).unwrap().rect;
        e.motion([r.cx(), r.cy()]);
        e.press(false);
        e.release();
    };
    click(&mut e, Action::ArtPanel);
    click(&mut e, Action::Clip(2));
    click(&mut e, Action::Frame(6));
    assert_eq!(e.frame, 6);
    let pose = e.copy();
    let pixels = RgbaImage::from_pixel(32, 64, image::Rgba([1, 2, 3, 255]));
    e.paste(pixels.clone());
    assert_eq!(e.copy(), pixels);
    let mut reopened = Editor::new();
    reopened.load(&e.encode()).unwrap();
    reopened.choose(SKELETON);
    assert_eq!(reopened.copy(), trial_art("skeleton"));
    reopened.frame = 6;
    assert_eq!(reopened.copy(), pixels);
    e.history(false);
    assert!(e.art_panel);
    assert_eq!(e.clip, 2);
    assert_eq!(e.frame, 6);
    assert_eq!(e.copy(), pose);
}

#[test]
fn legacy_art_promotes_only_exact_old_sizes() {
    let mut e = Editor::new();
    let mut project = Project::starter();
    project.art.push(Replacement {
        brush: art::OAK_DOOR,
        frame: 0,
        pixels: vec![199; 16 * 16 * 4],
    });
    e.load(&serde_json::to_vec(&project).unwrap()).unwrap();
    e.choose(art::OAK_DOOR);
    assert_eq!(e.copy().into_raw(), vec![199; 32 * 64 * 4]);
    project.art[0].pixels.pop();
    assert!(e.load(&serde_json::to_vec(&project).unwrap()).is_err());
}

#[test]
#[ignore = "Requires a GPU. Writes the animation preview at 12.5 fps."]
fn render_clips() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    std::fs::create_dir_all("target/clips").unwrap();
    for i in 0..16 {
        let t = i as f32 * 0.08;
        let c = &mut e.canvas;
        c.begin([960, 320], 1.);
        c.fill(c.screen, INK);
        for col in 0..5 {
            let (title, uv) = if col == 0 {
                ("Torch", e.lib.animated(TORCH, t))
            } else {
                let clip = CLIPS[col - 1];
                let frame = if col == 4 && t < 0.32 {
                    0
                } else {
                    clip.at(t - if col == 4 { 0.32 } else { 0. })
                };
                (clip.name, e.lib.uv(SKELETON, frame))
            };
            let x = col as f32 * 192.;
            let card = rect(x + 4., 4., 184., 312.);
            c.gradient(card, rgb(0x1b2a39), rgb(0x0d1724));
            c.edge(card, 1., rgb(0x4d4539));
            let bounds = if col == 0 {
                rect(x + 16., 60., 160., 160.)
            } else {
                rect(x + 32., 12., 128., 256.)
            };
            c.sprite(bounds, uv, WHITE);
            c.label(title, rect(x, 271., 192., 38.), 22., TEXT);
        }
        let bytes = read_frame(&mut gpu, c, 960, 320);
        image::save_buffer(
            format!("target/clips/frame-{i:02}.png"),
            &bytes,
            960,
            320,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
}

#[test]
fn style_preview_is_independent_of_the_project_and_search() {
    let mut e = Editor::new();
    let before = e.encode();
    e.key("Tab");
    e.compose([1024, 700], 1., [0.; 3]);
    assert!(!e.hits.iter().any(|h| matches!(h.action, Action::Style(_))));
    e.key("5");
    assert_eq!(e.preview, Style::Woodcut as u32);
    e.key("/");
    e.key("3");
    assert_eq!(e.query, "3");
    assert_eq!(e.preview, Style::Woodcut as u32);
    e.key("Escape");
    e.play();
    for (n, style) in Style::ALL.iter().enumerate() {
        e.key(&(n + 1).to_string());
        assert_eq!(e.preview, *style as u32);
    }
    e.play();
    assert_eq!(e.preview, Style::Woodcut as u32);
    assert!(!e.dirty());
    assert_eq!(e.encode(), before);
    e.load(&before).unwrap();
    assert_eq!(e.preview, Style::FirstLight as u32);
}

#[test]
#[ignore = "Requires a GPU. Writes matched style previews under target/styles."]
fn render_styles() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut editor = Editor::crypt_fixture();
    std::fs::create_dir_all("target/styles").unwrap();
    for (name, camera) in [
        ("crypt", editor.camera),
        (
            "threshold",
            Camera {
                y: -2.,
                pitch: -0.02,
                ..Camera::default()
            },
        ),
    ] {
        let view = view::View {
            angle: Perspective::FirstPerson,
            zoom: 1.,
            lib: &editor.lib,
            rules: &editor.state.project.rules,
            map: &editor.state.project.maps[editor.state.map],
            camera,
            time: 0.,
            opened: &editor.opened,
            preview: None,
        };
        let (w, h) = (1280, 800);
        let mut sheet = RgbaImage::new(2 * w, 2 * (h + 80));
        for style in Style::ALL {
            editor.canvas.begin([w, h], 1.);
            let screen = editor.canvas.screen;
            view.scene(
                &mut editor.canvas,
                screen,
                None,
                editor.state.project.styles.get(style as u32),
            );
            let pixels = read_frame(&mut gpu, &mut editor.canvas, w, h);
            let path = format!("target/styles/{name}-{}.png", style as u32);
            let frame = RgbaImage::from_raw(w, h, pixels).unwrap();
            frame.save(path).unwrap();
            if style == Style::FirstLight {
                continue;
            }
            if name == "crypt" && matches!(style, Style::Classic | Style::Woodcut) {
                let count = frame.pixels().map(|p| p.0).collect::<BTreeSet<_>>().len();
                assert_eq!(count, if style == Style::Classic { 16 } else { 2 });
            }
            let index = style as i64 - 1;
            let x = index % 2 * w as i64;
            let y = index / 2 * (h + 80) as i64;
            let c = &mut editor.canvas;
            c.begin([w, 80], 1.);
            c.slate(c.screen, 1., 0.68);
            c.text(
                style.name(),
                rect(36., 0., 1100., 80.),
                40.,
                Face::Title,
                TEXT,
                false,
            );
            c.label(
                &format!("0{}", index + 2),
                rect(1160., 0., 90., 80.),
                32.,
                GOLD,
            );
            let heading = RgbaImage::from_raw(w, 80, read_frame(&mut gpu, c, w, 80)).unwrap();
            image::imageops::replace(&mut sheet, &heading, x, y);
            image::imageops::replace(&mut sheet, &frame, x, y + 80);
        }
        sheet.save(format!("target/styles/{name}.png")).unwrap();
    }
}

#[test]
fn style_panel_previews_and_commits_one_project_edit() {
    use StyleAction::*;
    let mut e = Editor::new();
    for m in &mut e.state.project.maps {
        m.visual.style = None;
    }
    e.state.project.styles = Default::default();
    let original = e.encode();
    assert!(
        serde_json::from_slice::<serde_json::Value>(&original)
            .unwrap()
            .get("styles")
            .is_none()
    );
    let click = |e: &mut Editor, action| {
        e.compose([1024, 700], 1., [0.; 3]);
        let r = e
            .hits
            .iter()
            .find(|h| h.action == Action::Inspect(action))
            .unwrap_or_else(|| panic!("Missing {action:?}"))
            .rect;
        e.motion([r.cx(), r.cy()]);
        e.press(false);
        e.release();
    };
    click(&mut e, Open);
    click(&mut e, Section(super::Section::Artwork));
    click(&mut e, Palette(1));
    click(&mut e, Section(super::Section::Fx));
    click(&mut e, Grade(1));
    assert_eq!(e.encode(), original);
    click(&mut e, Cancel);
    assert!(e.draft.is_none() && !e.dirty());
    click(&mut e, Open);
    click(&mut e, Section(super::Section::Artwork));
    click(&mut e, Palette(1));
    click(&mut e, Section(super::Section::Fx));
    click(&mut e, Grade(1));
    click(&mut e, Slider(None));
    click(&mut e, Page(1));
    click(&mut e, Tint(0));
    click(&mut e, Swatch(0xff004d));
    click(&mut e, Page(2));
    click(&mut e, Slider(Some(14)));
    click(&mut e, Apply);
    assert!(e.draft.is_none());
    let colors = &e.state.project.styles.current().colors;
    assert_eq!(colors.strength, 50);
    assert_eq!(colors.grade().values[14], 50);
    assert_eq!(colors.grade().colors[0], 0xff004d);
    assert_eq!(colors.palette.as_ref().unwrap().name, "PICO-8");
    let revised = e.encode();
    e.history(false);
    assert_eq!(e.encode(), original);
    e.history(true);
    assert_eq!(e.encode(), revised);
    let mut reopened = Editor::new();
    reopened.load(&revised).unwrap();
    assert_eq!(reopened.encode(), revised);
    let mut broken = reopened.state.project.clone();
    broken.styles.edit().colors.fx.active = 99;
    assert!(
        reopened
            .load(&serde_json::to_vec(&broken).unwrap())
            .is_err()
    );
    assert_eq!(reopened.encode(), revised);
}

#[test]
fn brush_rules_follow_every_torch_frame_and_pasted_source() {
    use StyleAction::*;
    let mut e = Editor::new();
    e.choose(TORCH);
    let frame_count = e.lib.brush(TORCH).frames.len();
    let mut common = None::<BTreeSet<_>>;
    for i in 0..frame_count {
        e.frame = i;
        let pixels = e.copy();
        let set = pixels
            .pixels()
            .filter(|p| p[3] != 0)
            .map(|p| p.0)
            .collect::<BTreeSet<_>>();
        common = Some(common.map_or_else(
            || set.clone(),
            |old| old.intersection(&set).copied().collect(),
        ));
    }
    let pixel = common.unwrap().into_iter().next().unwrap();
    let original = e.copy();
    let (x, y, _) = original
        .enumerate_pixels()
        .find(|(_, _, p)| p.0 == pixel)
        .unwrap();
    let r = rect(0., 0., original.width() as f32, original.height() as f32);
    e.mouse = [x as f32 + 0.5, y as f32 + 0.5];
    for action in [Open, Palette(1), Page(3), Pick, Swatch(0x1234ff), Apply] {
        e.style_action(action, r);
    }
    e.sync_colors();
    let display = e.canvas.mapped_pixels.take().unwrap();
    for i in 0..frame_count {
        let uv = e.lib.uv(TORCH, i);
        let at = |img: &RgbaImage| {
            image::imageops::crop_imm(img, uv.x as u32, uv.y as u32, uv.w as u32, uv.h as u32)
                .to_image()
        };
        let mut count = 0;
        for (a, b) in at(&e.lib.pixels).pixels().zip(at(&display).pixels()) {
            assert_eq!(a[3], b[3]);
            if a.0 == pixel {
                assert_eq!(b.0, [0x12, 0x34, 0xff, pixel[3]]);
                count += 1;
            }
        }
        assert!(count > 0);
    }
    assert_eq!(e.copy(), original);
    let image = RgbaImage::from_pixel(original.width(), original.height(), image::Rgba(pixel));
    e.paste(image.clone());
    e.sync_colors();
    let uv = e.lib.uv(TORCH, e.frame);
    assert_eq!(
        e.canvas.mapped_pixels.as_ref().unwrap()[(uv.x as u32, uv.y as u32)].0,
        [0x12, 0x34, 0xff, pixel[3]]
    );
    assert_eq!(e.copy(), image);
    e.history(false);
    assert_eq!(e.copy(), original);
}

#[test]
#[ignore = "Requires a GPU. Writes live project color previews to target/."]
fn render_project_colors() {
    use StyleAction::*;
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Three;
    let r = Rect::default();
    for action in [Open, Palette(1), Palette(1), Grade(1), Grade(1)] {
        e.style_action(action, r);
    }
    for (name, w, h, page) in [
        ("colors", 1536, 960, 0),
        ("colors-brush", 1024, 700, 3),
        ("colors-tint", 1024, 700, 1),
    ] {
        e.style_action(
            Section(if page == 3 {
                super::Section::Artwork
            } else {
                super::Section::Fx
            }),
            r,
        );
        e.style_action(Page(page), r);
        e.compose([w, h], 1.14, [0.; 3]);
        RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    }
    let render = |e: &mut Editor, gpu: &mut gpu::Gpu| {
        e.sync_colors();
        e.canvas.begin([640, 400], 1.);
        let view = view::View {
            angle: Perspective::FirstPerson,
            zoom: 1.,
            lib: &e.lib,
            rules: &e.state.project.rules,
            map: &e.state.project.maps[e.state.map],
            camera: e.camera,
            time: 0.,
            opened: &e.opened,
            preview: None,
        };
        let screen = e.canvas.screen;
        view.scene(
            &mut e.canvas,
            screen,
            None,
            e.state
                .project
                .styles
                .display(e.preview, e.draft.as_ref(), e.drag),
        );
        read_frame(gpu, &mut e.canvas, 640, 400)
    };
    let preview = render(&mut e, &mut gpu);
    e.style_action(Apply, r);
    assert!(preview == render(&mut e, &mut gpu));
    e.style_action(Open, r);
    e.style_action(Grade(-1), r);
    assert!(preview != render(&mut e, &mut gpu));
    e.style_action(Cancel, r);
    assert!(preview == render(&mut e, &mut gpu));
    e.history(false);
    assert!(preview != render(&mut e, &mut gpu));
    e.history(true);
    assert!(preview == render(&mut e, &mut gpu));
}

#[test]
fn named_styles_round_trip_with_independent_techniques_and_palettes() {
    use StyleAction::*;
    let mut e = Editor::new();
    let before = e.encode();
    let r = rect(0., 0., 100., 10.);
    e.style_action(Open, r);
    e.style_action(Duplicate, r);
    e.style_action(Rename, r);
    e.key("Pale Dawn");
    e.key("Enter");
    e.mouse = [0., 0.];
    e.adjust_style(r, styles::Control::Gloss);
    e.style_action(Palette(1), r);
    e.style_action(Technique(-1), r);
    e.style_action(Ink(1), r);
    e.style_action(Swatch(0xff004d), r);
    e.style_action(Technique(1), r);
    let first = e.draft.as_ref().unwrap().book.active;
    e.style_action(Duplicate, r);
    e.style_action(Palette(1), r);
    e.style_action(Technique(-1), r);
    e.style_action(Apply, r);
    let revised = e.encode();
    let mut reopened = Editor::new();
    reopened.load(&revised).unwrap();
    assert_eq!(reopened.encode(), revised);
    let book = &reopened.state.project.styles;
    assert_eq!(book.custom.len(), 3);
    assert_eq!(book.get(first).name, "Pale Dawn");
    assert_eq!(book.get(first).settings().get(styles::Control::Gloss), 0);
    assert_eq!(
        book.get(first).colors.palette.as_ref().unwrap().name,
        "PICO-8"
    );
    assert_eq!(
        book.current().colors.palette.as_ref().unwrap().name,
        "Steam Lords"
    );
    assert_eq!(book.current().technique, Style::Woodcut);
    assert_eq!(book.current().settings().inks[&1], 0xff004d);
    assert_eq!(reopened.preview, book.active);
    e.history(false);
    assert_eq!(e.encode(), before);
    e.history(true);
    assert_eq!(e.encode(), revised);
    let mut malformed = e.state.project.clone();
    malformed.styles.edit().settings_mut().inks.insert(20, 0);
    assert!(e.load(&serde_json::to_vec(&malformed).unwrap()).is_err());
    assert_eq!(e.encode(), revised);
}

#[test]
fn legacy_project_colors_become_a_first_light_copy() {
    let mut e = Editor::new();
    let mut old: serde_json::Value = serde_json::from_slice(&e.encode()).unwrap();
    old.as_object_mut().unwrap().remove("styles");
    old["maps"][4]["visual"]
        .as_object_mut()
        .unwrap()
        .remove("style");
    old["colors"] = serde_json::json!({"fx":{"active":2},"strength":74});
    e.load(&serde_json::to_vec(&old).unwrap()).unwrap();
    let book = &e.state.project.styles;
    assert_eq!(book.current().technique, Style::FirstLight);
    assert_eq!(book.current().colors.strength, 74);
    assert_eq!(book.current().colors.fx.active, 2);
    assert!(book.get(0).colors.is_default());
    assert!(!e.dirty());
}

#[test]
#[ignore = "Requires a GPU. Verifies every style control on a fixed scene."]
fn render_style_inspector() {
    use StyleAction::*;
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Three;
    let r = Rect::default();
    let render = |e: &mut Editor, gpu: &mut gpu::Gpu| {
        e.sync_colors();
        e.canvas.begin([512, 320], 1.);
        let view = view::View {
            angle: Perspective::FirstPerson,
            zoom: 1.,
            lib: &e.lib,
            rules: &e.state.project.rules,
            map: &e.state.project.maps[e.state.map],
            camera: e.camera,
            time: 0.,
            opened: &e.opened,
            preview: None,
        };
        let screen = e.canvas.screen;
        view.scene(
            &mut e.canvas,
            screen,
            None,
            e.state
                .project
                .styles
                .display(e.preview, e.draft.as_ref(), e.drag),
        );
        read_frame(gpu, &mut e.canvas, 512, 320)
    };
    let original = render(&mut e, &mut gpu);
    for style in Style::ALL {
        e.preview = style as u32;
        e.style_action(Open, r);
        let base = render(&mut e, &mut gpu);
        for &control in style.controls(false).iter().chain(style.controls(true)) {
            let (_, min, default, max) = control.spec();
            let change = if default == min || control == styles::Control::Scale {
                max
            } else {
                min
            };
            e.draft
                .as_mut()
                .unwrap()
                .book
                .edit()
                .settings_mut()
                .values
                .insert(control, change);
            assert!(render(&mut e, &mut gpu) != base, "{style:?} {control:?}");
            e.draft
                .as_mut()
                .unwrap()
                .book
                .edit()
                .settings_mut()
                .values
                .clear();
        }
        e.style_action(Cancel, r);
    }
    // Custom Woodcut inks must remain the only colors after grading.
    e.preview = Style::Woodcut as u32;
    for action in [
        Open,
        Ink(0),
        Swatch(0x332244),
        Ink(1),
        Swatch(0xffaacc),
        Grade(1),
    ] {
        e.style_action(action, r);
    }
    let inks = render(&mut e, &mut gpu);
    let unique = inks
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&[r, g, b, _]| [r, g, b])
        .collect::<BTreeSet<_>>();
    assert_eq!(
        unique,
        BTreeSet::from([[0x33, 0x22, 0x44], [0xff, 0xaa, 0xcc]])
    );
    e.style_action(Cancel, r);
    e.preview = 0;
    e.style_action(Open, r);
    for action in [Palette(1), Palette(1), Grade(1), Grade(1), Rename] {
        e.style_action(action, r);
    }
    e.key("Ember Vault");
    e.key("Enter");
    let a = e.draft.as_mut().unwrap().book.edit();
    a.settings_mut().values.extend([
        (styles::Control::Ambient, 130),
        (styles::Control::Gloss, 75),
        (styles::Control::Reach, 120),
        (styles::Control::Glow, 125),
    ]);
    let preview = render(&mut e, &mut gpu);
    assert!(preview != original);
    e.style_action(Compare, r);
    assert!(render(&mut e, &mut gpu) == original);
    e.release();
    assert!(render(&mut e, &mut gpu) == preview);
    for (name, tab, w, h) in [
        ("style-inspector", super::Section::Rendering, 1536, 960),
        ("style-air", super::Section::Atmosphere, 1024, 700),
        ("style-inks", super::Section::Rendering, 1024, 700),
    ] {
        if name == "style-inks" {
            e.key("2");
        }
        e.style_action(Section(tab), r);
        e.compose([w, h], 1.14, [0.; 3]);
        RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    }
}

#[test]
fn output_picker_imports_persist_offline_and_are_independent_of_artwork() {
    use super::style_editor::OutputField;
    use crate::rpg_color::{output, palette};
    use StyleAction::*;
    let mut e = Editor::new();
    let before = e.encode();
    let click = |e: &mut Editor, action| {
        e.compose([1024, 700], 1., [0.; 3]);
        let hit = Action::Inspect(action);
        let r = e
            .hits
            .iter()
            .find(|h| h.action == hit)
            .unwrap_or_else(|| panic!("Missing {action:?}"))
            .rect;
        e.motion([r.cx(), r.cy()]);
        assert_eq!(e.hit().unwrap().action, hit);
        e.press(false);
        e.release();
    };
    e.key("Tab");
    click(&mut e, Open);
    click(&mut e, Section(super::Section::Output));
    click(&mut e, Lospec);
    e.key("Ink");
    e.key("3");
    assert_eq!(e.preview, 0);
    let sample = palette::Palette {
        name: "Ink3".into(),
        author: "Artist".into(),
        colors: vec![0x070d10, 0x629398, 0xf2e9e4],
    };
    let search = e.draft.as_mut().unwrap().lospec.as_mut().unwrap();
    assert_eq!(search.query, "Ink3");
    search.entries.push(sample.clone());
    click(&mut e, Result(0));
    click(&mut e, Pattern(1));
    click(&mut e, OutputSlider(OutputField::Amount));
    click(&mut e, OutputSlider(OutputField::Scale));
    click(&mut e, OutputSlider(OutputField::Strength));
    let color = &e.draft.as_ref().unwrap().book.current().colors;
    assert_eq!(color.output.palette.as_ref(), Some(&sample));
    assert_eq!(color.output.amount, 50);
    assert_eq!(color.output.strength, 50);
    assert_eq!(color.output.dither, output::Dither::Bayer2);
    assert!(color.palette.is_none());
    click(&mut e, Section(super::Section::Artwork));
    click(&mut e, Palette(-1));
    click(&mut e, Lospec);
    e.key("Escape");
    assert!(!e.finding_palette());
    assert_eq!(e.encode(), before);
    click(&mut e, Apply);
    let revised = e.encode();
    e.history(false);
    assert_eq!(e.encode(), before);
    e.history(true);
    assert_eq!(e.encode(), revised);
    e.load(&revised).unwrap();
    let book = &e.state.project.styles;
    assert_eq!(book.imports, std::slice::from_ref(&sample));
    assert_eq!(book.current().colors.output.palette.as_ref(), Some(&sample));
    assert_eq!(book.current().colors.palette.as_ref(), Some(&sample));
    let mut invalid = e.state.project.clone();
    invalid.styles.edit().colors.output.scale = 0;
    assert!(e.load(&serde_json::to_vec(&invalid).unwrap()).is_err());
    assert_eq!(e.encode(), revised);
}

#[test]
#[ignore = "Requires a GPU. Checks the display palette and writes target/output.png."]
fn render_output_palette() {
    use crate::rpg_color::{
        output::{Dither, Output},
        palette,
    };
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    let r = Rect::default();
    let source = e.copy();
    e.mode = Mode::Three;
    e.style_action(StyleAction::Open, r);
    e.style_action(StyleAction::Section(Section::Output), r);
    let output = Output {
        palette: Some(palette::PRESETS[0].palette()),
        dither: Dither::Bayer4,
        scale: 2,
        ..Output::default()
    };
    e.draft.as_mut().unwrap().book.edit().colors.output = output.clone();
    e.compose([1536, 960], 1.14, [0.; 3]);
    RgbaImage::from_raw(1536, 960, read_frame(&mut gpu, &mut e.canvas, 1536, 960))
        .unwrap()
        .save("target/output.png")
        .unwrap();
    // A compact screen still has a reachable Output tab and import button.
    e.style_action(StyleAction::Lospec, r);
    let picker = e.draft.as_mut().unwrap().lospec.as_mut().unwrap();
    picker.query = "PICO".into();
    picker.entries.push(palette::PRESETS[0].palette());
    e.compose([1024, 700], 1., [0.; 3]);
    RgbaImage::from_raw(1024, 700, read_frame(&mut gpu, &mut e.canvas, 1024, 700))
        .unwrap()
        .save("target/output-picker.png")
        .unwrap();
    e.style_action(StyleAction::Back, r);
    assert_eq!(source, e.copy());
    let palette = &output.palette.as_ref().unwrap().colors;
    let unpack = |p: &[u8]| u32::from_be_bytes([0, p[0], p[1], p[2]]);
    for technique in Style::ALL {
        e.draft.as_mut().unwrap().book.edit().technique = technique;
        e.sync_colors();
        e.canvas.begin([512, 320], 1.);
        let view = view::View {
            angle: Perspective::FirstPerson,
            zoom: 1.,
            lib: &e.lib,
            rules: &e.state.project.rules,
            map: &e.state.project.maps[e.state.map],
            camera: e.camera,
            time: 0.,
            opened: &e.opened,
            preview: None,
        };
        let screen = e.canvas.screen;
        view.scene(
            &mut e.canvas,
            screen,
            None,
            e.draft.as_ref().unwrap().book.current(),
        );
        let frame = read_frame(&mut gpu, &mut e.canvas, 512, 320);
        let inks = frame
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| unpack(p))
            .collect::<BTreeSet<_>>();
        assert!(
            inks.len() > 1 && inks.iter().all(|c| palette.contains(c)),
            "{technique:?} {inks:?}"
        );
    }
    for dither in Dither::ALL {
        let cfg = Output {
            dither,
            ..output.clone()
        };
        e.draft.as_mut().unwrap().book.edit().colors.output = cfg.clone();
        let mapper = cfg.mapper();
        e.sync_colors();
        e.canvas.begin([64, 32], 1.);
        let samples = [0x372235, 0x808080, 0xb08344, 0x1266a2];
        for (i, &c) in samples.iter().enumerate() {
            e.canvas
                .quad(rect(i as f32 * 16., 0., 16., 16.), r, rgb(c), rgb(c), 19);
        }
        e.canvas.fill(rect(0., 16., 64., 16.), rgb(0x123456));
        let pixels = read_frame(&mut gpu, &mut e.canvas, 64, 32);
        for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (i % 64, i / 64);
            let expected = if y < 16 {
                mapper.map(samples[x / 16], [x as u32, y as u32])
            } else {
                0x123456
            };
            assert_eq!(unpack(p), expected, "{dither:?} ({x}, {y})");
        }
    }
}

#[test]
#[ignore = "Requires a GPU. Renders the Map inspector, daylight and map transitions."]
fn render_overland() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    e.map_panel = true;
    let mut frame = |e: &mut Editor, name: &str| {
        e.compose([1024, 704], 1., [0.; 3]);
        let image =
            RgbaImage::from_raw(1024, 704, read_frame(&mut gpu, &mut e.canvas, 1024, 704)).unwrap();
        image.save(format!("target/{name}.png")).unwrap();
        image
    };
    e.select(CRYPT_GATE);
    frame(&mut e, "overland-plan");
    e.mode = Mode::Three;
    e.selected = None;
    frame(&mut e, "map-settings");
    e.play();
    let day = frame(&mut e, "overland");
    e.playing.as_mut().unwrap().clock.minute = 1080;
    frame(&mut e, "overland-dusk");
    e.playing.as_mut().unwrap().clock.minute = 0;
    let night = frame(&mut e, "overland-night");
    let sky = |img: &RgbaImage| img.get_pixel(450, 96).0[1];
    assert!(sky(&day) > sky(&night));
    e.camera = Arrival {
        point: CRYPT_APPROACH,
        ..Default::default()
    }
    .camera();
    e.interact();
    assert_eq!(e.state.map, 1);
    e.start = Instant::now() - std::time::Duration::from_millis(600);
    e.entry.as_mut().unwrap().timeline.start_ms = 0;
    let fade = frame(&mut e, "entry-fade");
    assert!(fade.get_pixel(512, 352).0[0] < 18);
    e.clear_entry();
    frame(&mut e, "crypt-arrival");
    e.camera.y = 6.;
    e.camera.yaw = std::f32::consts::PI;
    e.interact();
    assert_eq!(e.state.map, 0);
    e.start = Instant::now() - std::time::Duration::from_millis(700);
    e.entry.as_mut().unwrap().timeline.start_ms = 0;
    frame(&mut e, "entry-blend");
    assert!(e.canvas.capture.is_none());
    e.clear_entry();
    e.play();
    e.switch_map(1);
    frame(&mut e, "crypt-settings");
    for (i, name) in [(2, "cellar"), (3, "vault")] {
        e.switch_map(i);
        e.play();
        frame(&mut e, name);
        e.play();
    }
}

#[test]
#[ignore = "Requires a GPU. Captures the torchlit hill and the canyon comparison without the Play HUD."]
fn render_overland_header() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    e.play();
    e.sync_colors();
    let mut capture = |e: &mut Editor, name: &str, camera, w, h| {
        e.canvas.begin([w, h], 1.);
        e.canvas.minute = 1092.;
        let screen = e.canvas.screen;
        let view = view::View {
            angle: Perspective::FirstPerson,
            zoom: 1.,
            lib: &e.lib,
            rules: &e.state.project.rules,
            map: &e.state.project.maps[e.state.map],
            camera,
            time: 0.,
            opened: &e.opened,
            preview: None,
        };
        let style = e.state.project.styles.get(e.preview);
        view.scene(&mut e.canvas, screen, None, style);
        RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    };
    let hill = Camera {
        y: 16.,
        pitch: -0.225,
        x: 0.,
        yaw: 0.,
        ..Default::default()
    };
    capture(&mut e, "overland-header", hill, 1152, 740);
    // Hold camera, clock and flame frame still for the homepage comparison.
    let bank = Camera {
        x: -3.,
        y: 11.,
        yaw: 0.39,
        pitch: -0.30,
        ..Default::default()
    };
    capture(&mut e, "canyon-water", bank, 1152, 672);
    e.map_mut().water.clear();
    capture(&mut e, "canyon-dry", bank, 1152, 672);
}

#[test]
fn linked_play_restores_editor_and_keeps_time_and_local_doors() {
    let mut e = Editor::new();
    let original = e.encode();
    assert!(e.map().visual.outdoors);
    assert_eq!(e.map().name, "Overland");
    e.play();
    let clock = e.playing.as_ref().unwrap().clock;
    // The isometric camera looks northeast across the cemetery.
    for offset in 1..=4 {
        let p = [CRYPT_GATE[0] - offset, CRYPT_GATE[1] + offset];
        assert!(
            !matches!(e.cells()[&p].object, Some(25 | 26 | 27)),
            "tree at {p:?}"
        );
    }
    for p in [
        [0, 4],
        [0, 3],
        [-1, 2],
        [-2, 1],
        [-3, 0],
        [-4, -1],
        [-5, -2],
        [-5, -3],
    ] {
        assert!(e.passable(p), "{p:?}");
    }
    e.camera = Arrival {
        point: CRYPT_APPROACH,
        ..Default::default()
    }
    .camera();
    assert!(!e.passable(CRYPT_GATE));
    e.compose([1024, 700], 1., [0.; 3]);
    let hint = e
        .hits
        .iter()
        .find(|h| h.action == Action::Interact)
        .unwrap()
        .rect;
    e.motion([hint.cx(), hint.cy()]);
    assert!(e.hit().unwrap().action == Action::Interact);
    e.press(false);
    e.release();
    assert_eq!(e.map().name, "Crypt");
    assert_eq!(e.camera.point(), [0, 1]);
    assert_eq!(
        e.entry.as_ref().unwrap().timeline.transition.kind,
        crate::rpg_visual::TransitionKind::Fade
    );
    e.camera.y = -3.;
    e.interact();
    assert!(e.passable([0, -4]));
    for (point, turn, map, style) in [
        ([-11, 0], 3, "Cellar", 1),
        ([-7, 0], 3, "Crypt", 0),
        ([11, 0], 1, "Vault", 2),
        ([0, 5], 2, "Crypt", 0),
        ([0, 6], 2, "Overland", 0),
    ] {
        e.camera = Arrival {
            level: 0,
            point,
            facing: turn,
        }
        .camera();
        e.key("f");
        assert_eq!(e.map().name, map);
        assert!(e.passable(e.camera.point()));
        assert_eq!(e.preview, style);
        if map == "Crypt" {
            assert!(e.passable([0, -4]));
        }
        assert_eq!(e.playing.as_ref().unwrap().clock, clock);
    }
    assert_eq!(e.camera.point(), CRYPT_APPROACH);
    e.key("Escape");
    assert_eq!(e.state.map, 0);
    assert_eq!(e.camera.point(), e.map().arrival.point);
    assert!(e.entry.is_none() && e.opened.is_empty());
    assert_eq!(e.encode(), original);
}

#[test]
fn map_panel_assignment_clock_and_links_round_trip() {
    use crate::rpg_visual::TransitionKind::*;
    use MapAction as M;
    let mut e = Editor::new();
    let click = |e: &mut Editor, action: Action| {
        e.compose([1024, 700], 1., [0.; 3]);
        let r = e
            .hits
            .iter()
            .find(|h| h.action == action)
            .unwrap_or_else(|| panic!("Missing {action:?}"))
            .rect;
        e.motion([r.cx(), r.cy()]);
        assert!(e.hit().unwrap().action == action);
        e.press(false);
        e.release();
    };
    let change = |e: &mut Editor, a| click(e, Action::MapSettings(a));
    click(&mut e, Action::Map(0));
    change(&mut e, M::Rename);
    e.key("West Road");
    e.key("Enter");
    assert_eq!(e.map().name, "West Road");
    change(&mut e, M::ProjectStyle(1));
    assert_eq!(e.preview, 1);
    change(&mut e, M::Style(-1));
    assert_eq!(e.preview, 5);
    change(&mut e, M::Edit);
    e.style_action(StyleAction::Duplicate, Rect::default());
    e.style_action(StyleAction::Apply, Rect::default());
    assert_eq!(e.state.project.styles.active, 1);
    assert_eq!(e.map().visual.style, Some(6));
    change(&mut e, M::Time);
    change(&mut e, M::Rate);
    assert_eq!(e.state.project.clock.ms_per_minute, 250);
    e.camera.y = -2.;
    change(&mut e, M::SetArrival);
    e.select(CRYPT_GATE);
    change(&mut e, M::Link(1));
    assert_eq!(e.map().cells[&CRYPT_GATE].gate.unwrap().map, 3);
    e.history(false);
    assert_eq!(e.map().cells[&CRYPT_GATE].gate.unwrap().map, 2);
    click(&mut e, Action::Map(1));
    assert_eq!(e.preview, 0);
    change(&mut e, M::Kind(Blend));
    change(&mut e, M::Duration);
    change(&mut e, M::Kind(Fade));
    change(&mut e, M::Color(0x405a70));
    let before = e.encode();
    change(&mut e, M::Replay);
    assert!(e.entry.is_some() && e.mode == Mode::Three);
    assert_eq!(before, e.encode());
    e.history(false);
    assert_ne!(e.map().visual.entry.color, 0x405a70);
    e.history(true);
    assert_eq!(before, e.encode());
    e.load(&before).unwrap();
    assert_eq!(e.camera.point(), [0, -2]);
    assert_eq!(e.preview, 6);
    assert_eq!(before, e.encode());
}

#[test]
fn legacy_maps_inherit_and_broken_references_are_rejected_atomically() {
    let mut e = Editor::new();
    let mut broken = e.state.project.clone();
    let original = e.encode();
    broken.maps[0].visual.style = Some(500);
    assert!(e.load(&serde_json::to_vec(&broken).unwrap()).is_err());
    broken.maps[0].visual.style = None;
    broken.maps[1].id = 99;
    assert!(e.load(&serde_json::to_vec(&broken).unwrap()).is_err());
    assert_eq!(e.encode(), original);
    let old=br#"{"maps":[{"name":"Old","cells":[]},{"name":"Lower","cells":[]}],"art":[],"styles":{"active":3,"custom":{}}}"#;
    e.load(old).unwrap();
    assert_eq!(e.preview, 3);
    assert_ne!(e.state.project.maps[0].id, e.state.project.maps[1].id);
    assert!(!e.map().visual.outdoors);
    assert_eq!(
        e.map().visual.entry.kind,
        crate::rpg_visual::TransitionKind::Instant
    );
    assert_eq!(e.state.project.clock.minute, 720);
}

#[test]
fn keyboard_turns_on_tap_and_hold_without_interfering_with_text() {
    let mut e = Editor::new();
    e.key("Left");
    assert_eq!(e.camera.yaw, 0.);
    for m in [Mode::Three, Mode::Mixed, Mode::Plan] {
        e.mode = m;
        if m == Mode::Plan {
            e.play();
        }
        for (left, right) in [("a", "d"), ("Left", "Right"), ("j", "l")] {
            let before = e.camera.yaw;
            e.key(left);
            assert!(e.camera.yaw < before);
            e.key(right);
            assert!((e.camera.yaw - before).abs() < 0.0001);
            e.last = Instant::now() - std::time::Duration::from_millis(30);
            e.key_down(right);
            assert_eq!(e.keyboard_movement(), [0., 0., 1.]);
            let tapped = e.camera.yaw;
            e.advance(e.keyboard_movement());
            assert!(e.camera.yaw > tapped);
            e.key_up(right);
            assert_eq!(e.keyboard_movement(), [0.; 3]);
            assert!(e.camera.yaw > before);
        }
        if e.playing.is_some() {
            e.play();
        }
    }
    e.mode = Mode::Three;
    let yaw = e.camera.yaw;
    e.key("/");
    e.key("j");
    e.key("Left");
    e.key("l");
    assert_eq!(e.query, "lj"); // Left moves the caret while the search field has focus.
    assert_eq!(e.camera.yaw, yaw);
    assert!(!e.dirty());
}

#[test]
fn strafe_does_not_use_doors_or_change_the_plan_tool() {
    let mut e = Editor::crypt_fixture();
    e.key_down("a");
    assert_eq!(e.keyboard_movement(), [0., -1., 0.]);
    e.key_up("a");
    e.key_down("e");
    assert!(e.tool == Tool::Erase);
    e.key_up("e");
    e.tool = Tool::Select;
    e.camera.y = -3.;
    for mode in [Mode::Mixed, Mode::Three, Mode::Plan] {
        e.mode = mode;
        if mode == Mode::Plan {
            e.play();
        }
        let open = e.passable([0, -4]);
        for (key, sign) in [("q", -1.), ("e", 1.)] {
            e.camera.x = 0.;
            e.key_down(key);
            assert_eq!(e.keyboard_movement(), [0., sign, 0.]);
            e.last = Instant::now() - std::time::Duration::from_millis(30);
            e.advance(e.keyboard_movement());
            assert!(e.camera.x * sign > 0.);
            assert_eq!(e.camera.yaw, 0.);
            assert_eq!(e.passable([0, -4]), open);
            assert!(e.tool == Tool::Select);
            e.key_up(key);
        }
        e.key_down("f");
        e.key_down("f");
        assert_ne!(e.passable([0, -4]), open);
        e.key_up("f");
        e.key_down("a");
        e.key_down("w");
        e.key_down("e");
        assert_eq!(e.keyboard_movement(), [1., 1., -1.]);
        e.clear_keys();
        assert_eq!(e.keyboard_movement(), [0.; 3]);
        e.camera.yaw = 0.;
    }
}

#[test]
fn toolbar_time_scrubs_the_world_in_one_edit_with_a_style_open() {
    let mut e = Editor::new();
    let action = Action::MapSettings(MapAction::Time);
    for (mode, size) in [
        (Mode::Plan, [850, 580]),
        (Mode::Mixed, [1024, 700]),
        (Mode::Three, [1920, 1080]),
    ] {
        e.mode = mode;
        e.compose(size, 1., [0.; 3]);
        let hit = |action| e.hits.iter().find(|h| h.action == action).unwrap().rect;
        let time = hit(action);
        assert!(time.x > hit(Action::Mode(Mode::Mixed)).right());
        assert!(time.right() < hit(Action::Play).x);
        assert!(time.bottom() <= 68. && time.w > 180.);
    }
    e.style_action(StyleAction::Open, Rect::default());
    let size = [1024, 700];
    e.compose(size, 1., [0.; 3]);
    let track = travel::clock_track(e.hits.iter().find(|h| h.action == action).unwrap().rect);
    e.motion([track.x, track.cy()]);
    e.press(false);
    assert_eq!(e.state.project.clock.minute, 0);
    e.motion([track.right(), track.cy()]);
    assert_eq!(e.state.project.clock.minute, 1435);
    e.motion([track.x + track.w * 1085. / 1435., track.cy()]);
    e.release();
    e.compose(size, 1., [0.; 3]);
    assert!(e.draft.is_some());
    assert_eq!(e.canvas.minute, 1085.);
    e.style_action(StyleAction::Cancel, Rect::default());
    e.play();
    assert_eq!(e.playing.as_ref().unwrap().clock.minute, 1085);
    e.play();
    e.history(false);
    assert_eq!(e.state.project.clock.minute, 720);
    assert!(!e.dirty());
}

#[test]
#[ignore = "Requires a GPU. Renders both tavern levels and the cellar."]
fn render_tavern() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    e.switch_map(4);
    e.mode = Mode::Three;
    e.floor_panel = true;
    for (level, name) in [(0, "tavern-plan"), (1, "tavern-upper")] {
        e.floor_action(FloorAction::Switch(level));
        e.mode = Mode::Plan;
        e.compose([1024, 704], 1., [0.; 3]);
        RgbaImage::from_raw(1024, 704, read_frame(&mut gpu, &mut e.canvas, 1024, 704))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    }
    e.camera.level = 0;
    e.play();
    for (name, x, y, level, yaw, pitch) in [
        ("tavern", 0., 4., 0, 0., 0.15),
        ("tavern-wing", -10., 4., 0, 0., 0.04),
        ("stairs", -3.5, 1.5, 0, 0., 0.26),
        ("gallery", 2., -5.25, 1, 2.8, -0.38),
        ("ramp", 5., -1., 0, std::f32::consts::PI, -0.45),
        ("downstairs", 4., 6., -1, 0., 0.),
    ] {
        e.camera = Camera {
            x,
            y,
            level,
            yaw,
            pitch,
        };
        e.compose([1024, 704], 1., [0.; 3]);
        RgbaImage::from_raw(1024, 704, read_frame(&mut gpu, &mut e.canvas, 1024, 704))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    }
}

#[test]
fn floors_panel_builds_from_plan_and_switches_to_the_landing() {
    let mut e = Editor::new();
    e.mode = Mode::Plan;
    let click = |e: &mut Editor, action| {
        e.compose([1024, 704], 1., [0.; 3]);
        let hit = e.hits.iter().find(|h| h.action == action).unwrap().rect;
        e.motion([hit.cx(), hit.cy()]);
        assert!(e.hit().unwrap().action == action);
        e.press(false);
        e.release();
    };
    click(&mut e, Action::Add);
    click(&mut e, Action::Floor(FloorAction::Toggle));
    click(
        &mut e,
        Action::Floor(FloorAction::Page(building::FloorPage::Stairs)),
    );
    click(&mut e, Action::Floor(FloorAction::Direction(1)));
    click(&mut e, Action::Floor(FloorAction::Paint(Build::Stairs)));
    e.compose([1024, 704], 1., [0.; 3]);
    e.motion(e.plan.xy(-2., 0.));
    e.press(false);
    e.release();
    assert!(e.cells()[&[-2, 0]].surface.incline.unwrap().stairs);
    click(&mut e, Action::Floor(FloorAction::Switch(1)));
    assert_eq!(e.camera.point(), [2, 0]);
    e.history(false);
    assert!(!e.map().has_level(1));
    assert_eq!(e.camera.level, 0);
}

#[test]
fn tavern_gate_returns_to_the_east_path() {
    let mut e = Editor::new();
    e.play();
    e.camera = Camera {
        x: 4.,
        y: 2.,
        yaw: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    e.interact();
    assert_eq!(e.map().name, "Tavern");
    assert_eq!(e.camera.point(), [0, 4]);
    e.camera.yaw = std::f32::consts::PI;
    e.interact();
    assert_eq!(e.state.map, 0);
    assert_eq!(e.camera.point(), [4, 2]);
}

#[test]
fn tavern_wing_walks_both_doors_after_reload() {
    let mut e = Editor::new();
    let project = e.encode();
    e.load(&project).unwrap();
    let [main, wing] = e.map().sections.as_slice() else {
        panic!("Expected hall and cask wing")
    };
    assert_eq!(main.group, wing.group);
    assert_eq!((main.front, wing.front), (0, 3));
    assert_eq!(wing.max[0] + 1, main.min[0]);
    assert_eq!(main.min[1], wing.min[1]);
    assert!(main.max[1] - wing.max[1] >= 4);
    assert!(e.map().section([4, 1]).is_none());
    assert_eq!((main.foundation, wing.foundation), (48, 48));
    assert_eq!(main.tiles, wing.tiles);
    assert_eq!(e.map().roof_partner(0), Some(1));
    let walk = |e: &mut Editor, dir: usize, tiles: usize| {
        let [dx, dz] = DIRECTIONS[dir].map(|n| n as f32);
        let map = e.state.map;
        for _ in 0..tiles * 10 {
            let (x, z) = (e.camera.x, e.camera.y);
            e.walk_to(x + dx * 0.1, z + dz * 0.1);
            if e.state.map != map {
                e.clear_entry();
                return;
            }
            assert_ne!((x, z), (e.camera.x, e.camera.y), "blocked at {x}, {z}");
        }
    };
    e.play();
    e.camera = Camera {
        x: 4.,
        y: 2.,
        ..Default::default()
    };
    walk(&mut e, 0, 3);
    assert_eq!(
        (e.map().name.as_str(), e.camera.point()),
        ("Tavern", [-10, 3])
    );
    walk(&mut e, 2, 1);
    walk(&mut e, 1, 10);
    walk(&mut e, 2, 2);
    assert_eq!((e.state.map, e.camera.point()), (0, [4, 2]));
    walk(&mut e, 1, 2);
    walk(&mut e, 3, 10);
    walk(&mut e, 2, 1);
    assert_eq!((e.state.map, e.camera.point()), (0, [4, 1]));
    assert!(e.camera.forward()[1] > 0.99);
    e.play();
    assert_eq!(e.encode(), project);
}

#[test]
fn tavern_routes_share_a_map_and_have_separate_support() {
    let mut e = Editor::new();
    e.switch_map(4);
    let original = e.encode();
    e.play();
    let walk = |e: &mut Editor, x: f32, start: i32, end: i32| {
        assert_eq!(e.camera.y, start as f32);
        for step in 1..=(end - start).abs() * 10 {
            let z = start as f32 + (end - start).signum() as f32 * step as f32 / 10.;
            let old = e.map().elevation(e.camera);
            e.walk_to(x, z);
            assert_eq!(e.camera.y, z, "stuck at {:?}", e.camera);
            assert!((e.map().elevation(e.camera) - old).abs() < 0.08);
        }
    };
    e.camera = Camera {
        x: -3.5,
        y: 1.,
        ..Default::default()
    };
    walk(&mut e, -3.5, 1, -5);
    assert_eq!(e.camera.level, 1);
    assert_eq!(e.map().elevation(e.camera), 3.);
    walk(&mut e, -3.5, -5, 1);
    assert_eq!(e.camera.level, 0);
    e.camera = Camera {
        x: 5.,
        ..Default::default()
    };
    walk(&mut e, 5., 0, 6);
    assert_eq!(e.camera.level, -1);
    walk(&mut e, 5., 6, 0);
    assert_eq!(e.camera.level, 0);
    e.camera = Camera {
        x: 1.,
        y: -4.,
        level: 1,
        ..Default::default()
    };
    for i in 1..10 {
        e.walk_to(1., -4. + i as f32 / 10.);
    }
    assert_eq!(e.camera.point(), [1, -4]);
    e.camera = Camera {
        x: 1.,
        y: -3.,
        ..Default::default()
    };
    walk(&mut e, 1., -3, -4);
    assert_eq!(e.camera.level, 0);
    assert!(e.entry.is_none());
    e.play();
    assert_eq!(e.camera.point(), [0, 4]);
    assert_eq!(e.encode(), original);
}

#[test]
fn stacked_builds_are_undoable_and_reject_low_clearance() {
    let mut e = Editor::new();
    e.switch_map(4);
    let p = [1, -4];
    let original = e.encode();
    e.build_region(Build::Raise, p, p);
    e.commit();
    let raised = e.encode();
    assert_ne!(original, raised);
    e.history(false);
    assert_eq!(e.encode(), original);
    e.history(true);
    assert_eq!(e.encode(), raised);
    e.floor_action(FloorAction::Switch(1));
    for _ in 0..3 {
        e.build_region(Build::Lower, p, p);
        e.commit();
    }
    let limit = e.encode();
    assert_ne!(limit, raised);
    e.build_region(Build::Lower, p, p);
    e.commit();
    assert_eq!(limit, e.encode());
    e.map_mut().arrival = Arrival {
        point: p,
        level: 1,
        facing: 0,
    };
    let saved = e.encode();
    e.load(&saved).unwrap();
    e.switch_map(4);
    assert_eq!(e.camera.level, 1);
    assert_eq!(e.map().elevation(e.camera), 2.25);
    e.cells_mut().get_mut(&p).unwrap().surface.lift = -4;
    let invalid = e.encode();
    assert!(e.load(&invalid).is_err());
}

#[test]
fn doors_and_flights_respect_floor_and_existing_contents() {
    let mut e = Editor::new();
    e.switch_map(4);
    let p = [1, -4];
    let door = e.map().cells[&[0, 6]].object.unwrap();
    for level in [0, 1] {
        e.map_mut().layer_mut(level).get_mut(&p).unwrap().object = Some(door);
    }
    e.opened.insert((0, p));
    assert!(e.passable_at(0, p));
    assert!(!e.passable_at(1, p));
    let original = e.encode();
    e.build_region(Build::Stairs, [1, -2], [1, -2]);
    e.commit();
    assert_eq!(e.encode(), original);
    e.build_region(Build::Stairs, [1, 2], [1, 2]);
    e.commit();
    assert!(e.cells()[&[1, 2]].surface.incline.unwrap().stairs);
    assert!(e.map().layer(1).contains_key(&[1, -2]));
    e.history(false);
    assert_eq!(e.encode(), original);
}

#[test]
fn trackpad_pan_and_zoom_stay_under_the_cursor_between_frames() {
    let mut e = Editor::new();
    let project = e.encode();
    for mode in [Mode::Plan, Mode::Mixed] {
        e.mode = mode;
        e.fit();
        e.compose([2400, 1620], 2., [0.; 3]);
        let r = e.plan.area;
        let at = [r.cx() + 0.16 * r.w, r.cy() - 0.17 * r.h];
        e.motion(at);
        let delta = e.to_ui([62., -34.]);
        let before = e.plan.xy(0., 0.);
        e.scroll(delta, false);
        let after = e.plan.xy(0., 0.);
        assert!((after[0] - before[0] - delta[0]).abs() < 0.001);
        assert!((after[1] - before[1] - delta[1]).abs() < 0.001);
        assert_eq!(e.zoom, 1.);
        let x = (at[0] - after[0]) / e.plan.tile;
        let y = (at[1] - after[1]) / e.plan.tile;
        e.magnify(1.25);
        e.magnify(1.2);
        assert_eq!(e.zoom, 1.5);
        e.magnify(4.);
        assert_eq!(e.zoom, 4.);
        assert!((e.plan.xy(x, y)[0] - at[0]).abs() < 0.001);
        e.magnify(0.01);
        assert_eq!(e.zoom, 0.35);
        e.scroll([0., 43.], true);
        assert!(e.zoom > 0.35);
        e.compose([2400, 1620], 2., [0.; 3]);
        let pos = e.plan.xy(x, y);
        assert!((pos[0] - at[0]).abs() < 0.001 && (pos[1] - at[1]).abs() < 0.001);
    }
    assert_eq!(e.encode(), project);
    assert!(!e.dirty());
}

#[test]
fn trackpad_respects_palette_and_non_plan_views() {
    let mut e = Editor::new();
    e.compose([1024, 704], 1., [0.; 3]);
    let initial = (e.center, e.zoom);
    let scroll = |e: &mut Editor| {
        e.scroll([50., -40.], false);
        e.magnify(1.3);
    };
    e.motion([e.palette.cx(), e.palette.cy()]);
    scroll(&mut e);
    assert!(e.scroll > 0.);
    assert_eq!(initial, (e.center, e.zoom));
    let at = [e.plan.area.cx(), e.plan.area.cy()];
    e.motion(at);
    e.press(true);
    scroll(&mut e);
    e.release();
    assert_eq!(initial, (e.center, e.zoom));
    for mode in [Mode::Three, Mode::Mixed] {
        e.mode = mode;
        e.compose([1024, 704], 1., [0.; 3]);
        e.motion(at);
        scroll(&mut e);
        assert_eq!(initial, (e.center, e.zoom));
    }
    e.mode = Mode::Plan;
    e.compose([1024, 704], 1., [0.; 3]);
    e.play();
    scroll(&mut e);
    assert_eq!(initial, (e.center, e.zoom));
}

#[test]
fn terrain_walks_from_the_hill_over_bridge_to_both_gates_and_back() {
    let mut e = Editor::new();
    let original = e.encode();
    e.play();
    let walk = |e: &mut Editor, axis: usize, direction: f32, count: i32| {
        let map = e.state.map;
        for _ in 0..count {
            let (x, z) = (e.camera.x, e.camera.y);
            let old = e.map().elevation(e.camera);
            e.walk_to(
                if axis == 0 { x + direction * 0.1 } else { x },
                if axis == 1 { z + direction * 0.1 } else { z },
            );
            if e.state.map != map {
                return;
            }
            assert!((e.map().elevation(e.camera) - old).abs() < 0.1);
            assert!(
                (e.camera.x - x).abs() + (e.camera.y - z).abs() > 0.09,
                "blocked at {:?} on {}",
                e.camera,
                e.map().name
            );
        }
    };
    // Every bend shares a strip of borderless clay with the next row.
    for z in 10..16 {
        assert!(
            (-1..=1)
                .any(|x| { e.cells()[&[x, z]].floor == 67 && e.cells()[&[x, z + 1]].floor == 67 }),
            "broken path at row {z}"
        );
    }
    walk(&mut e, 1, -1., 90);
    assert_eq!(e.camera.level, 1);
    assert_eq!(e.map().elevation(e.camera), 3.);
    walk(&mut e, 1, -1., 50);
    assert_eq!(e.camera.level, 0);
    e.camera.yaw = std::f32::consts::FRAC_PI_2;
    walk(&mut e, 0, 1., 60);
    assert_eq!(e.map().name, "Tavern");
    assert_eq!(e.camera.point(), [0, 4]);
    e.clear_entry();
    e.camera.yaw = std::f32::consts::PI;
    walk(&mut e, 1, 1., 20);
    assert_eq!(e.camera.point(), [4, 2]);
    assert_eq!(e.map().name, "Overland");
    e.clear_entry();
    // Return to the fork, then follow the bend between the graves.
    walk(&mut e, 0, -1., 50);
    for _ in 0..4 {
        walk(&mut e, 0, -1., 10);
        walk(&mut e, 1, -1., 10);
    }
    assert_eq!(e.camera.point(), CRYPT_APPROACH);
    e.camera.yaw = 0.;
    e.interact();
    assert_eq!(e.map().name, "Crypt");
    e.clear_entry();
    e.camera.yaw = std::f32::consts::PI;
    walk(&mut e, 1, 1., 20);
    e.interact(); // Open the inner door before reaching the return gate.
    walk(&mut e, 1, 1., 30);
    e.interact();
    assert_eq!(e.map().name, "Overland");
    assert_eq!(e.camera.point(), CRYPT_APPROACH);
    assert!(e.camera.forward()[1] > 0.99);
    e.play();
    assert_eq!(e.encode(), original);
    // The starter river is deep. Lower the waterline to wade the bed.
    assert!(!e.passable_at(0, [0, 7]));
    e.map_mut().water[0].height = 12;
    e.map_mut().refill().unwrap();
    e.camera = Camera {
        x: -2.,
        y: 7.,
        ..Default::default()
    };
    walk(&mut e, 0, 1., 40);
    assert_eq!(e.camera.level, 0);
}

#[test]
fn terrain_sculpt_in_plan_and_mixed_persists_as_one_undo() {
    let mut e = Editor::new();
    let click = |e: &mut Editor, action| {
        e.compose([1024, 704], 1., [0.; 3]);
        let r = e
            .hits
            .iter()
            .find(|h| h.action == action)
            .unwrap_or_else(|| panic!("missing {action:?}"))
            .rect;
        e.motion([r.cx(), r.cy()]);
        assert_eq!(e.hit().unwrap().action, action);
        e.press(false);
        e.release();
    };
    let original = e.encode();
    click(&mut e, Action::Terrain);
    for (i, brush) in [
        Shape::Raise,
        Shape::Lower,
        Shape::Smooth,
        Shape::Flatten,
        Shape::Cliff,
        Shape::Path,
    ]
    .into_iter()
    .enumerate()
    {
        e.mode = if i % 2 == 0 { Mode::Plan } else { Mode::Mixed };
        click(&mut e, Action::Tool(Tool::Sculpt(brush)));
        e.compose([1024, 704], 1., [0.; 3]);
        let p = e.plan.xy(-8., 0.);
        e.motion(p);
        e.press(false);
        e.motion(e.plan.xy(-7., 3.));
        let stroke = e.map().terrain.clone();
        e.motion(p);
        assert_eq!(e.map().terrain, stroke);
        e.release();
        let edited = e.encode();
        assert!(edited != original, "no edit {brush:?}");
        if brush == Shape::Path {
            assert_eq!(e.cells()[&[-8, 0]].floor, 67);
        }
        e.history(false);
        assert!(e.encode() == original);
        e.history(true);
        assert!(e.encode() == edited);
        e.load(&edited).unwrap();
        assert!(e.encode() == edited);
        e.load(&original).unwrap();
        click(&mut e, Action::Terrain);
    }
}

#[test]
#[ignore = "Requires a GPU. Renders outdoor editing and both tavern entrances."]
fn terrain_previews() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    let mut render = |e: &mut Editor, name: &str| {
        e.compose([1152, 740], 1., [0.; 3]);
        RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    };
    e.tool = Tool::Sculpt(Shape::Raise);
    e.compose([1152, 740], 1., [0.; 3]);
    e.motion(e.plan.xy(-8., -2.));
    render(&mut e, "terrain");
    e.mode = Mode::Mixed;
    e.choose(43);
    e.tool = Tool::Sculpt(Shape::Tiles(43));
    e.paint_radius = 2;
    e.compose([1152, 740], 1., [0.; 3]);
    e.motion(e.plan.xy(-3., 14.));
    render(&mut e, "terrain-paint");
    e.set_tool(Tool::Sculpt(Shape::Water));
    e.water_click([-3, 7]);
    e.motion(e.plan.xy(-3., 7.));
    render(&mut e, "water-tool");
    e.play();
    for (name, x, y, yaw, pitch) in [
        ("valley", 0., 16., 0., -0.225),
        ("crossing", -4., 10., 0.94, -0.27),
        ("tavern-front", 0., 2., std::f32::consts::FRAC_PI_2, 0.16),
        ("tavern-approach", -1., 4., 1.28, 0.08),
        ("under-bridge", -4., 7., std::f32::consts::FRAC_PI_2, -0.08),
    ] {
        e.camera = Camera {
            x,
            y,
            yaw,
            pitch,
            ..Default::default()
        };
        if name == "under-bridge" {
            e.map_mut().water[0].height = 12;
            e.map_mut().refill().unwrap();
        }
        render(&mut e, name);
        if name == "valley" {
            e.playing.as_mut().unwrap().clock.minute = 1092;
            render(&mut e, "valley-torchlight");
            e.playing.as_mut().unwrap().clock.minute = 720;
        }
    }
}

#[test]
fn terrain_rejects_blocked_clearance_and_steep_ground() {
    let mut e = Editor::new();
    let original = e.encode();
    e.begin();
    e.map_mut().terrain.set([0, 7], 1.5);
    assert!(!e.map().clearance_ok());
    e.commit();
    assert!(e.encode() == original);
    assert!(!e.dirty());
    // A steep cell blocks the whole footprint even if the entry edge is level.
    e.map_mut().terrain.set([1, 3], 5.);
    assert!(!e.passable([0, 2]));
    e.camera = Camera {
        y: 1.,
        ..Default::default()
    };
    assert!(e.passable([0, 1]));
    for i in 1..=10 {
        e.walk_to(0., 1. + i as f32 * 0.1);
    }
    assert_eq!(e.camera.point(), [0, 1]);
    assert!(e.camera.y < 1.33);
}

#[test]
fn terrain_gate_can_require_use_and_survives_reload() {
    let mut e = Editor::new();
    e.select([6, 2]);
    e.map_action(MapAction::WalkIn, Rect::default());
    let data = e.encode();
    e.load(&data).unwrap();
    e.play();
    e.camera = Camera {
        x: 5.,
        y: 2.,
        yaw: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    for i in 1..=8 {
        e.walk_to(5. + i as f32 * 0.1, 2.);
    }
    assert_eq!(e.map().name, "Overland");
    assert_eq!(e.camera.point(), [5, 2]);
    e.interact();
    assert_eq!(e.map().name, "Tavern");
    assert_eq!(e.camera.point(), [0, 4]);
}

#[test]
fn terrain_empty_and_legacy_maps_are_flat() {
    let mut e = Editor::new();
    let mut map = Map::new("Flat");
    map.id = 1;
    map.visual.outdoors = true;
    map.room(-2, -2, 2, 2);
    e.state.project.maps = vec![map];
    let bytes = e.encode();
    assert!(!String::from_utf8_lossy(&bytes).contains("terrain"));
    e.load(&bytes).unwrap();
    assert_eq!(e.map().elevation(e.camera), 0.);
    assert!(e.passable([1, 1]));
}

#[test]
fn paint_tiles_preserves_geometry_objects_and_doorways() {
    let mut e = Editor::new();
    let click = |e: &mut Editor, action: Action, right: bool| {
        e.compose([1024, 700], 1., [0.; 3]);
        let r = e
            .hits
            .iter()
            .find(|h| h.action == action && (h.rect.cx() > e.canvas.screen.cx()) == right)
            .unwrap_or_else(|| panic!("missing {action:?}"))
            .rect;
        e.motion([r.cx(), r.cy()]);
        assert_eq!(e.hit().unwrap().action, action);
        e.press(false);
        e.release();
    };
    let before = e.encode();
    let heights = e.map().terrain.clone();
    click(&mut e, Action::Terrain, true);
    click(&mut e, Action::Brush(49), true);
    assert_eq!(e.terrain_settings().radius, 1);
    click(&mut e, Action::Brush(43), false);
    assert_eq!(e.tool, Tool::Sculpt(Shape::Tiles(43)));
    let torch = e.cells()[&[5, 3]];
    e.motion(e.plan.xy(5., 3.));
    e.press(false);
    e.release();
    let painted = e.cells()[&[5, 3]];
    assert_eq!(
        (painted.floor, painted.object, painted.light),
        (43, torch.object, torch.light)
    );
    assert_eq!(
        e.cells()[&[4, 1]].floor,
        e.undo.last().unwrap().project.maps[0].cells[&[4, 1]].floor
    );
    e.history(false);
    assert_eq!(e.encode(), before);
    e.mode = Mode::Mixed;
    click(&mut e, Action::Brush(96), true);
    click(&mut e, Action::TerrainSetting(Adjust::Radius), true);
    let gate = e.cells()[&[6, 2]];
    let wall = e.cells()[&[6, 1]];
    let steep = [2, 5];
    assert!(!e.map().ground(0, steep).walkable());
    e.motion(e.plan.xy(4., 2.));
    e.press(false);
    e.motion(e.plan.xy(2., 5.));
    e.release();
    assert_eq!(e.cells()[&[6, 2]], gate);
    assert_eq!(e.cells()[&[6, 1]], wall);
    assert_eq!(e.map().terrain, heights);
    assert!(!e.passable(steep));
    assert_eq!(e.map().floor_art(0, steep, e.cells()[&steep]), 96);
    assert_eq!(e.undo.len(), 1);
    let saved = e.encode();
    e.load(&saved).unwrap();
    assert_eq!(e.map().floor_art(0, steep, e.cells()[&steep]), 96);
    assert_eq!(e.map().terrain, heights);
}

#[test]
fn mixed_plan_resizes_from_the_corner_without_editing_the_map() {
    let mut e = Editor::new();
    let project = e.encode();
    e.mode = Mode::Mixed;
    e.tool = Tool::Paint;
    let draw = |e: &mut Editor| e.compose([1536, 960], 1., [0.; 3]);
    let hit = |e: &Editor, a| e.hits.iter().find(|h| h.action == a).unwrap().rect;
    draw(&mut e);
    let world = hit(&e, Action::Look);
    let start = e.plan.area;
    let grip = hit(&e, Action::ResizePlan);
    let mouse = [grip.cx() - 3., grip.cy() + 5.];
    e.motion(mouse);
    assert!(e.resizing_plan());
    e.press(false);
    for (dx, dy) in [(100., 0.), (0., 80.), (105., -77.)] {
        e.motion([mouse[0] + dx, mouse[1] + dy]);
        draw(&mut e);
        let r = e.plan.area;
        assert!((r.x - world.x).abs() < 0.01);
        assert!((r.bottom() - world.bottom()).abs() < 0.01);
        assert!((r.w - start.w - dx).abs() < 0.01);
        assert!((r.h - start.h + dy).abs() < 0.01);
        assert!(hit(&e, Action::ResizePlan).has(e.mouse));
    }
    e.release();
    let resized = e.plan.area;
    for mode in [Mode::Plan, Mode::Three] {
        e.mode = mode;
        draw(&mut e);
        assert!(!e.hits.iter().any(|h| h.action == Action::ResizePlan));
    }
    e.mode = Mode::Mixed;
    draw(&mut e);
    assert_eq!([e.plan.area.w, e.plan.area.h], [resized.w, resized.h]);
    e.press(false);
    e.motion([5000., -5000.]);
    draw(&mut e);
    assert!(e.plan.area.right() < world.right());
    assert!(
        hit(&e, Action::ResizePlan).y
            > hit(&e, Action::PreviewView(Perspective::Isometric)).bottom()
    );
    e.motion([-5000., 5000.]);
    draw(&mut e);
    e.release();
    assert!(e.plan.area.w > 150. && e.plan.area.h > 100.);
    assert!(hit(&e, Action::ResizePlan).bottom() < hit(&e, Action::Tool(Tool::Room)).y);
    assert_eq!(e.encode(), project);
    assert!(!e.dirty());
}

#[test]
fn shared_plan_and_compact_view_controls_fit_the_viewport() {
    let mut e = Editor::new();
    for size in [[850, 580], [1152, 740], [1536, 960], [1024, 1366]] {
        e.mode = Mode::Mixed;
        e.compose(size, 1., [0.; 3]);
        let hit = |action| e.hits.iter().find(|h| h.action == action).unwrap().rect;
        let world = hit(Action::Look);
        let plan = hit(Action::Plan);
        assert!(plan.w >= world.w * 0.46 && plan.h >= world.h * 0.45);
        assert!(plan.right() <= world.cx() + 0.01);
        assert!(plan.y > hit(Action::PreviewView(Perspective::FirstPerson)).bottom());
        let tools = hit(Action::Tool(Tool::Room));
        assert!(tools.y > hit(Action::ResizePlan).bottom());
        assert!((plan.bottom() - tools.bottom() - 15.).abs() < 0.01);
        let build = hit(Action::Floor(FloorAction::Toggle));
        let selector = hit(Action::FloorIndicator);
        assert!(hit(Action::PreviewView(Perspective::Isometric)).right() < hit(Action::Terrain).x);
        assert!(build.right() < selector.x && selector.right() <= world.right());
        let gap = build.x - hit(Action::Terrain).right();
        assert!((3. ..=7.).contains(&gap));
        let first = hit(Action::Mode(Mode::Plan));
        let last = hit(Action::Mode(Mode::Mixed));
        assert!(first.h < 42. && last.right() - first.x < 230.);
        assert!(first.x > hit(Action::Host(Command::Redo)).right());
    }
}

#[cfg(feature = "desktop")]
#[test]
#[ignore = "Requires a GPU. Captures the Windows and Linux File menu."]
fn render_desktop_menu() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    e.desktop_bar = true;
    e.updates = Some(updates::Updates::fixture());
    e.mode = Mode::Mixed;
    e.menu = Some(0);
    e.compose([1152, 740], 1., [0.; 3]);
    let update = e
        .hits
        .iter()
        .find(|hit| hit.action == Action::Shortcut('u', false))
        .unwrap()
        .rect;
    e.motion([update.cx(), update.cy()]);
    e.compose([1152, 740], 1., [0.; 3]);
    RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
        .unwrap()
        .save("target/desktop-menu.png")
        .unwrap();
}

#[test]
fn crypt_interactions_use_the_focused_placement_and_reset_when_play_stops() {
    let mut e = Editor::crypt_fixture();
    let original = e.encode();
    e.play();
    let face = |e: &mut Editor, point, facing| {
        e.camera = Arrival {
            point,
            facing,
            level: 0,
        }
        .camera()
    };
    face(&mut e, [5, 0], 1);
    assert_eq!(e.focus_hint().as_deref(), Some("Unlock door"));
    e.key("f");
    assert!(!e.passable([6, 0]));
    e.key("h");
    assert_eq!(e.playing.as_ref().unwrap().player.mp, 10);
    face(&mut e, [2, -1], 0);
    e.key("f");
    e.key("f");
    assert_eq!(e.playing.as_ref().unwrap().player.inventory[&1], 1);
    face(&mut e, [5, 0], 1);
    e.key("f");
    assert!(e.passable([6, 0]));
    e.key("f");
    assert!(!e.passable([6, 0]));
    e.key("f");
    assert!(e.passable([6, 0]));
    face(&mut e, [0, -6], 0);
    e.key("f");
    assert_eq!(e.playing.as_ref().unwrap().player.hp, 14);
    e.key("h");
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!((p.hp, p.mp), (20, 6));
    e.play();
    assert_eq!(original, e.encode());
    e.play();
    assert!(e.playing.as_ref().unwrap().player.inventory.is_empty());
    assert!(!e.passable([6, 0]));
}

#[test]
fn authored_bindings_are_undoable_and_survive_project_serialization() {
    let mut e = Editor::crypt_fixture();
    e.select([10, 6]);
    let before = e.encode();
    e.compose([1152, 740], 1., [0.; 3]);
    let arrow = e
        .hits
        .iter()
        .find(|h| h.action == Action::Behavior(1))
        .unwrap()
        .rect;
    e.motion([arrow.cx(), arrow.cy()]);
    e.press(false);
    e.release();
    let binding = e.cells()[&[10, 6]].binding.unwrap();
    assert_eq!(binding.behavior, 1);
    let changed = e.encode();
    e.history(false);
    assert_eq!(e.encode(), before);
    e.load(&changed).unwrap();
    e.switch_map(1);
    assert_eq!(e.cells()[&[10, 6]].binding, Some(binding));
    e.choose(469);
    e.tool = Tool::Paint;
    e.paint([10, 6]);
    assert!(e.cells()[&[10, 6]].binding.is_none());
    let mut duplicate = e.state.project.clone();
    duplicate.maps[1].cells.get_mut(&[10, 6]).unwrap().binding =
        duplicate.maps[1].cells[&[2, -2]].binding;
    assert!(e.load(&serde_json::to_vec(&duplicate).unwrap()).is_err());
}

#[test]
fn shared_crypt_claims_survive_restore_and_unlock_for_both_players() {
    use crate::rpg_rules::encounter::{Fixtures, Outcome, Player, Step};
    let project = Project::starter();
    let rules = &project.rules;
    let bind = |p| project.maps[1].cells[&p].binding.unwrap();
    let (a, b, door) = (bind([2, -2]), bind([8, -4]), bind([6, 0]));
    let mut world = Fixtures::default();
    let mut one = rules.spawn().unwrap();
    let mut two = one.clone();
    rules.interact(a, &mut world, &mut one).unwrap();
    assert_eq!(rules.interact(a, &mut world, &mut two), Ok(Outcome::Empty));
    assert!(two.inventory.is_empty());
    assert_ne!(
        rules.interact(door, &mut world, &mut two),
        Ok(Outcome::Unlock)
    );
    assert_eq!(
        rules.interact(door, &mut world, &mut one),
        Ok(Outcome::Unlock)
    );
    let bytes = serde_json::to_vec(&(world, one, two)).unwrap();
    let (mut world, one, mut two): (Fixtures, Player, Player) =
        serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        rules.interact(door, &mut world, &mut two),
        Ok(Outcome::Unlock)
    );
    assert_eq!(rules.interact(a, &mut world, &mut two), Ok(Outcome::Empty));
    let mut invalid = rules.clone();
    use crate::rpg_rules::behavior::{Output, OutputPort, Wire};
    let event = invalid.behaviors.get_mut(&b.behavior).unwrap();
    let event = event.events.get_mut(&Interact).unwrap();
    event.nodes.insert(1, Step::GiveItem { item: 1, count: 3 });
    event.wires.push(Wire {
        from: OutputPort {
            node: 1,
            output: Output::Next,
        },
        to: 1,
    });
    assert!(!invalid.valid());
    assert!(invalid.interact(b, &mut world, &mut two).is_err());
    assert!(two.inventory.is_empty() && !world.claimed.contains(&b.placement));
    rules.interact(b, &mut world, &mut two).unwrap();
    assert_eq!(one.inventory, two.inventory);
}

#[test]
#[ignore = "Requires a GPU. Captures the starter encounter."]
fn render_crypt_encounter() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Three;
    e.set_tool(Tool::Select);
    e.select([0, -7]);
    e.camera.y = -5.;
    e.compose([1152, 740], 1., [0.; 3]);
    RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
        .unwrap()
        .save("target/crypt-rules.png")
        .unwrap();
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [2, -1],
        facing: 0,
    }
    .camera();
    e.interact();
    e.camera = Arrival {
        level: 0,
        point: [0, -5],
        facing: 0,
    }
    .camera();
    e.interact();
    e.compose([1152, 740], 1., [0.; 3]);
    RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
        .unwrap()
        .save("target/crypt-encounter.png")
        .unwrap();
}

#[test]
fn shared_rule_fields_are_undoable_and_drive_play() {
    use encounter::Field;
    let mut e = Editor::crypt_fixture();
    e.select([0, -7]);
    e.art_panel = false;
    e.compose([1024, 700], 1., [0.; 3]);
    let input = e
        .hits
        .iter()
        .find(|h| h.action == Action::Rule(Field::Dialogue(3, Interact, 2), 0))
        .unwrap()
        .rect;
    e.motion([input.cx(), input.cy()]);
    e.press(false);
    e.release();
    e.key("Find my key");
    e.key("Enter");
    use library::{Cmd as B, Prop, Tab};
    click_action(&mut e, Action::Book(B::Tab(Tab::Spells)));
    click_action(&mut e, Action::Book(B::Select(1)));
    click_action(&mut e, Action::Book(B::Adjust(Prop::Mana, -1)));
    use graph::Command as G;
    click_action(&mut e, Action::Graph(G::Activation));
    click_action(&mut e, Action::Graph(G::Node(1)));
    click_action(&mut e, Action::Graph(G::Parameter(0, -1)));
    click_action(&mut e, Action::Graph(G::Apply));
    assert_eq!(
        e.state.project.script(scripts::Owner::Cast(1)).actions[&1],
        scripts::Action::Heal(7)
    );
    e.history(false);
    assert_eq!(
        e.state.project.script(scripts::Owner::Cast(1)).actions[&1],
        scripts::Action::Heal(8)
    );
    e.edit_rule(Field::Drain(3, Interact, 1), -1);
    let bytes = e.encode();
    e.load(&bytes).unwrap();
    e.switch_map(1);
    e.play();
    e.camera = Arrival {
        point: [0, -6],
        facing: 0,
        level: 0,
    }
    .camera();
    e.key("f");
    assert!(e.notice.as_ref().unwrap().1.text.contains("Find my key"));
    assert_eq!(e.playing.as_ref().unwrap().player.hp, 15);
    e.key("h");
    assert_eq!(e.playing.as_ref().unwrap().player.mp, 7);
    assert_eq!(bytes, e.encode());
}

fn graph_target(e: &mut Editor, cmd: graph::Command) -> [f32; 2] {
    e.compose([1152, 740], 1., [0.; 3]);
    let r = e
        .hits
        .iter()
        .find(|h| h.action == Action::Graph(cmd))
        .unwrap_or_else(|| panic!("missing {cmd:?}"))
        .rect;
    [r.cx(), r.cy()]
}
fn graph_click(e: &mut Editor, cmd: graph::Command) {
    let p = graph_target(e, cmd);
    e.motion(p);
    assert_eq!(e.hit().unwrap().action, Action::Graph(cmd));
    e.press(false);
    e.release();
}

#[test]
fn graph_rewires_both_branches_with_tap_and_drag_and_commits_once() {
    use super::graph::Command as G;
    use crate::rpg_rules::behavior::{Output, OutputPort};
    let mut e = Editor::crypt_fixture();
    e.select([6, 0]);
    let original = e.encode();
    graph_click(&mut e, G::Open(Interact, 0));
    let yes = G::Port(OutputPort {
        node: 1,
        output: Output::Yes,
    });
    let no = G::Port(OutputPort {
        node: 1,
        output: Output::No,
    });
    graph_click(&mut e, yes);
    graph_click(&mut e, G::Disconnect);
    graph_click(&mut e, G::Apply);
    assert!(e.graph.as_ref().unwrap().issue.is_some());
    assert_eq!(original, e.encode());
    graph_click(&mut e, yes);
    graph_click(&mut e, G::Node(3));
    let end = graph_target(&mut e, G::Node(2));
    let start = graph_target(&mut e, no);
    e.motion(start);
    e.press(false);
    e.motion(end);
    e.release();
    graph_click(&mut e, G::Apply);
    assert!(e.graph.is_none());
    let changed = e.encode();
    assert_ne!(original, changed);
    e.history(false);
    assert_eq!(original, e.encode());
    e.load(&changed).unwrap();
    e.switch_map(1);
    e.play();
    e.camera = Arrival {
        point: [5, 0],
        facing: 1,
        level: 0,
    }
    .camera();
    e.key("f");
    assert!(e.passable([6, 0]));
}

#[test]
fn graph_editing_forks_only_the_selected_placement_and_cancels_cleanly() {
    use super::graph::{Command as G, Kind};
    use crate::rpg_rules::behavior::{Output, OutputPort};
    let mut e = Editor::crypt_fixture();
    e.select([2, -2]);
    let original = e.encode();
    graph_click(&mut e, G::Open(Interact, 0));
    graph_click(&mut e, G::Add(Kind::Say));
    graph_click(&mut e, G::Cancel);
    assert_eq!(original, e.encode());
    graph_click(&mut e, G::Open(Interact, 0));
    graph_click(&mut e, G::Fork);
    graph_click(
        &mut e,
        G::Port(OutputPort {
            node: 1,
            output: Output::Next,
        }),
    );
    graph_click(&mut e, G::Add(Kind::Say));
    let node = e.graph.as_ref().unwrap().focus;
    let pos = graph_target(&mut e, G::Node(node));
    e.motion(pos);
    e.press(false);
    e.motion([pos[0], pos[1] + 48.]);
    e.release();
    let before = e.graph.as_ref().unwrap().event().positions[&node];
    graph_click(&mut e, G::Undo);
    assert_ne!(before, e.graph.as_ref().unwrap().event().positions[&node]);
    graph_click(&mut e, G::Redo);
    let f = encounter::Field::Dialogue(e.graph.as_ref().unwrap().id(), Interact, node);
    e.edit_rule(f, 0);
    e.key("In the chest");
    e.key("Enter");
    graph_click(&mut e, G::Apply);
    let a = e.cells()[&[2, -2]].binding.unwrap();
    let b = e.cells()[&[8, -4]].binding.unwrap();
    assert_ne!(a.behavior, b.behavior);
    assert_eq!(
        e.state.project.rules.behaviors[&a.behavior].events[&Interact].positions[&node],
        before
    );
    e.play();
    e.camera = Arrival {
        point: [2, -1],
        facing: 0,
        level: 0,
    }
    .camera();
    e.key("f");
    assert_eq!(e.notice.as_ref().unwrap().1.text, "In the chest");
    assert_eq!(e.playing.as_ref().unwrap().player.inventory[&1], 1);
}

#[test]
#[ignore = "Requires a GPU. Captures First Light's editable event graph."]
fn render_event_graph() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    e.select([6, 0]);
    graph_click(&mut e, graph::Command::Open(Interact, 0));
    graph_click(&mut e, graph::Command::Node(3));
    e.motion([0., 0.]);
    e.compose([1152, 740], 1., [0.; 3]);
    RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
        .unwrap()
        .save("target/event-graph.png")
        .unwrap();
    e.graph_command(graph::Command::Cancel);
    use crate::rpg_rules::{
        behavior::{Output::*, OutputPort, Wire},
        encounter::{EventGraph, Kind, Operation, Step, Trigger},
    };
    let lock = e.state.project.rules.behaviors.get_mut(&2).unwrap();
    lock.prompt = "Side vault door".into();
    lock.events.insert(
        Trigger::Pick,
        EventGraph {
            nodes: BTreeMap::from([
                (
                    1,
                    Step::Op(Operation {
                        kind: Kind::Attribute,
                        key: String::new(),
                        value: 10,
                        extra: 1,
                    }),
                ),
                (
                    2,
                    Step::Op(Operation {
                        kind: Kind::Open,
                        key: String::new(),
                        value: 0,
                        extra: 0,
                    }),
                ),
                (
                    3,
                    Step::Say("This lock needs at least 10 Dexterity.".into()),
                ),
                (
                    4,
                    Step::Say("The lock clicks. The door swings open without a sound.".into()),
                ),
            ]),
            wires: [(0, Next, 1), (1, Yes, 2), (1, No, 3), (2, Next, 4)]
                .map(|(node, output, to)| Wire {
                    from: OutputPort { node, output },
                    to,
                })
                .to_vec(),
            ..Default::default()
        },
    );
    e.compose([1664, 960], 1., [0.; 3]);
    e.graph_command(graph::Command::Open(Trigger::Pick, 4));
    e.compose([1664, 960], 1., [0.; 3]);
    RgbaImage::from_raw(1664, 960, read_frame(&mut gpu, &mut e.canvas, 1664, 960))
        .unwrap()
        .save("target/vault-graph.png")
        .unwrap();
}

#[test]
fn graph_cast_rolls_back_the_whole_path_when_payment_fails() {
    use graph::{Command as G, Kind};
    let mut e = Editor::crypt_fixture();
    e.select([2, -2]);
    graph_click(&mut e, G::Open(Interact, 0));
    graph_click(&mut e, G::Node(1));
    graph_click(&mut e, G::Add(Kind::Take));
    graph_click(&mut e, G::Add(Kind::Cast));
    graph_click(&mut e, G::Apply);
    assert!(e.graph.is_none());
    e.play();
    e.camera = Arrival {
        point: [2, -1],
        facing: 0,
        level: 0,
    }
    .camera();
    e.key("f");
    let s = e.playing.as_mut().unwrap();
    assert!(s.fixtures.claimed.is_empty() && s.player.inventory.is_empty());
    assert_eq!(s.player.mp, 10);
    s.player.hp = 8;
    e.key("f");
    let s = e.playing.as_ref().unwrap();
    assert_eq!((s.player.hp, s.player.mp), (16, 6));
    assert!(s.fixtures.claimed.contains(&1) && s.player.inventory.is_empty());
}

fn click_action(e: &mut Editor, action: Action) {
    e.compose([1152, 740], 1., [0.; 3]);
    let b = e
        .hits
        .iter()
        .find(|h| h.action == action)
        .unwrap_or_else(|| panic!("missing {action:?}"))
        .rect;
    e.motion([b.cx(), b.cy()]);
    e.press(false);
    e.release();
}

fn click_plan_tile(e: &mut Editor, point: Point) {
    e.compose([1152, 740], 1., [0.; 3]);
    e.motion(e.plan.xy(point[0] as f32, point[1] as f32));
    assert_eq!(e.hit().unwrap().action, Action::Plan);
    e.press(false);
    e.release();
}

#[test]
fn library_edits_place_equips_and_pays_reagents_by_id() {
    use adventure::Cmd as A;
    use library::{Cmd::*, Prop, Tab::*};
    let mut e = Editor::crypt_fixture();
    let click = |e: &mut Editor, c| click_action(e, Action::Book(c));
    click(&mut e, Tab(Actors));
    click(&mut e, Adjust(Prop::Stat(0), 1));
    click_action(
        &mut e,
        Action::Rule(encounter::Field::Amount(Prop::Gold, 25), 0),
    );
    e.key("175");
    e.key("Enter");
    assert_eq!(e.state.project.rules.actors[&1].gold, 175);
    click(&mut e, Section(library::Section::Gear));
    click(&mut e, SpellPage(1));
    click(&mut e, Toggle(7));
    for _ in 0..7 {
        click(&mut e, Link(1));
    }
    click(&mut e, Adjust(Prop::Count, 1));
    click(&mut e, Tab(Items));
    // The grouped catalog now spans several screens. Scroll to the rune stone.
    let scroll_to = |e: &mut Editor, id| {
        let row = library::Tab::Items
            .ids(&e.state.project.rules)
            .iter()
            .position(|&n| n == id)
            .unwrap();
        e.book.as_mut().unwrap().scroll = row as f32 * 54.;
    };
    scroll_to(&mut e, 8);
    click(&mut e, Select(8));
    click(&mut e, Delete);
    assert!(e.state.project.rules.items.contains_key(&8));
    click(&mut e, Copy);
    let new = e.book.unwrap().id;
    assert_ne!(new, 8);
    click(&mut e, Delete);
    assert!(!e.state.project.rules.items.contains_key(&new));
    e.history(false);
    assert!(e.state.project.rules.items.contains_key(&new));
    e.history(true);
    assert!(!e.state.project.rules.items.contains_key(&new));
    click(&mut e, Close);
    let point = [0, -2];
    e.select(point);
    click(&mut e, Tab(Actors));
    click(&mut e, Tab(Items));
    scroll_to(&mut e, 2);
    click(&mut e, Select(2));
    click_plan_tile(&mut e, point);
    assert_eq!(e.book.unwrap().tab, Items);
    assert_eq!(
        e.cells()[&point].object,
        Some(e.state.project.rules.items[&2].icon)
    );
    let saved = e.encode();
    e.load(&saved).unwrap();
    e.switch_map(1);
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -1],
        facing: 0,
    }
    .camera();
    e.key("f");
    assert_eq!(e.cells()[&point].object, None);
    click_action(&mut e, Action::Game(A::Bag));
    click_action(&mut e, Action::Game(A::Use(2)));
    assert_eq!(e.playing.as_ref().unwrap().player.equipped.weapon, Some(2));
    e.playing.as_mut().unwrap().player.mp = 0;
    e.key("b");
    click_action(&mut e, Action::Game(A::Spell(7)));
    let player = &e.playing.as_ref().unwrap().player;
    assert_eq!(player.mp, 6);
    assert!(!player.inventory.contains_key(&8));
    assert_eq!(e.encode(), saved);
    e.play();
    assert_eq!(
        e.cells()[&point].object,
        Some(e.state.project.rules.items[&2].icon)
    );
}

fn face_keeper(e: &mut Editor) {
    e.switch_map(4);
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [1, -1],
        facing: 0,
    }
    .camera();
    e.key("f");
}
#[test]
fn tavern_choices_hold_payment_until_confirmed() {
    use adventure::Cmd as A;
    let mut e = Editor::crypt_fixture();
    face_keeper(&mut e);
    assert!(e.playing.as_ref().unwrap().adventure.question.is_some());
    click_action(&mut e, Action::Game(A::Answer(true)));
    assert_eq!(e.playing.as_ref().unwrap().player.gold, 25);
    e.key("Escape");
    assert_eq!(e.playing.as_ref().unwrap().player.gold, 25);
    e.key("f");
    e.key("y");
    e.key("y");
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!(p.gold, 17);
    assert_eq!(p.inventory[&6], 1);
    e.key("i");
    click_action(&mut e, Action::Game(A::Use(6)));
    assert_eq!(e.playing.as_ref().unwrap().player.light, 80);
    e.playing.as_mut().unwrap().player.hp = 4;
    e.key("f");
    e.key("n");
    e.key("y");
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!((p.hp, p.gold), (20, 14));
}
#[test]
fn separate_start_graph_and_quest_steps_drive_play() {
    use crate::rpg_rules::encounter::{Kind, Trigger};
    use graph::{Command as G, Kind as K};
    let mut e = Editor::crypt_fixture();
    e.select([0, -7]);
    click_action(&mut e, Action::Event(events::Command::Picker));
    click_action(&mut e, Action::Event(events::Command::Add(Trigger::Start)));
    graph_click(&mut e, G::Open(Trigger::Start, 0));
    graph_click(&mut e, G::Group(1));
    graph_click(&mut e, G::Group(1));
    for op in [Kind::Start, Kind::Update, Kind::Modify, Kind::Set] {
        graph_click(&mut e, G::Add(K::Op(op)))
    }
    graph_click(&mut e, G::Group(1));
    graph_click(&mut e, G::Add(K::Op(Kind::Teach)));
    graph_click(&mut e, G::Operand(false, 1));
    graph_click(&mut e, G::Apply);
    assert!(e.graph.is_none());
    let bytes = e.encode();
    e.load(&bytes).unwrap();
    e.switch_map(1);
    e.play();
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!(p.quests["Lost key"], 1);
    assert_eq!(p.properties["Trust"], 1);
    assert!(p.flags.contains("Met"));
    assert!(p.spells.contains(&2));
    e.camera = Arrival {
        level: 0,
        point: [0, -6],
        facing: 0,
    }
    .camera();
    e.play_cmd(adventure::Cmd::Spell(2));
    assert_eq!(e.playing.as_ref().unwrap().fixtures.hp[&4], 9);
    e.play_cmd(adventure::Cmd::Spell(2));
    assert!(e.cells()[&[0, -7]].object.is_none());
    assert_eq!(e.playing.as_ref().unwrap().player.xp, 50);
    e.play();
    assert_eq!(bytes, e.encode());
}
#[test]
#[ignore = "Requires a GPU. Captures the project libraries and a tavern trade."]
fn render_libraries() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    let mut capture = |e: &mut Editor, name: &str| {
        e.motion([0., 0.]);
        e.compose([1152, 740], 1., [0.; 3]);
        RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
    };
    e.mode = Mode::Mixed;
    e.selected = None;
    for (tab, id, name) in [
        (library::Tab::Actors, 2, "actors"),
        (library::Tab::Items, 1, "items"),
        (library::Tab::Spells, 7, "spells"),
    ] {
        e.book_cmd(library::Cmd::Tab(tab));
        e.book_cmd(library::Cmd::Select(id));
        capture(&mut e, name);
        if tab == library::Tab::Spells || tab == library::Tab::Items {
            use graph::{Command as G, Kind as K};
            let cast = tab == library::Tab::Spells;
            e.book_cmd(library::Cmd::Select(if cast { 100 } else { 5 }));
            e.graph_command(G::Activation);
            if cast {
                capture(&mut e, "cast-presets");
            }
            e.graph_command(G::Node(1));
            if cast {
                e.graph_command(G::Add(K::Action(scripts::Action::Magic(
                    crate::rpg_rules::magic::SpellEffect::Condition(
                        crate::rpg_rules::magic::EnemySpell::Fear,
                        2,
                        3,
                    ),
                ))));
                e.graph_command(G::Node(1));
            } else {
                e.graph_command(G::Add(K::Say));
                e.commit_rule_text(
                    encounter::Field::Dialogue(0, Interact, 2),
                    "The pain fades.",
                );
            }
            e.graph_command(G::Arrange);
            capture(&mut e, if cast { "on-cast" } else { "on-use" });
            e.graph_command(G::Cancel);
        }
        if tab == library::Tab::Actors {
            e.book_cmd(library::Cmd::Section(library::Section::Art));
            capture(&mut e, "actor-art");
            e.set_tool(Tool::Select);
            e.inspect_tile([0, -7]);
            capture(&mut e, "actor-events");
            gameplay::watchers(&mut e);
            e.graph_command(graph::Command::Open(
                crate::rpg_rules::encounter::Trigger::Change,
                0,
            ));
            capture(&mut e, "watch-graph");
            e.graph_command(graph::Command::Cancel);
        }
    }
    e.book_cmd(library::Cmd::Close);
    face_keeper(&mut e);
    capture(&mut e, "tavern-trade");
    e.key("y");
    capture(&mut e, "tavern-offer");
    let mut merchant = Editor::new();
    gameplay::keeper_shop(&mut merchant, &[4, 5, 7]);
    gameplay::keeper_talk(
        &mut merchant,
        "The old road still leads to the crypt.\nTake a lantern. The steps are steep.",
    );
    face_keeper(&mut merchant);
    merchant.key("y");
    assert_eq!(merchant.playing.as_ref().unwrap().adventure.stock.len(), 4);
    capture(&mut merchant, "tavern-shop");
    merchant.key("Escape");
    merchant.play_cmd(adventure::Cmd::Event(
        crate::rpg_rules::encounter::Trigger::Talk,
    ));
    assert_eq!(
        merchant
            .playing
            .as_ref()
            .unwrap()
            .adventure
            .lines
            .front()
            .unwrap()
            .speaker,
        Some(3)
    );
    capture(&mut merchant, "tavern-dialogue");
    let mut test = Editor::crypt_fixture();
    test.play();
    test.camera.y = -3.;
    test.interact();
    assert!(test.passable([0, -4]));
    test.walk_to(0., -4.);
    assert_eq!(test.camera.point(), [0, -4]);
    test.playing.as_mut().unwrap().player.spells.insert(100);
    test.play_cmd(adventure::Cmd::Aim(100));
    assert!(test.playing.as_ref().unwrap().adventure.aim.is_some());
    capture(&mut test, "spell-aim");
}
#[test]
fn library_graph_reuse_duplicate_and_cancel() {
    use graph::{Command as G, Kind};
    use library::{Cmd as B, Tab};
    let mut e = Editor::crypt_fixture();
    let click = |e: &mut Editor, cmd| click_action(e, Action::Book(cmd));
    click(&mut e, B::Tab(Tab::Actors));
    click(&mut e, B::New);
    click(&mut e, B::Section(library::Section::Events));
    let before = e.encode();
    graph_click(&mut e, G::Open(Interact, 0));
    graph_click(&mut e, G::Cancel);
    assert_eq!(e.encode(), before);
    graph_click(&mut e, G::Open(Interact, 0));
    graph_click(&mut e, G::Node(1));
    graph_click(&mut e, G::Add(Kind::Drain));
    graph_click(&mut e, G::Apply);
    assert!(e.book.is_some());
    click(&mut e, B::Copy);
    let actor = e.book.unwrap().id;
    click(&mut e, B::Close);
    for p in [[0, -2], [0, -3]] {
        e.select(p);
        click(&mut e, B::Tab(Tab::Actors));
        click(&mut e, B::Select(actor));
        click_plan_tile(&mut e, p);
    }
    let first = e.cells()[&[0, -2]].binding.unwrap();
    let other = e.cells()[&[0, -3]].binding.unwrap();
    assert_eq!(first.behavior, other.behavior);
    assert_ne!(first.placement, other.placement);
    let event = &e.state.project.rules.behaviors[&first.behavior];
    assert_eq!(event.events[&Interact].nodes.len(), 2);
    assert_eq!(event.speaker, Some(actor));
    click(&mut e, B::Tab(Tab::Actors));
    click(&mut e, B::Select(actor));
    click(&mut e, B::Section(library::Section::Art));
    click(&mut e, B::Icon(726));
    assert_eq!(e.cells()[&[0, -3]].object, Some(726));
    click(&mut e, B::Delete);
    assert!(e.state.project.rules.actors.contains_key(&actor));
    e.load(&e.encode()).unwrap();
}

#[test]
fn graph_catalog_covers_all_actions_and_events() {
    use crate::rpg_rules::encounter::{Kind, Trigger};
    use graph::Kind as K;
    let list = (0..graph::GROUPS.len())
        .flat_map(graph::choices)
        .collect::<Vec<_>>();
    for &op in Kind::ALL {
        assert!(list.contains(&K::Op(op)), "{op:?}")
    }
    let mut e = Editor::crypt_fixture();
    e.select([2, -2]);
    click_action(&mut e, Action::Event(events::Command::Picker));
    let mut shown = BTreeSet::new();
    for _ in 0..10 {
        e.compose([1152, 740], 1., [0.; 3]);
        for hit in &e.hits {
            if let Action::Event(events::Command::Add(t)) = hit.action {
                shown.insert(t);
            }
        }
        e.events.scroll(-100.);
    }
    assert_eq!(shown, Trigger::ALL[1..].iter().copied().collect());
}
#[test]
fn play_moves_npcs_and_travels_without_editing_authoring_state() {
    use crate::rpg_rules::encounter::{Kind, Operation, Step};
    let mut e = Editor::crypt_fixture();
    let op = |kind, value, extra| {
        Step::Op(Operation {
            kind,
            value,
            extra,
            key: String::new(),
        })
    };
    let event = e.state.project.rules.behaviors.get_mut(&3).unwrap();
    let event = event.events.get_mut(&Interact).unwrap();
    event.nodes.insert(1, op(Kind::Walk, 0, -6));
    event.nodes.insert(2, op(Kind::Tint, 2, 0));
    let saved = e.encode();
    e.play();
    let b = e.cells()[&[0, -7]].binding.unwrap();
    e.run_behavior([0, -7], b);
    assert_eq!(e.playing.as_ref().unwrap().player.tint, Some(2));
    e.world_step();
    assert_eq!(e.cells()[&[0, -6]].binding, Some(b));
    assert_eq!(e.encode(), saved);
    e.play();
    assert_eq!(e.cells()[&[0, -7]].binding, Some(b));
    e.state
        .project
        .rules
        .behaviors
        .get_mut(&3)
        .unwrap()
        .events
        .get_mut(&Interact)
        .unwrap()
        .nodes
        .insert(2, op(Kind::Travel, 5, 0));
    e.play();
    e.run_behavior([0, -7], b);
    assert_eq!(e.map().id, 5);
}

#[test]
fn library_sidebar_keeps_the_canvas_and_shortcuts_active() {
    use library::{Cmd as B, Section, Tab};
    let mut e = Editor::crypt_fixture();
    let click = |e: &mut Editor, cmd| click_action(e, Action::Book(cmd));
    click(&mut e, B::Tab(Tab::Actors));
    click(&mut e, B::Select(2));
    let original = e.encode();
    click_plan_tile(&mut e, [2, -2]);
    assert_eq!(original, e.encode(), "don't overwrite a chest");
    click_plan_tile(&mut e, [0, -2]);
    click_plan_tile(&mut e, [0, -3]);
    assert_eq!(e.cells()[&[0, -3]].object, Some(SKELETON));
    assert_eq!(e.cells()[&[0, -2]].object, Some(SKELETON));
    assert_eq!(e.shortcut('z', false), Some(Command::Undo));
    e.history(false);
    assert!(e.cells()[&[0, -3]].object.is_none());
    assert_eq!(e.book.unwrap().id, 2);
    e.motion(e.plan.xy(0., -3.));
    let zoom = e.zoom;
    e.magnify(1.4);
    assert!(e.zoom > zoom);
    assert_eq!(e.shortcut('s', false), Some(Command::Save));
    click(&mut e, B::Select(1));
    e.key("v");
    click_plan_tile(&mut e, [0, -2]);
    assert_eq!(e.book.unwrap().id, 2);
    assert_eq!(e.tool, Tool::Select);
    click(&mut e, B::Section(Section::Gear));
    click(&mut e, B::Tab(Tab::Spells));
    click(&mut e, B::Select(2));
    let saved = e.encode();
    click_plan_tile(&mut e, [0, -3]);
    assert_eq!(e.encode(), saved);
    click(&mut e, B::Tab(Tab::Actors));
    assert_eq!(e.book.unwrap().section, Section::Gear);
    assert_eq!(e.book.unwrap().id, 2);
    click_action(&mut e, Action::Play);
    assert!(e.playing.is_some());
    e.key("Escape");
    assert!(e.playing.is_none());
    assert_eq!(e.book.unwrap().id, 2);
    e.key("/");
    assert!(e.searching() && e.book.is_none());
}

#[test]
fn sidebar_controls_fit_with_the_map_in_every_view() {
    use library::{Cmd as B, Section as S, Tab};
    let mut e = Editor::crypt_fixture();
    e.desktop_bar = true;
    for size in [[830, 580], [1200, 810], [1024, 1366], [1920, 1080]] {
        for mode in [Mode::Plan, Mode::Mixed, Mode::Three] {
            e.mode = mode;
            for tab in [Tab::Actors, Tab::Items, Tab::Spells] {
                e.book_cmd(B::Tab(tab));
                for section in [S::Details, S::Art, S::Gear] {
                    if tab != Tab::Actors && section == S::Gear {
                        continue;
                    }
                    e.book_cmd(B::Section(section));
                    e.compose(size, 1., [0.; 3]);
                    let get = |a| e.hits.iter().find(|h| h.action == a).unwrap().rect;
                    let world = get(if mode == Mode::Plan {
                        Action::Plan
                    } else {
                        Action::Look
                    });
                    for cmd in [
                        B::Close,
                        B::Tab(Tab::Actors),
                        B::Tab(Tab::Items),
                        B::Tab(Tab::Spells),
                    ] {
                        let b = get(Action::Book(cmd));
                        assert!(b.right() <= world.x && b.bottom() <= e.palette.y);
                    }
                    for h in &e.hits {
                        if !matches!(h.action, Action::Book(_) | Action::Rule(..)) {
                            continue;
                        }
                        assert!(h.rect.right() <= world.x || h.rect.x >= world.right());
                        if h.rect.x >= world.right() {
                            assert!(h.rect.bottom() <= world.bottom())
                        }
                        let center = [h.rect.cx(), h.rect.cy()];
                        assert_eq!(
                            e.hits
                                .iter()
                                .rev()
                                .find(|other| other.rect.has(center))
                                .unwrap()
                                .action,
                            h.action
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn sidebar_event_is_independent_through_undo_save_and_play() {
    use crate::rpg_rules::{
        behavior::{Output, OutputPort},
        encounter::Trigger::*,
    };
    use events::Command as E;
    use graph::Command as G;
    let mut e = Editor::crypt_fixture();
    e.select([0, -7]);
    let before = e.state.project.rules.behaviors[&3].clone();
    let click = |e: &mut Editor, cmd| click_action(e, Action::Event(cmd));
    click(&mut e, E::Picker);
    click(&mut e, E::Add(Talk));
    let append = E::Append(
        Talk,
        OutputPort {
            node: 0,
            output: Output::Next,
        },
    );
    click(&mut e, append);
    click(&mut e, E::Picker);
    click(&mut e, append);
    click(&mut e, E::Insert(graph::Kind::Say));
    click_action(
        &mut e,
        Action::Rule(encounter::Field::Dialogue(3, Talk, 1), 0),
    );
    e.key("Speak softly");
    e.key("Enter");
    graph_click(&mut e, G::Open(Talk, 0));
    assert_eq!(e.graph.as_ref().unwrap().trigger, Talk);
    assert_eq!(e.graph.as_ref().unwrap().event().nodes.len(), 1);
    graph_click(&mut e, G::Cancel);
    let saved = e.encode();
    for (t, graph) in &before.events {
        assert_eq!(&e.state.project.rules.behaviors[&3].events[t], graph);
    }
    click(&mut e, E::Remove(Talk));
    assert_eq!(&e.state.project.rules.behaviors[&3], &before);
    e.history(false);
    assert_eq!(saved, e.encode());
    e.history(true);
    assert_eq!(&e.state.project.rules.behaviors[&3], &before);
    e.load(&saved).unwrap();
    e.switch_map(1);
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -6],
        facing: 0,
    }
    .camera();
    e.key("t");
    assert!(e.notice.as_ref().unwrap().1.text.contains("Speak softly"));
    e.key("o");
    assert!(e.notice.as_ref().unwrap().1.text.contains("sword cuts"));
    e.key("f");
    assert!(e.notice.as_ref().unwrap().1.text.contains("brass key"));
    assert_eq!(e.playing.as_ref().unwrap().player.hp, 14);
}

#[test]
fn map_tools_match_library_placement_pick_and_selection() {
    use library::{Cmd as B, Section, Tab};
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Plan;
    e.compose([1152, 740], 1., [0.; 3]);
    let tools = [
        Tool::Paint,
        Tool::Erase,
        Tool::Pick,
        Tool::Room,
        Tool::Select,
    ];
    let rects = tools.map(|tool| {
        e.hits
            .iter()
            .find(|h| h.action == Action::Tool(tool))
            .unwrap()
            .rect
    });
    assert!(
        rects
            .windows(2)
            .all(|w| w[0].right() < w[1].x && w[0].y == w[1].y)
    );
    for (key, tool) in ["b", "e", "i", "r", "v"].into_iter().zip(tools) {
        e.key(key);
        assert_eq!(e.tool, tool);
    }
    click_action(&mut e, Action::Book(B::Tab(Tab::Actors)));
    e.compose([1152, 740], 1., [0.; 3]);
    let r = e
        .hits
        .iter()
        .find(|h| h.action == Action::Book(B::Select(2)))
        .unwrap()
        .rect;
    e.motion([r.cx(), r.cy()]);
    e.press(false);
    e.motion(e.plan.xy(0., -2.));
    e.release();
    let binding = e.cells()[&[0, -2]].binding.unwrap();
    click_action(&mut e, Action::Tool(Tool::Select));
    e.motion(e.plan.xy(0., -2.));
    e.press(false);
    assert_eq!(e.book.unwrap().section, Section::Events);
    e.motion(e.plan.xy(0., -3.));
    e.release();
    assert_eq!(e.cells()[&[0, -3]].binding, Some(binding));
    assert_eq!(e.cells()[&[0, -2]].object, None);
    assert_eq!(e.selected, Some([0, -3]));
    e.history(false);
    assert_eq!(e.cells()[&[0, -2]].binding, Some(binding));
    click_action(&mut e, Action::Tool(Tool::Pick));
    e.query = "torch".into();
    for group in &mut e.lib.groups {
        group.open = false;
    }
    let saved = e.encode();
    click_plan_tile(&mut e, [0, -2]);
    assert_eq!(e.encode(), saved);
    assert_eq!(e.tool, Tool::Paint);
    assert_eq!(e.brush, SKELETON);
    assert!(e.selected.is_none() && e.art_panel && e.query.is_empty());
    e.compose([1152, 740], 1., [0.; 3]);
    assert!(e.hits.iter().any(|h| h.action == Action::Brush(SKELETON)));
    click_action(&mut e, Action::Tool(Tool::Erase));
    click_action(&mut e, Action::Brush(SKELETON));
    assert_eq!(e.tool, Tool::Erase);
    click_plan_tile(&mut e, [0, -2]);
    assert!(e.cells()[&[0, -2]].binding.is_none());
    click_action(&mut e, Action::Book(B::Tab(Tab::Items)));
    click_action(&mut e, Action::Book(B::Select(1)));
    click_plan_tile(&mut e, [0, -2]);
    click_action(&mut e, Action::Tool(Tool::Pick));
    click_plan_tile(&mut e, [0, -2]);
    assert_eq!(e.book.unwrap().tab, Tab::Items);
    assert_eq!(e.book.unwrap().id, 1);
    assert_eq!(e.tool, Tool::Paint);
}

#[test]
fn sidebar_edits_step_arguments_and_preserves_door_defaults() {
    use crate::rpg_rules::encounter::{Step, Trigger::Look};
    use events::Command as E;
    let mut e = Editor::crypt_fixture();
    let click = |e: &mut Editor, cmd| click_action(e, Action::Event(cmd));
    e.select([6, 0]);
    let original = e.encode();
    click(&mut e, E::Adjust(Interact, 1, false, 1));
    assert_eq!(
        e.state.project.rules.behaviors[&2].events[&Interact].nodes[&1],
        Step::HasItem { item: 2 }
    );
    e.history(false);
    assert_eq!(e.encode(), original);
    e.select([0, -4]);
    assert!(e.event_target().is_none());
    click(&mut e, E::Picker);
    click(&mut e, E::Add(Look));
    let (id, door) = e.event_target().unwrap();
    assert!(door);
    let look_only = e.encode();
    assert_eq!(e.state.project.rules.behaviors[&id].events.len(), 1);
    click(&mut e, E::Picker);
    click(&mut e, E::Add(Interact));
    assert_eq!(
        e.state.project.rules.behaviors[&id].events[&Interact].nodes[&1],
        Step::Unlock
    );
    click(&mut e, E::Remove(Interact));
    assert_eq!(e.encode(), look_only);
    e.load(&look_only).unwrap();
}

#[test]
fn water_preview_is_reversible_and_survives_reload() {
    use water::Edit::*;
    let mut e = Editor::new();
    e.mode = Mode::Mixed;
    let before = e.encode();
    click_action(&mut e, Action::Terrain);
    click_action(&mut e, Action::Tool(Tool::Sculpt(Shape::Water)));
    click_plan_tile(&mut e, [3, 7]);
    click_action(&mut e, Action::Water(Nudge(4)));
    let d = e.water.as_ref().unwrap().preview.as_ref().ok().unwrap();
    assert_eq!(d.water[0].level(), 2.5);
    assert!(d.water[0].open);
    assert!(before == e.encode());
    click_action(&mut e, Action::Water(Nudge(4)));
    assert!(
        e.water.as_ref().unwrap().preview.is_err(),
        "water reached deck"
    );
    click_action(&mut e, Action::Water(Cancel));
    assert!(before == e.encode());
    e.mode = Mode::Plan;
    click_plan_tile(&mut e, [-3, 7]);
    click_action(&mut e, Action::Water(Remove));
    assert!(e.map().water.is_empty());
    assert!(e.passable_at(0, [0, 7]));
    e.history(false);
    assert!(before == e.encode());
    assert!(!e.passable_at(0, [0, 7]));
    assert!(e.passable_at(1, [0, 7]));
    click_plan_tile(&mut e, [-3, 7]);
    e.apply_number(Number::Water, "0.75");
    click_action(&mut e, Action::Water(Apply));
    let lowered = e.encode();
    e.load(&lowered).unwrap();
    assert!(e.passable_at(0, [0, 7]));
    e.camera.x = 0.;
    e.camera.y = 7.;
    e.play();
    assert!(e.wade_speed() < 1.);
    e.camera.level = 1;
    assert_eq!(e.wade_speed(), 1.);
}

#[test]
fn water_stops_at_dry_diagonals_and_reflows_when_lowered() {
    let mut m = Map::new("Pool");
    m.visual.outdoors = true;
    m.arrival.point = [2, 0];
    for x in 0..=2 {
        m.cells.insert([x, 0], Cell::default());
    }
    m.terrain.set([1, 0], 2.);
    m.terrain.set([0, 1], 2.);
    m.terrain.set([2, 0], 2.);
    m.terrain.set([2, 1], 2.);
    m.water.push(water::Basin::new([0, 0], 16));
    m.refill().unwrap();
    assert_eq!(m.water[0].wet[&[0, 0]], 1);
    assert!(m.water_at(0, [1, 0]).is_none());
    m.terrain.set([1, 0], 0.);
    m.refill().unwrap();
    assert_eq!(m.water[0].wet[&[0, 0]], 3);
    assert!(m.water_at(0, [1, 0]).is_some());
    assert!(m.water_at(0, [2, 0]).is_none());
    m.water.push(water::Basin::new([1, 0], 12));
    assert!(m.refill().is_err());
    m.water.pop();
    m.arrival.point = [0, 0];
    m.terrain.set([0, 1], 0.);
    assert!(m.refill().is_err());
}
