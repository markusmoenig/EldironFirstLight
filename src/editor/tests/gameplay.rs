use super::*;
use crate::rpg_rules::{
    behavior::{Output, OutputPort, Wire},
    encounter::*,
};

fn event(watch: Settings, step: Step) -> EventGraph {
    EventGraph {
        settings: BTreeMap::from([(0, watch)]),
        nodes: BTreeMap::from([(1, step)]),
        wires: vec![Wire {
            from: OutputPort {
                node: 0,
                output: Output::Next,
            },
            to: 1,
        }],
        ..Default::default()
    }
}
fn op(kind: Kind, key: &str, value: i32) -> Step {
    Step::Op(Operation {
        kind,
        key: key.into(),
        value,
        extra: 0,
    })
}
pub(super) fn keeper_shop(e: &mut Editor, items: &[u32]) {
    let trade = e.state.project.rules.behaviors.get_mut(&4).unwrap();
    let graph = trade.events.get_mut(&Trigger::Interact).unwrap();
    let mut previous = 2;
    for (j, item) in items.iter().enumerate() {
        let node = 4 + j as u32;
        graph.nodes.insert(node, op(Kind::Shop, "", *item as i32));
        graph.wires.push(Wire {
            from: OutputPort {
                node: previous,
                output: Output::Next,
            },
            to: node,
        });
        previous = node;
    }
}

pub(super) fn keeper_talk(e: &mut Editor, text: &str) {
    e.state
        .project
        .rules
        .behaviors
        .get_mut(&4)
        .unwrap()
        .events
        .insert(
            Trigger::Talk,
            event(Settings::default(), Step::Say(text.into())),
        );
}

#[test]
fn keeper_short_line_is_nonblocking_and_a_purchase_is_not_speech() {
    use adventure::Cmd as A;
    let mut e = Editor::new();
    keeper_talk(&mut e, "Innkeeper — that used to be my father.");
    face_keeper(&mut e);
    e.play_cmd(A::Close);
    e.play_cmd(A::Event(Trigger::Talk));
    let n = &e.notice.as_ref().unwrap().1;
    assert_eq!(n.speaker, Some(3));
    assert_eq!(n.text, "Innkeeper — that used to be my father.");
    assert!(!e.playing.as_ref().unwrap().modal());
    e.compose([1152, 740], 1., [0.; 3]);
    e.key("f");
    assert!(e.notice.is_none());
    click_action(&mut e, Action::Game(A::Answer(true)));
    assert_eq!(
        e.playing
            .as_ref()
            .unwrap()
            .adventure
            .speaker(&e.state.project.rules),
        Some(3)
    );
    click_action(&mut e, Action::Game(A::Answer(true)));
    assert_eq!(e.playing.as_ref().unwrap().player.inventory[&6], 1);
    assert!(e.notice.as_ref().unwrap().1.speaker.is_none());
}

#[test]
fn keeper_portrait_stays_with_dialogue_until_the_last_page() {
    use adventure::Cmd as A;
    let mut e = Editor::new();
    let long = "There is a passage under the stairs. ".repeat(14);
    keeper_talk(&mut e, &long);
    face_keeper(&mut e);
    e.play_cmd(A::Close);
    e.play_cmd(A::Event(Trigger::Talk));
    let a = &e.playing.as_ref().unwrap().adventure;
    assert!(a.lines.len() > 1);
    assert!(
        a.lines
            .iter()
            .all(|l| l.speaker == Some(3) && !l.text.starts_with("Innkeeper"))
    );
    assert_eq!(a.lines.front().unwrap().text.lines().count(), 7);
    #[cfg(feature = "desktop")]
    {
        let checkpoint = e.checkpoint_bytes().unwrap();
        e.restore_checkpoint(&checkpoint).unwrap();
    }
    e.camera.yaw += std::f32::consts::PI;
    while !e.playing.as_ref().unwrap().adventure.lines.is_empty() {
        assert_eq!(
            e.playing
                .as_ref()
                .unwrap()
                .adventure
                .speaker(&e.state.project.rules),
            Some(3)
        );
        click_action(&mut e, Action::Game(A::Continue));
    }
    assert_eq!(
        e.playing
            .as_ref()
            .unwrap()
            .adventure
            .speaker(&e.state.project.rules),
        None
    );
}

