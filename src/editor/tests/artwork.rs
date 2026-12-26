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

#[test]
#[ignore = "Native directional artwork and grip inspectors"]
fn render_actor_directions() {
    let mut e = Editor::crypt_fixture();
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut shot = |e: &mut Editor, name: &str| {
        let (w, h) = (1344, 840);
        e.compose([w, h], 1.1, [0.; 3]);
        RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap()
    };
    e.mode = Mode::Three;
    e.set_tool(Tool::Select);
    e.select([0, -7]);
    e.art_panel = true;
    e.camera.y = -5.;
    e.direction_edit(direction::Edit::Turn(1));
    e.animate = false;
    shot(&mut e, "actor-directions");
    e.direction_edit(direction::Edit::Hands);
    shot(&mut e, "actor-grips");
}

#[test]
fn directional_poses_have_native_ink_and_valid_grips() {
    let lib = Library::new();
    let palette: BTreeSet<_> = trial_art("palette").pixels().map(|p| p.0).collect();
    let mut count = 0;

    for b in lib.catalog.entries.iter().filter(|b| direction::actor(b)) {
        count += 1;
        let id = b.brush_index;
        assert_eq!(lib.views(id), 8);
        for frame in 0..b.frames.len() {
            for d in 0..8 {
                let pose = lib.pose(id, frame, d);
                assert_eq!(pose.dimensions(), (32, 64));
                assert!(
                    pose.pixels().any(|p| p[3] != 0),
                    "empty {} frame {frame} view {d}",
                    b.name
                );
                assert!(
                    pose.pixels().all(|p| p[3] == 0 || palette.contains(&p.0)),
                    "bad ink {} frame {frame} view {d}",
                    b.name
                );
                for g in lib.grips(id, frame, d) {
                    assert!((0..32).contains(&g.pixel.0) && (0..64).contains(&g.pixel.1));
                }
            }
        }
    }
    assert_eq!(count, 87);
}

#[test]
fn directional_camera_and_actor_headings_are_independent() {
    use direction::{heading, row};
    use std::f32::consts::FRAC_PI_4;
    for h in 0..8 {
        let a = h as f32 * FRAC_PI_4;
        assert_eq!(heading(a.sin(), -a.cos()), h);
        assert_eq!(row(a, [a.sin(), -a.cos()], 8), 4);
        assert_eq!(row(a, [-a.sin(), a.cos()], 4), 0);
        assert_eq!(row(a, [0., -1.], 8), (12 - h) % 8);
        assert_eq!(row(a, [0., -1.], 1), 0);
    }
    assert_eq!(row(0., [1., -1.], 8), 5);
}

