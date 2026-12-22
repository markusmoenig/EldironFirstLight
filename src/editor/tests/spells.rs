use super::*;
use crate::rpg_rules::{
    behavior::{
        Output::{self, *},
        OutputPort, Wire,
    },
    encounter::{Binding, Context, Kind, Operation, Step, Trigger},
    magic::{Aim, Preset, SpellEffect as Fx},
};
use graph::{Command as G, Kind as K};
use library::{Cmd as B, Tab};
use scripts::{
    Action as Card,
    Owner::{Cast, Use},
    Script,
};
fn wire(node: u32, output: Output, to: u32) -> Wire {
    Wire {
        from: OutputPort { node, output },
        to,
    }
}
fn branch() -> Script {
    let mut s = Script::one(Aim::Party, Card::Heal(4));
    s.event.nodes.insert(2, Step::HasItem { item: 8 });
    s.actions.insert(3, Card::Cancel);
    s.event.wires = vec![wire(0, Next, 2), wire(2, Yes, 1), wire(2, No, 3)];
    s
}

#[test]
fn builtins_are_editable_and_preserve_first_light_art() {
    let mut e = Editor::new();
    let project = &e.state.project;
    assert_eq!(project.rules.spells.len(), 52);
    for (&id, spell) in &project.rules.spells {
        let s = project.script(Cast(id));
        s.validate(Cast(id), &project.rules).unwrap();
        assert_eq!(s.event.nodes.len() + s.actions.len(), 1, "{}", spell.name);
        assert_eq!(spell.icon, art::SPELLS + id);
    }
    assert_eq!(graph::Graph::presets().count(), 52);
    for preset in graph::Graph::presets() {
        let s = Script::preset(preset.effect(), &project.rules);
        s.validate(Cast(1), &project.rules).unwrap();
    }
    let original = project.rules.spells[&100].clone();
    e.book_cmd(B::Tab(Tab::Spells));
    e.book_cmd(B::Select(100));
    e.graph_command(G::Activation);
    assert_eq!(
        e.graph.as_ref().unwrap().action(1),
        Some(Card::Magic(Fx::Strike {
            damage: 7,
            radius: 2
        }))
    );
    e.graph_command(G::Node(1));
    e.commit_rule_text(encounter::Field::Parameter(1, 2), "4");
    e.graph_command(G::Apply);
    e.book_cmd(B::Copy);
    let copy = e.book.unwrap().id;
    assert_ne!(copy, 100);
    e.graph_command(G::Activation);
    e.graph_command(G::Node(1));
    e.graph_command(G::Parameter(0, 2));
    e.graph_command(G::Apply);
    let bytes = e.encode();
    e.load(&bytes).unwrap();
    let p = &e.state.project;
    assert_eq!(p.rules.spells[&100], original);
    for (id, damage) in [(100, 7), (copy, 9)] {
        assert_eq!(
            p.script(Cast(id)).actions[&1],
            Card::Magic(Fx::Strike { damage, radius: 4 })
        );
    }
}

#[test]
fn new_spell_graph_branches_rechecks_cost_and_undoes_late_cancel() {
    let mut e = Editor::crypt_fixture();
    e.book_cmd(B::Tab(Tab::Spells));
    e.book_cmd(B::New);
    let id = e.book.unwrap().id;
    e.graph_command(G::Activation);
    assert_eq!(e.graph.as_ref().unwrap().ids().count(), 0);
    e.graph_command(G::Aim);
    e.graph_command(G::Add(K::Check));
    e.graph_command(G::Port(OutputPort {
        node: 1,
        output: Yes,
    }));
    e.graph_command(G::Add(K::Action(Card::Heal(8))));
    e.graph_command(G::Port(OutputPort {
        node: 1,
        output: No,
    }));
    e.graph_command(G::Add(K::Action(Card::Cancel)));
    e.graph_command(G::Apply);
    assert!(e.graph.is_none());
    let s = e.state.project.script(Cast(id));
    assert_eq!(s.aim, Aim::Party);
    e.play();
    let here = e.camera.point();
    let p = &mut e.playing.as_mut().unwrap().player;
    p.spells.insert(id);
    p.hp = 2;
    let initial = p.clone();
    assert_eq!(
        e.run_activation(Cast(id), 0, 0, here).unwrap_err(),
        "Cancelled"
    );
    assert_eq!(e.playing.as_ref().unwrap().player, initial);
    e.playing.as_mut().unwrap().player.inventory.insert(1, 1);
    e.run_activation(Cast(id), 0, 0, here).unwrap();
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!((p.hp, p.mp), (10, initial.mp - 1));
    let mut script = branch();
    script.event.nodes.insert(4, Step::TakeItem { item: 8 });
    script.event.wires.push(wire(1, Next, 4));
    e.state.project.scripts.spells.insert(id, script);
    e.state
        .project
        .rules
        .spells
        .get_mut(&id)
        .unwrap()
        .reagents
        .insert(8, 1);
    let p = &mut e.playing.as_mut().unwrap().player;
    p.inventory.insert(8, 1);
    let before = p.clone();
    assert_eq!(
        e.run_activation(Cast(id), 0, 0, here).unwrap_err(),
        "Missing reagents"
    );
    assert_eq!(e.playing.as_ref().unwrap().player, before);
}