#[test]
fn keeper_shop_shows_same_seller_on_each_page_and_buys_once() {
    use adventure::Cmd as A;
    let mut e = Editor::new();
    keeper_shop(&mut e, &[1, 2, 3, 4, 5, 7, 8, 9]);
    face_keeper(&mut e);
    let seller = |e: &Editor| {
        e.playing
            .as_ref()
            .unwrap()
            .adventure
            .speaker(&e.state.project.rules)
    };
    assert_eq!(seller(&e), Some(3));
    assert_eq!(
        e.lib.costume(&e.state.project.rules, 3, None).unwrap().look,
        creator::BUILTINS[7].1
    );
    click_action(&mut e, Action::Game(A::Answer(true)));
    assert_eq!(seller(&e), Some(3));
    click_action(&mut e, Action::Game(A::Page(1)));
    assert_eq!(seller(&e), Some(3));
    click_action(&mut e, Action::Game(A::Buy(9)));
    assert_eq!(seller(&e), None);
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!((p.gold, p.inventory[&9]), (10, 1));
    assert!(e.notice.as_ref().unwrap().1.speaker.is_none());
}

pub(super) fn watchers(e: &mut Editor) {
    let b = e.state.project.rules.behaviors.get_mut(&3).unwrap();
    b.events.insert(
        Trigger::Change,
        event(
            Settings {
                key: Key::Health,
                edge: Edge::Falls,
                threshold: 15,
                ..Default::default()
            },
            op(Kind::Set, "Wounded", 1),
        ),
    );
    b.events.insert(
        Trigger::Watch(1),
        event(
            Settings {
                key: Key::Flag,
                name: "Wounded".into(),
                edge: Edge::Becomes,
                threshold: 1,
                ..Default::default()
            },
            Step::Say("Warning {previous} to {current}".into()),
        ),
    );
}
#[test]
fn change_edges_chain_once_and_rename_survives_loading() {
    let mut e = Editor::crypt_fixture();
    watchers(&mut e);
    assert!(e.state.project.rules.rename_flag("Wounded", "Injured"));
    let bytes = e.encode();
    e.load(&bytes).unwrap();
    e.switch_map(1);
    e.play();
    assert!(e.playing.as_ref().unwrap().player.flags.is_empty());
    e.playing.as_mut().unwrap().player.hp = 14;
    e.process_events();
    assert!(e.playing.as_ref().unwrap().player.flags.contains("Injured"));
    assert_eq!(e.notice.as_ref().unwrap().1.speaker, Some(2));
    assert_eq!(e.notice.as_ref().unwrap().1.text, "Warning 0 to 1");
    e.notice = None;
    e.playing.as_mut().unwrap().player.hp = 12;
    e.process_events();
    assert!(e.notice.is_none());
}
#[test]
fn tile_and_ground_events_are_independent_and_ordered() {
    let mut e = Editor::crypt_fixture();
    let p = [0, 0];
    for (id, key) in [(10, "A"), (11, "B")] {
        e.state.project.rules.behaviors.insert(
            id,
            Behavior {
                owner: None,
                speaker: None,
                prompt: key.into(),
                events: BTreeMap::from([(
                    Trigger::Enter,
                    event(Settings::default(), op(Kind::Set, key, 1)),
                )]),
            },
        );
    }
    let cell = e.cells_mut().get_mut(&p).unwrap();
    cell.tile = Some(Binding {
        behavior: 10,
        placement: 100,
    });
    cell.ground = Some(Binding {
        behavior: 11,
        placement: 101,
    });
    e.state.project.next_placement = 102;
    let bytes = e.encode();
    e.load(&bytes).unwrap();
    e.switch_map(1);
    e.play();
    e.camera.x = 0.;
    e.camera.y = 0.;
    e.world_step();
    assert_eq!(
        e.playing.as_ref().unwrap().player.flags,
        BTreeSet::from(["A".into(), "B".into()])
    );
}
#[test]
fn routing_detours_around_a_wall() {
    let mut e = Editor::crypt_fixture();
    let floor = e.cells()[&[0, 0]];
    for x in -1..=1 {
        for z in -2..=0 {
            e.cells_mut().insert([x, z], floor);
        }
    }
    e.cells_mut().get_mut(&[0, -1]).unwrap().wall = Some(1);
    let q = e.next_step([0, -2], [0, 0], [-1, -2]).unwrap();
    assert_eq!(q, [1, -2]);
}
#[test]
fn preview_live_edit_and_stop_are_isolated() {
    use graph::Command as G;
    let mut e = Editor::crypt_fixture();
    let before = e.encode();
    e.select([6, 0]);
    e.graph_command(G::Open(Interact, 0));
    for (force, last) in [(true, 2), (false, 3)] {
        e.graph_command(G::Preview(Some(force)));
        assert_eq!(e.graph.as_ref().unwrap().trace, [0, 1, last]);
    }
    e.graph_command(G::Cancel);
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -6],
        facing: 0,
    }
    .camera();
    e.play_cmd(adventure::Cmd::Inspect(Interact));
    assert_eq!(e.graph.as_ref().unwrap().live, Some([0, -7]));
    e.graph_command(G::Fork);
    e.graph_command(G::Apply);
    assert_ne!(e.target().unwrap().1.behavior, 3);
    assert_eq!(before, e.encode());
    e.play();
    assert_eq!(before, e.encode());
}
#[test]
fn torch_instances_recipe_recovery_and_expiry() {
    let mut r = encounter::starter_rules();
    r.items.get_mut(&6).unwrap().goods.recipe = BTreeMap::from([(1, 1), (8, 2)]);
    let mut p = r.spawn().unwrap();
    p.inventory.insert(1, 1);
    let start = p.clone();
    assert!(p.craft(&r, 6).is_err());
    assert_eq!(p, start);
    p.inventory.insert(8, 2);
    p.craft(&r, 6).unwrap();
    assert_eq!(p.inventory, BTreeMap::from([(6, 1)]));
    p.inventory.insert(6, 2);
    p.light_item(6, &r.items[&6]).unwrap();
    p.tick_items();
    let (fuel, lit) = p.drop_item(6).unwrap();
    assert_eq!((fuel, lit), (79, true));
    p.light_item(6, &r.items[&6]).unwrap();
    assert_eq!(p.burning, 80);
    p.recover(6, &r.items[&6], fuel, lit).unwrap();
    for _ in 0..80 {
        p.tick_items();
    }
    p.light_item(6, &r.items[&6]).unwrap();
    assert_eq!(p.burning, 79);
}
#[test]
fn no_target_no_mana_and_favorites_only_consume_assigned_slots() {
    let mut e = Editor::crypt_fixture();
    e.play();
    let s = e.playing.as_mut().unwrap();
    s.player.spells.insert(2);
    s.player.favorites.push(2);
    let start = s.player.clone();
    assert!(!e.play_key("2"));
    assert!(e.play_key("1"));
    assert_eq!(e.playing.as_ref().unwrap().player, start);
    e.camera = Arrival {
        level: 0,
        point: [0, -6],
        facing: 0,
    }
    .camera();
    assert!(e.play_key("1"));
    assert_eq!(e.playing.as_ref().unwrap().player.mp, start.mp - 3);
}
#[test]
fn dispel_restores_underlying_light() {
    let mut e = Editor::crypt_fixture();
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, 1],
        facing: 0,
    }
    .camera();
    let p = e.front();
    let light = Light::default();
    e.cells_mut().get_mut(&p).unwrap().light = Some(light);
    for effect in [Magic::Fire, Magic::Dispel] {
        let id = *e
            .state
            .project
            .rules
            .spells
            .iter()
            .find(|(_, v)| v.effect == effect)
            .unwrap()
            .0;
        e.magic_effect(id, p);
        assert_eq!(
            e.cells()[&p].field,
            (effect == Magic::Fire).then_some(effect)
        );
    }
    assert_eq!(e.cells()[&p].light, Some(light));
}
#[cfg(feature = "desktop")]
#[test]
fn checkpoint_restores_world_player_clock_and_rejects_bad_data_atomically() {
    let mut e = Editor::crypt_fixture();
    let before = e.encode();
    e.play();
    let s = e.playing.as_mut().unwrap();
    s.player.flags.insert("Spoken".into());
    s.player.inventory.insert(6, 1);
    s.clock.minute = 888;
    s.clock.ms_per_minute = 0;
    s.fixtures.claimed.insert(2);
    s.adventure.steps = 100;
    e.camera = Arrival {
        level: 0,
        point: [0, 1],
        facing: 0,
    }
    .camera();
    e.play_cmd(adventure::Cmd::Use(6));
    e.drop_item(6);
    e.opened.insert((0, [6, 0]));
    let bytes = e.checkpoint_bytes().unwrap();
    e.play();
    e.play();
    let mut corrupt: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    corrupt["map"] = serde_json::json!(456);
    assert!(
        e.restore_checkpoint(&serde_json::to_vec(&corrupt).unwrap())
            .is_err()
    );
    assert!(e.playing.as_ref().unwrap().player.flags.is_empty());
    e.restore_checkpoint(&bytes).unwrap();
    let s = e.playing.as_ref().unwrap();
    assert!(s.player.flags.contains("Spoken"));
    assert!(s.fixtures.claimed.contains(&2));
    assert_eq!(s.clock.minute, 888);
    assert_eq!(s.adventure.steps, 100);
    assert!(e.opened.contains(&(0, [6, 0])));
    assert!(e.cells()[&e.front()].loose.unwrap().lit);
    e.play();
    assert_eq!(e.encode(), before);
}