#[test]
fn directional_inspector_round_trips_grips_poses_and_sheets() {
    use direction::Edit::*;
    let mut e = Editor::crypt_fixture();
    e.mode = Mode::Three;
    e.set_tool(Tool::Select);
    e.select([0, -7]);
    let press = |e: &mut Editor, a| click_action(e, Action::Direction(a));
    click_action(&mut e, Action::ArtPanel);
    press(&mut e, Face(1));
    press(&mut e, Turn(1));
    assert_eq!(e.cells()[&[0, -7]].heading, 5);
    assert_eq!(e.view_row(), 1);
    click_action(&mut e, Action::Clip(2));
    click_action(&mut e, Action::Frame(6));
    let original = e.copy();
    let custom = RgbaImage::from_pixel(32, 64, image::Rgba([27, 43, 122, 255]));
    e.paste(custom.clone());
    assert_eq!(e.copy(), custom);
    e.history(false);
    assert_eq!(e.copy(), original);
    e.history(true);
    assert_eq!(e.copy(), custom);
    press(&mut e, Hands);
    press(&mut e, Hand(1));
    let old = e.lib.grips(737, 6, 1);
    press(&mut e, Position);
    press(&mut e, Angle(15));
    press(&mut e, Depth);
    let grips = e.lib.grips(737, 6, 1);
    assert_eq!(old[0], grips[0]);
    assert_ne!(old[1].pixel, grips[1].pixel);
    assert_ne!(old[1].behind, grips[1].behind);
    assert_ne!(old[1].degrees, grips[1].degrees);
    let mut other = Editor::new();
    other.load(&e.encode()).unwrap();
    assert_eq!(other.lib.grips(737, 6, 1), grips);
    assert_eq!(other.lib.pose(737, 6, 1), custom);
    other.switch_map(1);
    assert_eq!(other.cells()[&[0, -7]].heading, 5);
    press(&mut e, Reset);
    assert_eq!(e.lib.grips(737, 6, 1), old);
    press(&mut e, Sheet);
    assert_eq!(e.copy().dimensions(), (384, 512));
    press(&mut e, Views(4));
    let mut atlas = e.copy();
    assert_eq!(atlas.dimensions(), (384, 256));
    let before = e.encode();
    e.paste(custom.clone());
    assert_eq!(before, e.encode());
    for i in 0..4 {
        atlas.put_pixel(0, 64 * i, image::Rgba([i as u8, 30, 22, 255]));
    }
    e.paste(atlas.clone());
    assert_eq!(e.copy(), atlas);
    assert_eq!(e.lib.pose(737, 6, 1), custom);
    other.load(&e.encode()).unwrap();
    assert_eq!(other.lib.views(737), 4);
    assert_eq!(other.lib.pose(737, 0, 6).get_pixel(0, 0)[0], 3);
    press(&mut e, Views(1));
    e.paste(custom.clone());
    assert_eq!(e.lib.pose(737, 11, 0), custom);
    e.state.project.sheets.get_mut(&737).unwrap().views = 3;
    assert!(other.load(&e.encode()).is_err());
}
#[test]
fn directional_combat_is_transient() {
    use direction::Act;
    let mut e = Editor::crypt_fixture();
    let original = e.encode();
    let at = [0, -7];
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -5],
        facing: 0,
    }
    .camera();
    e.cells_mut().get_mut(&at).unwrap().heading = 0;
    e.play_cmd(adventure::Cmd::Attack);
    let session = e.playing.as_ref().unwrap();
    assert_eq!(
        session.adventure.motion.unwrap().current().action,
        Act::Attack
    );
    let enemy = e.cells()[&at];
    assert_eq!(enemy.heading, 4);
    assert_eq!(enemy.motion.unwrap().action, Act::Attack);
    let b = enemy.binding.unwrap();
    let s = e.playing.as_mut().unwrap();
    s.fixtures.hp.insert(b.placement, 0);
    s.fixtures.hidden.insert(b.placement);
    e.after_attack(at, b);
    assert_eq!(e.cells()[&at].motion.unwrap().action, Act::Fall);
    assert_eq!(e.cells()[&at].object, None);
    assert_eq!(e.encode(), original);
}

#[test]
fn directional_actor_library_opens_the_shared_brush() {
    let mut e = Editor::crypt_fixture();
    e.book_cmd(library::Cmd::Tab(library::Tab::Actors));
    e.book_cmd(library::Cmd::Select(2));
    e.book_cmd(library::Cmd::Section(library::Section::Art));
    let before = e.encode();
    click_action(&mut e, Action::Direction(direction::Edit::Open(737)));
    assert!(e.book.is_none() && e.art_panel);
    assert_eq!(e.brush, 737);
    click_action(&mut e, Action::Direction(direction::Edit::Turn(-1)));
    assert_eq!(e.view_row(), 7);
    click_action(&mut e, Action::Clip(3));
    assert_eq!(e.lib.clips(e.brush)[e.clip].name, "Cast");
    assert_eq!(e.encode(), before);
}

