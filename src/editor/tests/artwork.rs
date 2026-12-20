use super::*;

#[test]
fn each_frame_has_artwork_in_both_sets() {
    use image::GenericImageView;
    let lib = Library::new();
    let palette: BTreeSet<_> = trial_art("palette").pixels().map(|p| p.0).collect();
    for classic in [false, true] {
        let sheet = art::atlas(classic);
        let mut cells = vec![false; (ART_WIDTH * ART_HEIGHT) as usize];
        let mut icons = BTreeSet::new();
        let mut starters = BTreeSet::new();
        for b in lib
            .catalog
            .entries
            .iter()
            .filter(|b| b.sheet != "interface")
        {
            for i in 0..b.frames.len() {
                let r = art::frame(b, i, classic);
                assert!(r.right() <= ART_WIDTH as f32 && r.bottom() <= art::CUSTOM_Y as f32);
                if !classic {
                    assert!(r.w >= 32. && r.h >= 32.);
                    if b.sheet == "actors" {
                        assert_eq!((r.w, r.h), (32., 64.));
                    }
                }
                let tile = sheet.view(r.x as u32, r.y as u32, r.w as u32, r.h as u32);
                let mut visible = false;
                for (x, y, p) in tile.pixels() {
                    let index = (y + r.y as u32) * ART_WIDTH + x + r.x as u32;
                    assert!(
                        !std::mem::replace(&mut cells[index as usize], true),
                        "Overlap {} frame {i}",
                        b.id
                    );
                    if p[3] != 0 {
                        visible = true;
                        assert!(palette.contains(&p.0), "{} frame {i} has {p:?}", b.id);
                    }
                }
                assert!(visible, "Empty {} frame {i}", b.id);
                if !classic && i == 0 && b.sheet == "actors" {
                    assert!(
                        starters.insert(tile.to_image().into_raw()),
                        "Duplicate initial pose {}",
                        b.id
                    );
                }
                if !classic && matches!(b.sheet.as_str(), "items" | "spells") {
                    assert_eq!((r.w, r.h), (32., 32.));
                    assert!(
                        icons.insert(tile.to_image().into_raw()),
                        "Duplicate {}",
                        b.id
                    );
                }
            }
        }
        if !classic {
            assert_eq!(icons.len(), 122);
            assert_eq!(starters.len(), 90);
        }
    }
}

#[test]
fn art_set_preview_keeps_native_replacements_and_can_be_cancelled_or_undone() {
    use StyleAction::*;
    let mut e = Editor::new();
    e.choose(747);
    let mut knight = e.copy();
    assert_eq!(knight.dimensions(), (32, 64));
    knight.put_pixel(4, 12, image::Rgba([19, 21, 17, 255]));
    e.paste(knight.clone());
    let baseline = e.encode();
    let click = |e: &mut Editor, a| click_action(e, Action::Inspect(a));
    for apply in [false, true] {
        click(&mut e, Open);
        click(&mut e, Section(super::super::Section::Artwork));
        click(&mut e, ArtSet(true));
        assert_eq!(e.copy().dimensions(), (16, 16));
        assert_eq!(e.encode(), baseline);
        click(&mut e, if apply { Apply } else { Cancel });
        if !apply {
            assert_eq!(e.copy(), knight)
        }
    }
    let data = e.encode();
    e.history(false);
    assert_eq!(e.copy(), knight);
    e.history(true);
    assert!(e.lib.classic);
    let mut fresh = Editor::new();
    fresh.load(&data).unwrap();
    assert!(fresh.lib.classic);
    fresh.choose(747);
    assert_eq!(fresh.copy().dimensions(), (16, 16));
    click(&mut fresh, Open);
    click(&mut fresh, Section(super::super::Section::Artwork));
    click(&mut fresh, ArtSet(false));
    click(&mut fresh, Apply);
    assert_eq!(fresh.copy(), knight);
}

#[test]
fn starter_icons_do_not_alias_their_shared_classic_tiles() {
    use library::{Cmd, Tab};
    let mut e = Editor::new();
    e.book_cmd(Cmd::Tab(Tab::Items));
    e.book_cmd(Cmd::Select(9));
    let knife = e.copy();
    e.book_cmd(Cmd::Select(2));
    let dagger = e.copy();
    assert_ne!(knife, dagger);
    e.paste(RgbaImage::from_pixel(32, 32, image::Rgba([3, 7, 19, 255])));
    e.book_cmd(Cmd::Select(9));
    assert_eq!(e.copy(), knife);
    e.book_cmd(Cmd::Close);
    e.history(false);
    e.book_cmd(Cmd::Tab(Tab::Items));
    e.book_cmd(Cmd::Select(2));
    assert_eq!(e.copy(), dagger);
}