#[test]
fn crop_plot_consumes_one_seed_and_station_enforces_batch_cost() {
    let mut e = Editor::crypt_fixture();
    let p = [0, 0];
    let r = &mut e.state.project.rules;
    r.items.get_mut(&4).unwrap().goods.harvest = 2;
    let recipe = &mut r.items.get_mut(&5).unwrap().goods;
    recipe.recipe.insert(4, 2);
    recipe.station = Station::Alchemy;
    recipe.yield_count = 3;
    let f = &mut e.cells_mut().get_mut(&p).unwrap().fixture;
    f.kind = setup::Type::Plot;
    f.seed = 8;
    f.key = 4;
    f.amount = 2;
    f.return_seed = true;
    let data = e.encode();
    e.load(&data).unwrap();
    e.switch_map(1);
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, 1],
        facing: 0,
    }
    .camera();
    e.playing.as_mut().unwrap().player.inventory.insert(8, 1);
    e.interact();
    e.interact();
    assert!(e.playing.as_ref().unwrap().player.inventory.is_empty());
    e.world_step();
    e.world_step();
    assert!(e.cells()[&p].fixture.active);
    e.interact();
    assert_eq!(
        e.playing.as_ref().unwrap().player.inventory,
        BTreeMap::from([(4, 2), (8, 1)])
    );
    e.play_cmd(adventure::Cmd::Craft(5));
    assert!(
        !e.playing
            .as_ref()
            .unwrap()
            .player
            .inventory
            .contains_key(&5)
    );
    let f = &mut e.cells_mut().get_mut(&p).unwrap().fixture;
    f.kind = setup::Type::Station;
    f.station = Station::Alchemy;
    e.play_cmd(adventure::Cmd::Craft(5));
    assert_eq!(
        e.playing.as_ref().unwrap().player.inventory,
        BTreeMap::from([(5, 3), (8, 1)])
    );
    e.play();
    assert_eq!(e.encode(), data);
}
#[test]
fn play_graph_can_edit_a_line_without_adding_authoring_history() {
    let mut e = Editor::crypt_fixture();
    let original = e.encode();
    let undo = e.undo.len();
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -6],
        facing: 0,
    }
    .camera();
    e.play_cmd(adventure::Cmd::Inspect(Trigger::Look));
    e.graph_command(graph::Command::Node(1));
    e.release();
    e.edit_rule(encounter::Field::Dialogue(3, Trigger::Look, 1), 0);
    e.key("Still guarding the gate.");
    e.key("Enter");
    e.graph_command(graph::Command::Apply);
    e.play_cmd(adventure::Cmd::Event(Trigger::Look));
    assert!(
        e.notice
            .as_ref()
            .unwrap()
            .1
            .text
            .contains("Still guarding the gate.")
    );
    e.play();
    assert_eq!(e.encode(), original);
    assert_eq!(e.undo.len(), undo);
}
#[test]
fn diamond_ports_and_branch_layout_follow_their_parent() {
    use graph::Command as G;
    let mut e = Editor::crypt_fixture();
    e.select([6, 0]);
    e.compose([1200, 810], 1., [0.; 3]);
    e.graph_command(G::Open(Interact, 0));
    e.graph_command(G::Node(3));
    e.graph_command(G::Add(graph::Kind::Say));
    e.graph_command(G::Arrange);
    let graph = e.graph.as_ref().unwrap();
    let r = graph.card(1);
    assert_eq!(graph.card(3).cy(), graph.card(4).cy());
    assert!(graph.card(2).cy() < r.cy());
    for o in [Output::Yes, Output::No] {
        let [x, y] = graph.port(OutputPort { node: 1, output: o });
        assert!(
            x < r.right()
                && ((x - r.cx()).abs() / r.w + (y - r.cy()).abs() / r.h - 0.5).abs() < 0.02
        );
    }
}
#[test]
fn separate_change_graphs_are_reachable_in_the_inspector() {
    let mut e = Editor::crypt_fixture();
    e.select([0, -7]);
    for _ in 0..2 {
        e.event_command(events::Command::Add(Trigger::Change));
    }
    assert_eq!(e.events.expanded, Some(Trigger::Watch(1)));
    e.graph_command(graph::Command::Open(Trigger::Watch(1), 0));
    assert!(e.graph.as_ref().unwrap().options);
    e.graph_command(graph::Command::Set(graph::Setting::Edge, 3));
    e.graph_command(graph::Command::Apply);
    let graphs = &e.state.project.rules.behaviors[&3].events;
    assert_eq!(graphs[&Trigger::Change].settings[&0].edge, Edge::Changes);
    assert_eq!(graphs[&Trigger::Watch(1)].settings[&0].edge, Edge::Falls);
}
#[test]
fn a_single_field_does_not_damage_through_a_wall() {
    let mut e = Editor::crypt_fixture();
    let original = e.cells()[&[0, -7]];
    let mut other = original;
    other.binding = Some(Binding {
        behavior: 3,
        placement: 150,
    });
    e.cells_mut().insert([2, -7], other);
    let mut middle = e.cells()[&[0, 0]];
    middle.wall = Some(WALL);
    e.cells_mut().insert([1, -7], middle);
    e.play();
    e.magic_effect(100, [0, -7]);
    assert!(!e.playing.as_ref().unwrap().fixtures.hp.contains_key(&150));
    e.cells_mut().get_mut(&[1, -7]).unwrap().wall = None;
    e.magic_effect(100, [0, -7]);
    assert_eq!(e.playing.as_ref().unwrap().fixtures.hp[&150], 11);
}