#[test]
fn humanoid_slots_follow_hero_npc_companion_and_checkpoint() {
    use crate::rpg_rules::encounter::{Companion, Slot::*};
    use library::{Cmd::*, Tab::*};
    let mut e = Editor::new();
    let click = |e: &mut Editor, b| click_action(e, Action::Book(b));
    click(&mut e, Tab(Actors));
    click(&mut e, Section(library::Section::Rig));
    let before = e.encode();
    click(&mut e, Turn(1));
    click(&mut e, Pose(1));
    assert_eq!(before, e.encode());
    for (slot, id) in [(Main, 2), (Off, 3), (Body, 21), (Head, 23)] {
        click(&mut e, SlotPicker(Some(slot)));
        click(&mut e, Wear(slot, Some(id)));
    }
    let authored = e.encode();
    let kit = e.state.project.rules.actors[&1].profile.loadout.unwrap();
    assert_eq!(kit.protection(&e.state.project.rules), 10);
    assert_eq!(e.state.project.rules.actors[&1].inventory.len(), 4);
    e.history(false);
    assert_eq!(
        e.state.project.rules.actors[&1]
            .profile
            .loadout
            .unwrap()
            .head,
        None
    );
    e.history(true);
    assert_eq!(authored, e.encode());
    click(&mut e, Humanoid(false));
    assert!(e.lib.costume(&e.state.project.rules, 1, None).is_none());
    click(&mut e, Humanoid(true));
    assert_eq!(authored, e.encode());
    click_action(&mut e, Action::Direction(direction::Edit::FitHands));
    let costume = direction::Costume::resolve(&e.state.project.rules, kit);
    let original = e.lib.dressed(e.frame, e.view_row(), costume);
    click_action(&mut e, Action::Direction(direction::Edit::Position));
    assert_ne!(original, e.lib.dressed(e.frame, e.view_row(), costume));
    e.load(&authored).unwrap();
    e.play();
    assert_eq!(e.playing.as_ref().unwrap().player.equipped, kit);
    let save = e.checkpoint_bytes().unwrap();
    e.play_cmd(adventure::Cmd::Use(3));
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!(p.equipped.off_hand, None);
    assert_eq!(p.equipped.protection(&e.state.project.rules), 8);
    e.compose([1152, 740], 1., [0.; 3]);
    assert_eq!(e.canvas.poses.worn.unwrap().off, None);
    e.restore_checkpoint(&save).unwrap();
    assert_eq!(e.playing.as_ref().unwrap().player.equipped, kit);
    e.play();
    e.book_cmd(Tab(Actors));
    e.book_cmd(Select(4));
    e.book_cmd(Section(library::Section::Rig));
    click(&mut e, SlotPicker(Some(Off)));
    click(&mut e, Wear(Off, Some(22)));
    let r = &e.state.project.rules;
    let a = &r.actors[&4];
    let companion = Companion::recruit(a, r);
    assert_eq!(companion.equipped.off_hand, Some(22));
    assert_eq!(companion.equipped.armor, Some(19));
    assert_eq!(companion.equipped, a.loadout(r));
    e.book_cmd(Tab(Items));
    e.book_cmd(Select(22));
    e.book_cmd(Adjust(library::Prop::Model, 1));
    assert_eq!(
        e.state.project.rules.actors[&4]
            .profile
            .loadout
            .unwrap()
            .off_hand,
        None
    );
    assert!(e.state.project.rules.valid());
}

#[test]
fn humanoid_models_cover_every_angle_and_the_cache_distinguishes_gear() {
    use crate::rpg_rules::encounter::{Gear, Slot};
    let mut e = Editor::new();
    let palette: BTreeSet<_> = trial_art("palette").pixels().map(|p| p.0).collect();
    for &gear in Gear::ALL {
        let mut kit = direction::Costume::default();
        *match gear.slot() {
            Slot::Main => &mut kit.weapon,
            Slot::Off => &mut kit.off,
            Slot::Body => &mut kit.body,
            Slot::Head => &mut kit.head,
        } = Some(gear);
        for row in 0..8 {
            for f in 0..12 {
                let px = e.lib.dressed(f, row, kit);
                assert_eq!(px.dimensions(), (32, 64));
                assert!(px.pixels().all(|p| p[3] == 0 || palette.contains(&p.0)));
                assert!(px.pixels().any(|p| p[3] > 0));
            }
        }
        let empty = direction::Costume::default();
        assert_ne!(
            e.lib.dressed(0, 0, empty),
            e.lib.dressed(0, 0, kit),
            "{gear:?}"
        );
        let mut uv = |outfit| {
            e.canvas
                .poses
                .actor_uv(&e.lib, None, 783, 0, 0, Some(outfit))
        };
        let first = uv(kit);
        let second = uv(empty);
        assert_ne!((first.x, first.y), (second.x, second.y));
        let again = uv(kit);
        assert_eq!((first.x, first.y), (again.x, again.y));
    }
}

use crate::rpg_rules::encounter::Gear;
fn wardrobe() -> [(Option<Gear>, Option<Gear>, Option<Gear>, Option<Gear>); 6] {
    use crate::rpg_rules::encounter::Gear::*;
    [
        (None, None, None, None),
        (Some(Knife), Some(Buckler), Some(Leather), None),
        (Some(Sword), Some(Shield), Some(Plate), Some(Helm)),
        (Some(Axe), Some(Shield), Some(Mail), None),
        (Some(Bow), None, Some(Tunic), Some(Hood)),
        (Some(Staff), None, Some(Robe), Some(Hood)),
    ]
}