#[test]
fn on_use_builtin_and_custom_consumables_pay_once_or_restore_everything() {
    let mut e = Editor::crypt_fixture();
    e.play();
    let q = e.camera.point();
    let p = &mut e.playing.as_mut().unwrap().player;
    p.inventory.insert(5, 3);
    p.hp = 1;
    let before = p.clone();
    let mut s = Script::one(Aim::Immediate, Card::BuiltIn);
    s.event.nodes.insert(
        2,
        Step::Op(Operation {
            kind: Kind::Set,
            key: "paid".into(),
            value: 0,
            extra: 0,
        }),
    );
    s.event.wires.extend([wire(1, Next, 2), wire(2, Next, 3)]);
    s.actions.insert(3, Card::Cancel);
    for last in [Card::Cancel, Card::BuiltIn] {
        s.actions.insert(3, last);
        e.state.project.scripts.items.insert(5, s.clone());
        assert!(e.run_activation(Use(5), 0, 0, q).is_err());
        assert_eq!(e.playing.as_ref().unwrap().player, before);
    }
    s.actions.remove(&3);
    s.event.wires.pop();
    e.state.project.scripts.items.insert(5, s);
    e.run_activation(Use(5), 0, 0, q).unwrap();
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!((p.hp, p.inventory[&5]), (11, 2));
    assert!(p.flags.contains("paid"));
    e.state
        .project
        .scripts
        .items
        .insert(5, Script::one(Aim::Immediate, Card::Heal(2)));
    e.run_activation(Use(5), 0, 0, q).unwrap();
    let p = &e.playing.as_ref().unwrap().player;
    assert_eq!((p.hp, p.inventory[&5]), (13, 1));
}

#[test]
fn failed_cast_drops_world_edits_and_timers_and_nested_cast_uses_graph() {
    let mut e = Editor::crypt_fixture();
    e.play();
    let here = e.camera.point();
    let front = e.front();
    let mut wall = Script::preset(Preset::FireWall.effect(), &e.state.project.rules);
    wall.actions.insert(2, Card::Cancel);
    wall.event.wires.push(wire(1, Next, 2));
    e.state.project.scripts.spells.insert(1, wall);
    let before = e.playing.as_ref().unwrap().player.clone();
    assert_eq!(
        e.run_activation(Cast(1), 0, 0, front).unwrap_err(),
        "Cancelled"
    );
    assert!(e.playing.as_ref().unwrap().adventure.fields.is_empty());
    assert_eq!(e.cells()[&front].field, None);
    let mut light = Script::one(Aim::Immediate, Card::Magic(Fx::Light(13)));
    light.actions.insert(2, Card::Cancel);
    light.event.wires.push(wire(1, Next, 2));
    e.state.project.scripts.spells.insert(1, light);
    assert!(e.run_activation(Cast(1), 0, 0, here).is_err());
    assert_eq!(e.playing.as_ref().unwrap().adventure.timed.light_until, 0);
    assert_eq!(e.playing.as_ref().unwrap().player, before);
    let req = adventure::Request {
        at: [0, -7],
        binding: Binding {
            behavior: 3,
            placement: 3,
        },
        trigger: Trigger::Interact,
        ctx: Context::default(),
    };
    let g = e
        .state
        .project
        .rules
        .behaviors
        .get_mut(&3)
        .unwrap()
        .events
        .get_mut(&Trigger::Interact)
        .unwrap();
    g.nodes.insert(2, Step::Cast { spell: 1 });
    assert!(e.scripted_event(&req).is_err());
    assert_eq!(e.playing.as_ref().unwrap().player, before);
    e.state
        .project
        .scripts
        .spells
        .insert(1, Script::one(Aim::Immediate, Card::Magic(Fx::Light(13))));
    e.scripted_event(&req).unwrap();
    let s = e.playing.as_ref().unwrap();
    assert_eq!(
        (s.player.light, s.player.hp, s.player.mp),
        (13, before.hp - 6, before.mp - 4)
    );
    assert_eq!(s.adventure.timed.light_until, 14);
}

#[test]
fn invalid_activation_nodes_and_targets_are_rejected_before_play() {
    let mut e = Editor::new();
    for action in [
        Card::BuiltIn,
        Card::Magic(Fx::Strike {
            damage: 9,
            radius: 33,
        }),
        Card::Magic(Fx::Member(crate::rpg_rules::magic::MemberSpell::Wake)),
    ] {
        e.state
            .project
            .scripts
            .spells
            .insert(1, Script::one(Aim::Enemy, action));
        assert!(e.load(&e.encode()).is_err());
    }
}