#[test]
fn clipboard_copies_one_event_and_paste_is_undoable() {
    use graph::Command as G;
    let mut e = Editor::crypt_fixture();
    e.select([0, -7]);
    e.graph_command(G::Open(Trigger::Look, 0));
    let source = e.graph.as_ref().unwrap().event().clone();
    e.shortcut('c', false);
    e.graph_command(G::Cancel);
    e.graph_command(G::Open(Trigger::Interact, 0));
    let original = e.graph.as_ref().unwrap().event().clone();
    assert_ne!(original, source);
    e.shortcut('v', false);
    assert_eq!(e.graph.as_ref().unwrap().event(), &source);
    e.graph_command(G::Undo);
    assert_eq!(e.graph.as_ref().unwrap().event(), &original);
}
#[test]
fn grouped_loot_and_local_crafting_are_atomic() {
    let mut r = encounter::starter_rules();
    assert_eq!(
        (r.items.len(), r.spells.len(), r.actors.len()),
        (70, 52, 11)
    );
    assert_eq!(
        r.items
            .values()
            .filter(|i| !i.goods.recipe.is_empty())
            .count(),
        16
    );
    let profile = &mut r.actors.get_mut(&2).unwrap().profile;
    profile.loot = 26;
    profile.amount = [1, 1];
    profile.gold = 3;
    let mut w = Fixtures::default();
    w.groups = BTreeMap::from([(12, 12), (13, 12)]);
    let mut p = r.spawn().unwrap();
    let gold = p.gold;
    for placement in [12, 13] {
        r.strike(
            Binding {
                placement,
                behavior: 3,
            },
            &mut w,
            &mut p,
            Some(100),
            0,
        )
        .unwrap();
        assert_eq!(p.inventory.contains_key(&26), placement == 13);
        assert_eq!(p.gold, gold + if placement == 13 { 3 } else { 0 });
    }
    r.items.get_mut(&37).unwrap().goods.local = true;
    p.inventory.insert(31, 2);
    p.craft_at(&r, 32, Station::Mill).unwrap();
    let old = p.clone();
    assert!(p.craft_at(&r, 37, Station::Stove).is_err());
    assert_eq!(p, old);
    p.craft_here(&r, 37, Station::Stove, 37).unwrap();
    assert_eq!(p.inventory[&37], 1);
}
#[test]
fn a_recruit_can_heal_and_orders_survive() {
    let mut e = Editor::crypt_fixture();
    let cell = e.cells_mut().get_mut(&[0, -7]).unwrap();
    cell.binding.as_mut().unwrap().behavior = 5;
    cell.object = Some(744);
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -6],
        facing: 0,
    }
    .camera();
    e.play_cmd(adventure::Cmd::Event(Trigger::Talk));
    e.play_cmd(adventure::Cmd::Answer(true));
    let p = &mut e.playing.as_mut().unwrap().player;
    assert!(p.party.contains(&4));
    assert_eq!(p.companions[&4].position.unwrap().2, [0, -7]);
    p.hp = 10;
    let mp = p.mp;
    e.cast_party(1, 4, 0, None, false).unwrap();
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!((p.hp, p.mp, p.companions[&4].mp), (18, mp, 4));
    e.play_cmd(adventure::Cmd::OrderAlly(4));
    e.advance_companions();
    #[cfg(feature = "desktop")]
    {
        let bytes = e.checkpoint_bytes().unwrap();
        e.restore_checkpoint(&bytes).unwrap();
    }
    assert_eq!(
        e.playing.as_ref().unwrap().player.companions[&4].order,
        Order::Guard
    );
}
#[test]
fn spell_aim_does_not_pay_until_confirmed_and_rechecks_target() {
    use adventure::Cmd::*;
    let mut e = Editor::crypt_fixture();
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -4],
        facing: 0,
    }
    .camera();
    let p = &mut e.playing.as_mut().unwrap().player;
    p.spells.insert(100);
    let original = p.clone();
    e.play_cmd(Aim(100));
    assert!(e.playing.as_ref().unwrap().adventure.aim.is_some());
    e.play_cmd(Close);
    assert_eq!(e.playing.as_ref().unwrap().player, original);
    e.play_cmd(Aim(100));
    e.cells_mut().get_mut(&[0, -5]).unwrap().wall = Some(WALL);
    e.play_cmd(Confirm);
    assert_eq!(e.playing.as_ref().unwrap().player, original);
    e.cells_mut().get_mut(&[0, -5]).unwrap().wall = None;
    e.play_cmd(Aim(100));
    e.play_cmd(Confirm);
    assert_eq!(e.playing.as_ref().unwrap().player.mp, original.mp - 5);
}
#[test]
fn independent_icons_and_variants_round_trip() {
    let mut e = Editor::crypt_fixture();
    e.book_cmd(library::Cmd::Tab(library::Tab::Spells));
    let before = e.copy();
    let image = RgbaImage::from_pixel(16, 16, image::Rgba([7, 19, 26, 255]));
    e.paste(image.clone());
    assert_eq!(image, e.copy());
    e.history(false);
    assert_eq!(e.copy(), before);
    e.history(true);
    assert_eq!(e.copy(), image);
    e.book_cmd(library::Cmd::Close);
    e.select([0, -7]);
    e.placement_variant();
    let actor = e.book.unwrap().id;
    assert_ne!(actor, 2);
    let original = e.state.project.rules.actors[&2].attributes;
    e.book_cmd(library::Cmd::Adjust(library::Prop::Stat(0), 1));
    assert_eq!(original, e.state.project.rules.actors[&2].attributes);
    let data = e.encode();
    e.load(&data).unwrap();
    assert_eq!(
        e.state.project.rules.actors[&actor].attributes[0],
        original[0] + 1
    );
}
#[test]
fn variable_rename_and_queued_lines_preserve_order() {
    let mut e = Editor::crypt_fixture();
    let r = &mut e.state.project.rules;
    let mut g = event(Settings::default(), op(Kind::Modify, "hits", 1));
    for (id, line) in [(2, "One"), (3, "Two")] {
        g.nodes.insert(id, Step::Say(line.into()));
        g.wires.push(Wire {
            from: OutputPort {
                node: id - 1,
                output: Output::Next,
            },
            to: id,
        });
    }
    r.behaviors
        .get_mut(&3)
        .unwrap()
        .events
        .insert(Trigger::Talk, g);
    assert!(r.rename_symbol(true, "hits", "score"));
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -6],
        facing: 0,
    }
    .camera();
    e.play_cmd(adventure::Cmd::Event(Trigger::Talk));
    let a = &e.playing.as_ref().unwrap();
    assert_eq!(a.player.properties["score"], 1);
    assert_eq!(a.adventure.lines.len(), 2);
    assert!(a.adventure.lines.front().unwrap().text == "One");
    e.play_cmd(adventure::Cmd::Continue);
    assert!(
        e.playing
            .as_ref()
            .unwrap()
            .adventure
            .lines
            .front()
            .unwrap()
            .text
            == "Two"
    );
}
#[test]
fn stacked_visuals_persist_and_clear_by_scope() {
    let mut e = Editor::crypt_fixture();
    e.play();
    let p = [0, -7];
    let b = e.cells()[&p].binding;
    for area in [FxArea::Map, FxArea::Tile] {
        e.apply_report(
            p,
            b,
            Report {
                effects: vec![Effect::Visual(
                    Settings {
                        area,
                        grade: Some(2),
                        ..Default::default()
                    },
                    0,
                )],
                ..Default::default()
            },
        );
    }
    #[cfg(feature = "desktop")]
    {
        let bytes = e.checkpoint_bytes().unwrap();
        e.restore_checkpoint(&bytes).unwrap();
    }
    assert_eq!(e.playing.as_ref().unwrap().adventure.visuals.len(), 2);
    e.apply_report(
        p,
        b,
        Report {
            effects: vec![Effect::ClearVisual(Settings {
                area: FxArea::Map,
                ..Default::default()
            })],
            ..Default::default()
        },
    );
    assert_eq!(e.playing.as_ref().unwrap().adventure.visuals.len(), 1);
}