#[test]
#[ignore = "Export the website rigging demo from the actual humanoid poses"]
fn render_rigging() {
    let lib = Library::new();
    let clips: Vec<_> = lib
        .clips(direction::HUMAN)
        .iter()
        .map(|clip| {
            // Include the return stroke of Idle and let the last Fall pose settle.
            let ticks = match clip.name {
                "Idle" => 4,
                "Fall" => 7,
                _ => clip.frames.len(),
            };
            let frames: Vec<_> = (0..ticks)
                .map(|i| clip.at((i * clip.ms) as f32 / 1000.))
                .collect();
            serde_json::json!({"name": clip.name, "ms": clip.ms, "frames": frames})
        })
        .collect();
    let demo = serde_json::json!({
        "characters": creator::BUILTINS.map(|(name, _)| name),
        "views": direction::ROWS,
        "clips": clips,
    });
    std::fs::write(
        "target/rigging.json",
        serde_json::to_string_pretty(&demo).unwrap() + "\n",
    )
    .unwrap();
    for (index, (_, look)) in creator::BUILTINS.into_iter().enumerate() {
        // Each horizontal strip contains all six outfits for each of twelve poses.
        let mut sheet = RgbaImage::new(32 * 6 * 12, 64 * 8);
        for (i, (weapon, off, body, head)) in wardrobe().into_iter().enumerate() {
            let kit = direction::Costume {
                look,
                weapon,
                off,
                body,
                head,
            };
            for frame in 0..12 {
                for view in 0..8 {
                    let pose = lib.dressed(frame, view, kit);
                    assert_eq!(pose.dimensions(), (32, 64));
                    image::imageops::overlay(
                        &mut sheet,
                        &pose,
                        ((frame * 6 + i) * 32) as i64,
                        i64::from(view) * 64,
                    );
                }
            }
        }
        sheet.save(format!("target/rigging-{index}.png")).unwrap();
    }
}

#[test]
#[ignore = "Native humanoid equipment inspector and wardrobe examples"]
fn render_humanoid() {
    use crate::rpg_rules::encounter::Slot::*;
    use library::{Cmd::*, Tab::*};
    let mut e = Editor::crypt_fixture();
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    e.mode = Mode::Three;
    e.camera.y = -4.8;
    e.set_tool(Tool::Erase);
    e.paint([0, -7]);
    e.book_cmd(Tab(Actors));
    e.book_cmd(Select(6));
    e.book_cmd(Section(library::Section::Rig));
    e.book_cmd(Wear(Off, Some(3)));
    e.book_cmd(Wear(Body, Some(21)));
    e.book_cmd(Wear(Head, Some(23)));
    e.place_definition([0, -7], e.book.unwrap());
    assert_eq!(e.cells()[&[0, -7]].object, Some(747));
    e.cells_mut().get_mut(&[0, -7]).unwrap().heading = 3;
    e.set_tool(Tool::Select);
    let (w, h) = (1344, 840);
    e.compose([w, h], 1.1, [0.; 3]);
    RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
        .unwrap()
        .save("target/humanoid-rig.png")
        .unwrap();
    let mut grid = RgbaImage::from_pixel(40 * 6, 68 * 3, image::Rgba([38, 40, 48, 255]));
    for (i, (weapon, off, body, head)) in wardrobe().into_iter().enumerate() {
        let costume = direction::Costume {
            weapon,
            off,
            body,
            head,
            ..Default::default()
        };
        for (j, d) in [0, 7, 4].into_iter().enumerate() {
            image::imageops::overlay(
                &mut grid,
                &e.lib.dressed(0, d, costume),
                i as i64 * 40 + 4,
                j as i64 * 68 + 2,
            );
        }
    }
    image::imageops::resize(
        &grid,
        grid.width() * 4,
        grid.height() * 4,
        image::imageops::FilterType::Nearest,
    )
    .save("target/humanoid-gear.png")
    .unwrap();
}