#[test]
fn late_enemy_cancel_preserves_shared_fixtures_and_never_triggers_retaliation() {
    let mut e = Editor::crypt_fixture();
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, -4],
        facing: 0,
    }
    .camera();
    let q = [0, -7];
    let session = e.playing.as_mut().unwrap();
    session.player.spells.insert(100);
    let p = session.player.clone();
    let f = session.fixtures.clone();
    let mut s = e.state.project.script(Cast(100));
    s.actions.insert(2, Card::Cancel);
    s.event.wires.push(wire(1, Next, 2));
    s.event.settings.entry(2).or_default().name = "Protected".into();
    e.state.project.scripts.spells.insert(100, s);
    assert_eq!(
        e.run_activation(Cast(100), 0, 0, q).unwrap_err(),
        "Protected"
    );
    let session = e.playing.as_ref().unwrap();
    assert_eq!(session.player, p);
    assert!(std::ptr::eq(&*session.fixtures, &*f));
    assert!(session.adventure.bolt.is_none());
    let s = e.state.project.scripts.spells.get_mut(&100).unwrap();
    s.actions.insert(
        2,
        Card::Magic(Fx::Condition(
            crate::rpg_rules::magic::EnemySpell::Fear,
            2,
            3,
        )),
    );
    e.run_activation(Cast(100), 0, 0, q).unwrap();
    let session = e.playing.as_ref().unwrap();
    assert_eq!(session.player.mp, p.mp - 5);
    assert!(!std::ptr::eq(&*session.fixtures, &*f));
    assert!(session.adventure.bolt.is_some());
}

#[test]
fn preset_replacement_undo_and_target_validation_keep_the_source_intact() {
    let mut e = Editor::new();
    e.book_cmd(B::Tab(Tab::Spells));
    e.book_cmd(B::Select(100));
    let before = e.encode();
    e.graph_command(G::Activation);
    e.graph_command(G::Aim);
    e.graph_command(G::Apply);
    assert!(e.graph.as_ref().unwrap().issue.is_some());
    e.graph_command(G::Undo);
    e.graph_command(G::Node(1));
    e.graph_command(G::Add(K::Say));
    e.graph_command(G::LoadPreset);
    e.graph_command(G::Undo);
    e.graph_command(G::Node(2));
    e.graph_command(G::Add(K::Say));
    assert_eq!(e.graph.as_ref().unwrap().ids().count(), 3);
    e.graph_command(G::Cancel);
    assert_eq!(e.encode(), before);
    e.graph_command(G::Activation);
    e.graph_command(G::LoadPreset);
    e.graph_command(G::Apply);
    let proj = &e.state.project;
    assert_eq!(
        proj.script(Cast(100)).actions[&1],
        Card::Damage(crate::rpg_rules::magic::DART_DAMAGE)
    );
    let spell = &proj.rules.spells[&100];
    assert_eq!(spell.name, "Fireball");
    assert_eq!(spell.mana, Preset::MagicDart.mana());
    assert_eq!(spell.icon, art::SPELLS + 100);
}

#[test]
fn a_custom_item_branch_can_pay_on_either_path_but_never_twice() {
    let r = encounter::starter_rules();
    let mut s = branch();
    s.aim = Aim::Immediate;
    for id in [1, 3] {
        s.actions.insert(id, Card::BuiltIn);
    }
    assert!(s.validate(Use(5), &r).is_ok());
    s.event.wires.push(wire(1, Next, 3));
    assert!(s.validate(Use(5), &r).is_err());
}

#[test]
fn shared_wall_and_wind_actions_preserve_first_light_map_objects() {
    let mut e = Editor::crypt_fixture();
    e.play();
    e.camera = Arrival {
        level: 0,
        point: [0, 0],
        facing: 0,
    }
    .camera();
    let q = e.front();
    let p = &mut e.playing.as_mut().unwrap().player;
    p.inventory.insert(5, 1);
    e.drop_item(5);
    let before = e.cells()[&q].loose.unwrap();
    e.state
        .project
        .scripts
        .spells
        .insert(1, Script::one(Aim::Tile, Card::Magic(Fx::Wind)));
    e.run_activation(Cast(1), 0, 0, q).unwrap();
    assert_eq!(e.cells()[&q].loose, None);
    assert_eq!(e.cells()[&[0, -2]].loose, Some(before));
    e.state.project.scripts.spells.insert(
        1,
        Script::preset(Preset::FireWall.effect(), &e.state.project.rules),
    );
    e.run_activation(Cast(1), 0, 0, q).unwrap();
    assert_eq!(
        e.cells()[&q].field,
        Some(crate::rpg_rules::encounter::Magic::Fire)
    );
    assert_eq!(e.cells()[&[0, -2]].loose, Some(before));
}