#[test]
fn room_scripts_edit_a_distant_actor_without_turning() {
    use adventure::Cmd::*;
    let mut e = Editor::crypt_fixture();
    e.play();
    let eye = e.camera.point();
    e.play_cmd(Live);
    click_action(&mut e, Action::Game(InspectAt([0, -7], Trigger::Look)));
    let g = e.graph.as_ref().unwrap();
    assert_eq!(g.live, Some([0, -7]));
    assert_eq!(e.camera.point(), eye);
    assert_eq!(g.placement, e.cells()[&[0, -7]].binding.unwrap().placement);
}
#[test]
fn time_based_harvest_uses_rest_and_keeps_minimum() {
    let mut e = Editor::crypt_fixture();
    let p = [0, 0];
    let bed = [1, 0];
    e.cells_mut().get_mut(&p).unwrap().fixture = setup::Fixture {
        kind: setup::Type::Harvest,
        key: 35,
        amount: 2,
        max_yield: 4,
        ..Default::default()
    };
    e.cells_mut().get_mut(&bed).unwrap().fixture = setup::Fixture {
        kind: setup::Type::Bed,
        hours: 12,
        ..Default::default()
    };
    e.play();
    e.fixture_action(p, false, false);
    let n = e.playing.as_ref().unwrap().player.inventory[&35];
    assert!((2..=4).contains(&n));
    e.fixture_action(bed, false, false);
    e.fixture_action(p, false, false);
    assert_eq!(e.playing.as_ref().unwrap().player.inventory[&35], n);
    e.fixture_action(bed, false, false);
    e.fixture_action(p, false, false);
    assert!(e.playing.as_ref().unwrap().player.inventory[&35] >= n + 2);
}
#[test]
fn dispel_removes_only_the_aimed_cell_and_unlock_respects_a_seal() {
    let mut e = Editor::crypt_fixture();
    e.play();
    let find = |m| {
        *e.state
            .project
            .rules
            .spells
            .iter()
            .find(|(_, s)| s.effect == m)
            .unwrap()
            .0
    };
    let fire = find(Magic::Energy);
    let dispel = find(Magic::Dispel);
    let unseal = find(Magic::Unseal);
    for p in [[0, 0], [0, -2]] {
        e.magic_effect(fire, p);
    }
    e.magic_effect(dispel, [0, 0]);
    assert_eq!(e.cells()[&[0, 0]].field, None);
    assert_eq!(e.cells()[&[0, -2]].field, Some(Magic::Energy));
    let door = [6, 0];
    e.cells_mut().get_mut(&door).unwrap().fixture.sealed = true;
    assert!(!e.valid_spell_target(5, door));
    e.magic_effect(unseal, door);
    assert!(e.valid_spell_target(5, door));
}
#[test]
fn construction_protects_scripted_tiles_above_flights() {
    let mut e = Editor::new();
    e.new_blank_project();
    e.map_mut().room(-3, -5, 3, 3);
    e.state.project.rules.behaviors.insert(
        10,
        Behavior {
            owner: None,
            speaker: None,
            prompt: "Secret".into(),
            events: BTreeMap::from([(
                Trigger::Enter,
                event(Settings::default(), op(Kind::Set, "secret", 1)),
            )]),
        },
    );
    let q = [0, -1];
    e.map_mut().layer_mut(1).entry(q).or_default().tile = Some(Binding {
        behavior: 10,
        placement: 100,
    });
    e.state.project.next_placement = 101;
    e.load(&e.encode()).unwrap();
    let original = e.encode();
    e.direction = 0;
    e.build_region(Build::Stairs, [0, 0], [0, 0]);
    e.commit();
    assert_eq!(e.encode(), original);
    e.load(&e.encode()).unwrap();
    e.load(&original).unwrap();
    e.camera.level = 1;
    e.build_region(Build::Opening, q, q);
    e.commit();
    assert_eq!(e.encode(), original);
    e.load(&e.encode()).unwrap();
}