#[test]
#[ignore = "native WGPU Character Creator guide captures"]
fn render_creator() {
    use crate::rpg_rules::encounter::{Gear, Slot::*};
    use creator::Edit as E;
    use library::{Cmd::*, Tab::*};
    let mut e = Editor::new();
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    e.book_cmd(Tab(Items));
    e.book_cmd(Select(2));
    e.book_cmd(Copy);
    let sword = e.book.unwrap().id;
    e.book_cmd(Adjust(library::Prop::Model, -1));
    e.commit_rule_text(encounter::Field::Item(sword), "Short sword");
    assert_eq!(
        e.state.project.rules.items[&sword].gear(),
        Some(Gear::Sword)
    );
    e.book_cmd(Tab(Actors));
    e.book_cmd(Select(1));
    e.book_cmd(Section(library::Section::Rig));
    e.book_cmd(Wear(Main, Some(sword)));
    e.book_cmd(Wear(Off, Some(3)));
    e.create(E::Open);
    e.motion([0.; 2]);
    for (name, w, h) in [
        ("character-creator", 1600, 992),
        ("creator-equipment", 1216, 810),
    ] {
        e.compose([w, h], 1. / 0.85, [0.; 3]);
        RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
            .unwrap()
            .save(format!("target/{name}.png"))
            .unwrap();
        e.create(E::Equipment(true));
        e.create(E::Preset(1));
        e.create(E::View(7));
    }
    // Show the same starter actor used by the Tavern dialogue and shop.
    e.create(E::Cancel);
    e.book_cmd(Select(3));
    e.book_cmd(Section(library::Section::Rig));
    e.create(E::Open);
    assert_eq!(
        e.creator.as_ref().unwrap().draft.look,
        creator::BUILTINS[7].1
    );
    let (w, h) = (1280, 820);
    e.compose([w, h], 1. / 0.85, [0.; 3]);
    RgbaImage::from_raw(w, h, read_frame(&mut gpu, &mut e.canvas, w, h))
        .unwrap()
        .save("target/innkeeper-creator.png")
        .unwrap();

    let mut portraits = RgbaImage::new(320, 32);
    let mut sheet = RgbaImage::from_pixel(320, 108, image::Rgba([14, 21, 29, 255]));
    for (i, (_, look)) in creator::BUILTINS.into_iter().enumerate() {
        let kit = direction::Costume {
            look,
            ..Default::default()
        };
        let portrait = e.lib.portrait(kit);
        image::imageops::overlay(&mut portraits, &portrait, 4 + i as i64 * 40, 0);
        image::imageops::overlay(&mut sheet, &portrait, 4 + i as i64 * 40, 4);
        image::imageops::overlay(&mut sheet, &e.lib.dressed(0, 1, kit), 4 + i as i64 * 40, 40);
    }
    portraits.save("target/character-portraits.png").unwrap();
    image::imageops::resize(&sheet, 1280, 432, image::imageops::FilterType::Nearest)
        .save("target/character-lineup.png")
        .unwrap();
}

#[test]
fn creator_stages_presets_and_loadout_as_one_project_edit() {
    use crate::rpg_rules::encounter::Slot;
    use creator::Edit as E;
    use library::{Cmd::*, Tab::*};
    let mut e = Editor::new();
    click_action(&mut e, Action::Book(Tab(Actors)));
    click_action(&mut e, Action::Book(Section(library::Section::Rig)));
    let initial = e.encode();
    let click = |e: &mut Editor, cmd| click_action(e, Action::Create(cmd));
    click(&mut e, E::Open);
    click(&mut e, E::Random);
    click(&mut e, E::Preset(3));
    click(&mut e, E::View(7));
    click(&mut e, E::Pose(1));
    click(&mut e, E::Pause);
    e.key("ArrowRight");
    let draft = e.creator.as_ref().unwrap();
    assert!(draft.paused && draft.view == 0 && draft.pose == 1);
    click(&mut e, E::Cancel);
    assert_eq!(initial, e.encode());
    click(&mut e, E::Open);
    click(&mut e, E::Preset(1));
    click(&mut e, E::Face(1));
    click(&mut e, E::Cut(1));
    click(&mut e, E::Hair(1));
    click(&mut e, E::Beard(1));
    click(&mut e, E::Skin(4));
    click(&mut e, E::HairColor(5));
    click(&mut e, E::Tunic(4));
    click(&mut e, E::Leather(6));
    let look = e.creator.as_ref().unwrap().draft.look;
    assert!(look.female && look.valid());
    assert_eq!(look.garment, crate::rpg_rules::encounter::Garment::Surcoat);
    assert_eq!(
        [
            look.face,
            look.hair,
            look.beard,
            look.skin,
            look.hair_color,
            look.tunic,
            look.leather
        ],
        [2, 2, 1, 4, 5, 4, 6]
    );
    click(&mut e, E::Save);
    assert!(e.renaming());
    e.key("Enter");
    click(&mut e, E::Remove(8));
    assert_eq!(e.creator.as_ref().unwrap().pages(), 1);
    e.history(false);
    click(&mut e, E::Page(1));
    click(&mut e, E::Reset);
    assert_eq!(
        e.creator.as_ref().unwrap().draft.look,
        creator::BUILTINS[0].1
    );
    click(&mut e, E::Preset(8));
    click(&mut e, E::Equipment(true));
    for &s in Slot::ALL {
        click(&mut e, E::Gear(s, 1));
    }
    let gear = e.creator.as_ref().unwrap().draft.gear;
    click(&mut e, E::Page(-1));
    click(&mut e, E::Preset(4));
    assert_eq!(gear, e.creator.as_ref().unwrap().draft.gear);
    e.history(false);
    assert_eq!(initial, e.encode());
    click(&mut e, E::Apply);
    assert!(e.creator.is_none());
    let r = &e.state.project.rules;
    assert!(r.valid());
    assert_eq!(r.actors[&1].inventory.len(), 4);
    assert_eq!(r.actors[&1].profile.appearance, look);
    assert_eq!(r.catalogs.presets, vec![(r.actors[&1].name.clone(), look)]);
    let saved = e.encode();
    e.history(false);
    assert_eq!(e.encode(), initial);
    e.history(true);
    assert_eq!(e.encode(), saved);
    e.load(&saved).unwrap();
    e.book_cmd(Tab(Actors));
    e.book_cmd(Select(4));
    e.book_cmd(Section(library::Section::Rig));
    let starting = e.state.project.rules.actors[&4].profile.loadout;
    click(&mut e, E::Open);
    click(&mut e, E::Page(1));
    click(&mut e, E::Preset(8));
    click(&mut e, E::Remove(8));
    click(&mut e, E::Apply);
    let r = &e.state.project.rules;
    assert_eq!(r.actors[&4].profile.loadout, starting);
    assert_eq!(r.actors[&4].profile.appearance, look);
    assert_eq!(r.actors[&1].profile.appearance, look);
    assert!(r.catalogs.presets.is_empty());
    e.play();
    e.compose([1152, 740], 1., [0.; 3]);
    assert_eq!(e.canvas.poses.worn.unwrap().look, look);
    assert_eq!(e.playing.as_ref().unwrap().player.equipped, gear);
}