#[test]
#[ignore = "Captures the same room and camera with the two native sets."]
fn render_art_sets() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    for (p, id) in [
        ([0, -2], Some(747)),
        ([-1, -2], Some(708)),
        ([1, -2], Some(712)),
        ([2, -2], None),
    ] {
        e.map_mut().cells.get_mut(&p).unwrap().object = id;
    }
    e.opened.clear();
    let camera = Camera {
        x: 1.1,
        y: 0.42,
        yaw: -0.43,
        pitch: -0.10,
        ..Camera::default()
    };
    let (w, h) = (960, 640);
    for (classic, name) in [(true, "classic"), (false, "first-light")] {
        e.lib.apply_set(&e.state.project, &mut e.canvas, classic);
        let scene = view::View {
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
        e.canvas.begin([w, h], 1.);
        let area = e.canvas.screen;
        scene.scene(&mut e.canvas, area, None, e.state.project.styles.get(0));
        let pixels = read_frame(&mut gpu, &mut e.canvas, w, h);
        image::save_buffer(
            format!("target/art-{name}.png"),
            &pixels,
            w,
            h,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }

    // Native-size samples magnified by whole pixels for the artwork guide.
    let (w, h) = (1024, 576);
    let c = &mut e.canvas;
    c.begin([w, h], 1.);
    c.slate(c.screen, 0.95, 0.62);
    c.frame(c.screen);
    for (y, title, ids) in [
        (
            16.,
            "Characters",
            [783, 744, 749, 737, 747, 754, 790, 739, 806, 798],
        ),
        (
            272.,
            "Items",
            [1, 2, 3, 4, 5, 6, 19, 42, 46, 68].map(|id| id + art::ITEMS),
        ),
        (
            420.,
            "Spells",
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 100].map(|id| id + art::SPELLS),
        ),
    ] {
        c.text(
            title,
            rect(36., y, 212., 36.),
            21.,
            Face::Title,
            rgb(0xf1cca1),
            false,
        );
        c.fill(rect(193., y + 18., 790., 1.), rgb(0x5e5651));
        for (i, id) in ids.into_iter().enumerate() {
            let uv = e.lib.uv(id, 0);
            let scale = if uv.h == 64. { 3. } else { 2. };
            let b = rect(32. + 96. * i as f32, y + 42., 96., uv.h * scale);
            c.sprite(b.fit(uv.w, uv.h), uv, WHITE);
        }
    }
    let pixels = read_frame(&mut gpu, c, w, h);
    image::save_buffer("target/artwork.png", &pixels, w, h, image::ColorType::Rgba8).unwrap();
}

#[test]
fn character_pose_picker_covers_the_native_frames_and_preserves_the_baseline() {
    let mut e = Editor::new();
    for id in [726, 737, 739, 744, 747, 798, 806] {
        let clips = e.lib.clips(id);
        let seen: BTreeSet<_> = clips
            .iter()
            .flat_map(|c| c.frames.iter().copied())
            .collect();
        let poses = e.lib.brush(id).frames.len();
        assert_eq!(seen, (0..poses).collect(), "{id}");
        assert_eq!(clips.last().unwrap().at(50.), poses - 1);
    }
    let full = e.lib.uv(758, 0);
    let symbol = e.lib.symbol(758, full);
    assert!(symbol.h < full.h);
    assert!(symbol.bottom() <= full.bottom());

    e.choose(758);
    assert_eq!(e.copy().dimensions(), (32, 64));
}

#[test]
#[ignore = "Exports the website feature illustrations and library counts to target/."]
fn render_feature_art() {
    use art::{ITEMS, SPELLS};
    use image::GenericImageView;
    let e = Editor::new();
    let rules = &e.state.project.rules;
    let stats = serde_json::json!({
        "brushes": e.lib.groups.iter().map(|g| g.all.len()).sum::<usize>(),
        "categories": e.lib.groups.len(),
        "actors": rules.actors.len(),
        "items": rules.items.len(),
        "spells": rules.spells.len(),
    });
    std::fs::write("target/library-counts.json", format!("{stats:#}\n")).unwrap();

    // Use the same first frames as the palette, including the tall door and actor art.
    let strip = |name: &str, ids: &[BrushId], columns: u32| {
        let mut pixels = RgbaImage::new(136, 68);
        for (i, &id) in ids.iter().enumerate() {
            let r = e.lib.uv(id, 0);
            let frame = e
                .lib
                .pixels
                .view(r.x as u32, r.y as u32, r.w as u32, r.h as u32);
            let cell = 136 / columns;
            let x = (i as u32 % columns) * cell + (cell - frame.width()) / 2;
            let h = 68 / (ids.len() as u32 / columns);
            let y = (i as u32 / columns) * h + (h - frame.height()) / 2;
            image::imageops::overlay(&mut pixels, &*frame, x.into(), y.into());
        }
        pixels.save(format!("target/feature-{name}.png")).unwrap();
    };
    strip(
        "tiles",
        &[171, 113, 246, 115, art::PLANKS, 392, 70, FLOOR],
        4,
    );
    strip("actors", &[739, 747, 737], 3);
    strip("items", &[ITEMS + 2, ITEMS + 3, ITEMS + 5], 3);
    strip("spells", &[SPELLS + 26, SPELLS + 100, SPELLS + 12], 3);
    strip("terrain", &[581, 534, 582], 3);
    strip("buildings", &[155, art::OAK_DOOR, 155], 3);
    strip("lighting", &[TORCH, 504, 327], 3);
    strip("behavior", &[ITEMS + 1, 712, ITEMS + 65], 3);
}
