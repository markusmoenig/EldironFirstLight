use super::*;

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
    let pixels = RgbaImage::from_pixel(16, 16, image::Rgba([48, 250, 120, 255]));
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
    let original = Library::new().original;
    // Exclude the new strips when deriving the source palette.
    let original = image::imageops::crop_imm(&original, 0, 0, 512 + 576, 704).to_image();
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
    editor.lib.strips.clear();
    for version in ["before", "after"] {
        if version == "after" {
            // Isolate the original four-frame experiment from later artwork.
            let mut x = editor.lib.original.width() - ART_TRIAL.len() as u32 * 32;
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
                lib: &editor.lib,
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
    for &(id, _) in art::STRIPS {
        editor.choose(id);
        let mut unique = BTreeSet::new();
        for frame in 0..editor.lib.brush(id).frames.len() {
            editor.frame = frame;
            let img = editor.copy();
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
            lib: &editor.lib,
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
            lib: &e.lib,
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
            lib: &e.lib,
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
    use StyleAction::*;
    use rpg_color::{output, palette};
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
    use rpg_color::{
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
            lib: &e.lib,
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
    e.select([0, -6]);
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
    e.camera.y = -4.;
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
fn linked_play_restores_editor_and_keeps_time_and_local_doors() {
    let mut e = Editor::new();
    let original = e.encode();
    assert!(e.map().visual.outdoors);
    assert_eq!(e.map().name, "Overland");
    e.play();
    let clock = e.playing.as_ref().unwrap().clock;
    for y in -4..=0 {
        assert!(e.passable([0, y]));
    }
    e.camera.y = -4.;
    assert!(!e.passable([0, -6]));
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
        rpg_visual::TransitionKind::Fade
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
    assert_eq!(e.camera.point(), [0, -4]);
    e.key("Escape");
    assert_eq!(e.state.map, 0);
    assert_eq!(e.camera.point(), e.map().arrival.point);
    assert!(e.entry.is_none() && e.opened.is_empty());
    assert_eq!(e.encode(), original);
}

#[test]
fn map_panel_assignment_clock_and_links_round_trip() {
    use MapAction as M;
    use rpg_visual::TransitionKind::*;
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
    e.select([0, -6]);
    change(&mut e, M::Link(1));
    assert_eq!(e.map().cells[&[0, -6]].gate.unwrap().map, 3);
    e.history(false);
    assert_eq!(e.map().cells[&[0, -6]].gate.unwrap().map, 2);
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
        rpg_visual::TransitionKind::Instant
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
    assert_eq!(e.query, "jl");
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
    walk(&mut e, 0, -1., 40);
    walk(&mut e, 1, -1., 60);
    e.camera.yaw = 0.;
    e.interact();
    assert_eq!(e.map().name, "Crypt");
    e.play();
    assert_eq!(e.encode(), original);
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
    e.motion(e.plan.xy(-4., 9.));
    render(&mut e, "terrain-paint");
    e.play();
    for (name, x, y, yaw, pitch) in [
        ("valley", 0., 16., 0., -0.225),
        ("crossing", -4., 10., 0.94, -0.27),
        ("tavern-front", 0., 2., std::f32::consts::FRAC_PI_2, 0.16),
        ("tavern-approach", -1., 4., 1.28, 0.08),
        ("under-bridge", -3., 7., std::f32::consts::FRAC_PI_2, 0.12),
    ] {
        e.camera = Camera {
            x,
            y,
            yaw,
            pitch,
            ..Default::default()
        };
        render(&mut e, name);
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
    let torch = e.cells()[&[5, 1]];
    e.motion(e.plan.xy(5., 1.));
    e.press(false);
    e.release();
    let painted = e.cells()[&[5, 1]];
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
        assert!(plan.y > hit(Action::Tool(Tool::Room)).bottom());
        let gap = hit(Action::Floor(FloorAction::Toggle)).x - hit(Action::Terrain).right();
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
    e.mouse = [130., 198.];
    e.compose([1152, 740], 1., [0.; 3]);
    RgbaImage::from_raw(1152, 740, read_frame(&mut gpu, &mut e.canvas, 1152, 740))
        .unwrap()
        .save("target/desktop-menu.png")
        .unwrap();
}