#[test]
fn creator_colors_faces_and_portraits_use_native_inks() {
    let mut e = Editor::new();
    let palette: BTreeSet<_> = trial_art("palette").pixels().map(|p| p.0).collect();
    let mut portraits = BTreeSet::new();
    let mut outfits = BTreeSet::new();
    for (_, look) in creator::BUILTINS {
        let k = direction::Costume {
            look,
            ..Default::default()
        };
        let uv = e
            .canvas
            .poses
            .actor_uv(&e.lib, None, 783, 0, direction::PORTRAIT, Some(k));
        assert_eq!((uv.w, uv.h), (32., 32.));
        assert!(portraits.insert((uv.x as u32, uv.y as u32)));
        for row in 0..8 {
            for f in 0..12 {
                let px = e.lib.dressed(f, row, k);
                assert!(px.pixels().all(|p| p[3] == 0 || palette.contains(&p.0)));
                if f == 0 && row == 1 {
                    assert!(outfits.insert(px.into_raw()));
                }
            }
        }
    }
    for (_, _, raw, _) in e.canvas.poses.uploads() {
        assert!(raw.pixels().all(|p| p[3] == 0 || palette.contains(&p.0)));
    }
    let r = &mut e.state.project.rules;
    let mut bad = creator::BUILTINS[0].1;
    bad.hair = 10;
    r.catalogs.presets.push(("Test".into(), bad));
    assert!(!r.valid());
    r.catalogs.presets.clear();
    r.actors.get_mut(&1).unwrap().profile.appearance.skin = 7;
    assert!(!r.valid());
}

#[test]
#[ignore = "Requires a GPU. Compare the same three props from one fixed camera."]
fn render_prop_modes() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::crypt_fixture();
    e.opened.clear();
    e.selected = None;
    for (x, id) in [(-1, 312), (0, 469), (1, 708), (2, 0)] {
        e.map_mut().cells.get_mut(&[x, -2]).unwrap().object = (id != 0).then_some(id);
    }
    // One step up, so both the end grain and the lid are visible.
    e.map_mut().cells.get_mut(&[1, 0]).unwrap().surface.lift = 1;
    e.camera = Camera {
        x: 0.77,
        y: -0.15,
        yaw: -0.286,
        pitch: -0.398,
        ..Default::default()
    };
    let (w, h) = (1152, 672);
    for (mode, name) in [
        (PropMode::Billboards, "props-billboards"),
        (PropMode::Objects, "props-3d"),
    ] {
        e.lib.props = mode;
        let scene = view::View {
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
        e.canvas.begin([w, h], 1.);
        let area = e.canvas.screen;
        scene.scene(&mut e.canvas, area, None, e.state.project.styles.get(0));
        image::save_buffer(
            format!("target/{name}.png"),
            &read_frame(&mut gpu, &mut e.canvas, w, h),
            w,
            h,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
    e.mode = Mode::Three;
    e.choose(469);
    e.style_action(StyleAction::Open, Rect::default());
    e.style_action(StyleAction::Section(Section::Artwork), Rect::default());
    e.compose([1280, 864], 1., [0.; 3]);
    image::save_buffer(
        "target/props-setting.png",
        &read_frame(&mut gpu, &mut e.canvas, 1280, 864),
        1280,
        864,
        image::ColorType::Rgba8,
    )
    .unwrap();
}

#[test]
fn static_props_preview_compare_apply_undo_and_reload() {
    use StyleAction::*;
    let mut e = Editor::new();
    e.mode = Mode::Three;
    let click = |e: &mut Editor, a| click_action(e, Action::Inspect(a));
    let saved = e.encode();
    assert_eq!(e.state.project.props, PropMode::Objects);
    click(&mut e, Open);
    click(&mut e, Section(super::super::Section::Artwork));
    click(&mut e, Props(PropMode::Billboards));
    assert_eq!(e.lib.props, PropMode::Billboards);
    assert!(saved == e.encode());
    e.style_action(Compare, Rect::default());
    e.compose([1024, 700], 1., [0.; 3]);
    assert_eq!(e.lib.props, PropMode::Objects);
    e.release();
    e.compose([1024, 700], 1., [0.; 3]);
    assert_eq!(e.lib.props, PropMode::Billboards);
    click(&mut e, Cancel);
    assert_eq!(e.lib.props, PropMode::Objects);
    assert!(saved == e.encode());
    click(&mut e, Open);
    click(&mut e, Section(super::super::Section::Artwork));
    click(&mut e, Props(PropMode::Billboards));
    click(&mut e, Apply);
    let data = e.encode();
    assert_ne!(e.state.project.props, PropMode::Objects);
    e.history(false);
    assert_eq!(e.lib.props, PropMode::Objects);
    assert!(saved == e.encode());
    e.history(true);
    assert_eq!(e.lib.props, PropMode::Billboards);
    let mut fresh = Editor::new();
    fresh.load(&data).unwrap();
    fresh.switch_map(1);
    assert_eq!(fresh.lib.props, PropMode::Billboards);
    fresh.play();
    assert_eq!(fresh.state.project.props, PropMode::Billboards);
    fresh.play();
    click(&mut fresh, Open);
    click(&mut fresh, Section(super::super::Section::Artwork));
    click(&mut fresh, Props(PropMode::Objects));
    click(&mut fresh, Apply);
    assert_eq!(fresh.state.project.props, PropMode::Objects);
}

#[test]
fn static_props_keep_world_vertices_when_camera_turns() {
    let mut e = Editor::crypt_fixture();
    for cell in e.map_mut().cells.values_mut() {
        cell.object = None;
    }
    e.mode = Mode::Three;
    for classic in [false, true] {
        e.state.project.classic = classic;
        let mut ids = e.lib.meshes.keys().copied().collect::<Vec<_>>();
        ids.push(25); // foliage keeps its existing sprite
        for id in ids {
            e.map_mut().cells.get_mut(&[0, -2]).unwrap().object = Some(id);
            let vertices = |e: &mut Editor, yaw| {
                e.camera.yaw = yaw;
                e.compose([1024, 704], 1., [0.; 3]);
                e.canvas
                    .vertices
                    .iter()
                    .filter(|v| v.mode == 13)
                    .map(|v| v.color)
                    .collect::<Vec<_>>()
            };
            let front = vertices(&mut e, 0.);
            assert_eq!(front.is_empty(), id == 25, "brush {id}");
            assert!(front == vertices(&mut e, 0.18), "rotating prop {id}");
            if id != 25 {
                for axis in 0..3 {
                    assert!(front.iter().any(|p| (p[axis] - front[0][axis]).abs() > 0.1));
                }
                if e.lib.rotatable_prop(id) {
                    e.map_mut().cells.get_mut(&[0, -2]).unwrap().heading = 6;
                    let turned = vertices(&mut e, 0.);
                    assert_eq!(front.len(), turned.len());
                    for ([x, y, z, _], [tx, ty, tz, _]) in front.iter().copied().zip(turned) {
                        assert!((tx + z + 2.).abs() < 1e-5);
                        assert_eq!(y, ty);
                        assert!((tz + 2. - x).abs() < 1e-5);
                    }
                    e.map_mut().cells.get_mut(&[0, -2]).unwrap().heading = 4;
                }
                e.state.project.props = PropMode::Billboards;
                assert!(vertices(&mut e, 0.).is_empty());
                e.state.project.props = PropMode::Objects;
            }
        }
    }
}

#[test]
fn starter_has_solid_props_lights_and_rocks() {
    let e = Editor::new();
    let mut ids = BTreeSet::new();
    for map in &e.state.project.maps {
        for (_, cells) in map.layers() {
            for id in cells.values().filter_map(|c| c.object) {
                if matches!(e.lib.brush(id).group.as_str(), "Props" | "Lights")
                    || matches!(id, 22 | 42)
                {
                    assert!(
                        e.lib.meshes.contains_key(&id),
                        "missing {}",
                        e.lib.brush(id).name
                    );
                    ids.insert(id);
                }
            }
        }
    }
    assert_eq!(ids.len(), 21);
}

#[test]
#[ignore = "GPU comparison of starter furniture and outdoor props."]
fn render_starter_props() {
    let mut gpu = gpu::Gpu::new(
        gpu::Gpu::adapter(&wgpu::Instance::default(), None).unwrap(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .unwrap();
    let mut e = Editor::new();
    let (w, h) = (1152, 672);
    let mut compare = |e: &mut Editor, name: &str, camera: Camera| {
        for (mode, suffix) in [
            (PropMode::Billboards, "billboards"),
            (PropMode::Objects, "3d"),
        ] {
            e.lib.props = mode;
            let scene = view::View {
                angle: Perspective::FirstPerson,
                zoom: 1.,
                lib: &e.lib,
                rules: &e.state.project.rules,
                map: &e.state.project.maps[e.state.map],
                camera,
                time: 0.32,
                opened: &e.opened,
                preview: None,
            };
            e.canvas.begin([w, h], 1.);
            e.canvas.minute = 1092.;
            let area = e.canvas.screen;
            scene.scene(&mut e.canvas, area, None, e.state.project.styles.get(0));
            image::save_buffer(
                format!("target/{name}-{suffix}.png"),
                &read_frame(&mut gpu, &mut e.canvas, w, h),
                w,
                h,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    };
    let camera = |x, y, yaw, pitch| Camera {
        x,
        y,
        yaw,
        pitch,
        ..Default::default()
    };
    // Put both rock sizes on the bridge approach for the torch close-up.
    for (p, id) in [([-1, 4], 42), ([-1, 3], 22)] {
        e.map_mut().cells.get_mut(&p).unwrap().object = Some(id);
    }
    compare(&mut e, "torch", camera(0.75, 2.31, -2.03, -0.19));
    e.switch_map(4);
    compare(&mut e, "hearth", camera(-1.89, -2.64, 0.506, -0.14));
    e.switch_map(1);
    compare(&mut e, "study", camera(8.10, 0.05, 0.785, -0.21));
    // Group the small objects together for a close-up in a disposable Crypt.
    for (x, z, id) in [(-1, -2, 551), (0, -2, 712), (1, -2, 509), (2, -2, 0)] {
        e.map_mut().cells.get_mut(&[x, z]).unwrap().object = (id != 0).then_some(id);
    }
    e.map_mut().cells.get_mut(&[1, 0]).unwrap().surface.lift = 1;
    compare(&mut e, "treasury", camera(0.77, -0.15, -0.286, -0.398));
    e.camera = camera(8.10, 0.05, 0.785, -0.21);
    e.mode = Mode::Mixed;
    e.center = [10., -2.];
    e.zoom = 3.45;
    e.set_tool(Tool::Select);
    e.select([10, -1]);
    e.compose([1280, 864], 1., [0.; 3]);
    image::save_buffer(
        "target/rotate-prop.png",
        &read_frame(&mut gpu, &mut e.canvas, 1280, 864),
        1280,
        864,
        image::ColorType::Rgba8,
    )
    .unwrap();
}

#[test]
fn quarter_turns_are_per_prop_and_survive_move_undo_and_reload() {
    let mut e = Editor::crypt_fixture();
    let p = [2, -2]; // chest with a behavior
    e.mode = Mode::Plan;
    e.set_tool(Tool::Select);
    e.select(p);
    let turn = |d| Action::Direction(direction::Edit::Face(d));
    let original = e.cells()[&p];
    let other = e.cells()[&[8, -4]];
    for facing in [6, 0, 2, 4] {
        click_action(&mut e, turn(2));
        assert_eq!(
            e.cells()[&p],
            Cell {
                heading: facing,
                ..original
            }
        );
        assert_eq!(e.cells()[&[8, -4]], other);
    }
    e.mode = Mode::Mixed;
    click_action(&mut e, turn(-2));
    assert_eq!(e.cells()[&p].heading, 2);
    e.history(false);
    assert_eq!(e.cells()[&p], original);
    e.history(true);
    let q = [1, -2];
    e.move_object(p, q);
    e.commit();
    assert_eq!(e.cells()[&p].heading, 4);
    assert_eq!(e.cells()[&q].heading, 2);
    let mut loaded = Editor::new();
    loaded.load(&e.encode()).unwrap();
    loaded.switch_map(1);
    assert_eq!(loaded.cells()[&q].heading, 2);
    loaded.set_tool(Tool::Select);
    loaded.select(q);
    loaded.state.project.props = PropMode::Billboards;
    loaded.compose([1152, 740], 1., [0.; 3]);
    assert!(!loaded.hits.iter().any(|h| h.action == turn(2)));
}
