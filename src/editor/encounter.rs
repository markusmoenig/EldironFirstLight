use super::*;
use crate::rpg_rules::encounter::*;

pub(super) fn starter_rules() -> Rules {
    let mut rules = templates();
    for (&id, item) in &mut rules.items {
        item.icon = art::ITEMS + id;
    }
    for (&id, spell) in &mut rules.spells {
        spell.icon = art::SPELLS + id;
    }
    rules
}

// Keep stock interactions useful in an empty world. Only the Crypt should
// give directions to its east door or take a blood toll.
pub(super) fn blank_rules() -> Rules {
    use crate::rpg_rules::behavior::{Output, OutputPort, Wire};
    let mut rules = starter_rules();
    let greeting = rules
        .behaviors
        .get_mut(&3)
        .unwrap()
        .events
        .get_mut(&Trigger::Interact)
        .unwrap();
    *greeting = EventGraph {
        nodes: BTreeMap::from([(1, Step::Say("What brings you here?".into()))]),
        wires: vec![Wire {
            from: OutputPort {
                node: 0,
                output: Output::Next,
            },
            to: 1,
        }],
        ..Default::default()
    };
    if let Some(Step::Op(question)) = rules
        .behaviors
        .get_mut(&4)
        .unwrap()
        .events
        .get_mut(&Trigger::Interact)
        .unwrap()
        .nodes
        .get_mut(&1)
    {
        question.key = "Need a lantern?".into();
    }
    rules
}

// The original brush of each definition is the Classic version of its icon.
pub(super) fn templates() -> Rules {
    let player = Actor {
        profile: Default::default(),
        name: "Traveller".into(),
        icon: 783,
        inventory: Default::default(),
        gold: 25,
        reward: 0,
        reaction: Reaction::Neutral,
        routine: Routine::Stationary,
        attributes: [10, 10, 10],
        spells: BTreeSet::from([1]),
    };
    let warden = Actor {
        profile: Default::default(),
        name: "Warden".into(),
        icon: SKELETON,
        inventory: Default::default(),
        gold: 0,
        reward: 50,
        reaction: Reaction::Neutral,
        routine: Routine::Stationary,
        attributes: [8, 8, 0],
        spells: BTreeSet::new(),
    };
    let innkeeper = Actor {
        name: "Innkeeper".into(),
        icon: 749,
        reaction: Reaction::Friendly,
        ..warden.clone()
    };
    let item = |name: &str, icon, kind, power, price| Item {
        goods: Default::default(),
        name: name.into(),
        icon,
        kind,
        power,
        price,
    };
    let spell = |name: &str, icon, effect, power, mana| Spell {
        range: 0,
        radius: 0,
        duration: 0,
        destination: 0,
        name: name.into(),
        icon,
        mana,
        level: 1,
        power,
        effect,
        reagents: Default::default(),
    };
    use crate::rpg_rules::behavior::{Output::*, OutputPort, Wire};
    let edge = |node, output, to| Wire {
        from: OutputPort { node, output },
        to,
    };
    let chest = Behavior {
        owner: None,
        prompt: "Open chest".into(),
        speaker: None,
        events: BTreeMap::from([(
            Trigger::Interact,
            EventGraph {
                wires: vec![edge(0, Next, 1)],
                settings: Default::default(),
                positions: Default::default(),
                nodes: BTreeMap::from([(1, Step::GiveItem { item: 1, count: 1 })]),
            },
        )]),
    };
    let lock = Behavior {
        owner: None,
        prompt: "Unlock door".into(),
        speaker: None,
        events: BTreeMap::from([(
            Trigger::Interact,
            EventGraph {
                wires: vec![edge(0, Next, 1), edge(1, Yes, 2), edge(1, No, 3)],
                settings: Default::default(),
                positions: Default::default(),
                nodes: BTreeMap::from([
                    (1, Step::HasItem { item: 1 }),
                    (2, Step::Unlock),
                    (3, Step::Say("Locked. You need a brass key.".into())),
                ]),
            },
        )]),
    };
    let mut greeting = Behavior {
        owner: Some(Owner::Actor(2)),
        prompt: "Talk to Warden".into(),
        speaker: Some(2),
        events: BTreeMap::from([(
            Trigger::Interact,
            EventGraph {
                wires: vec![edge(0, Next, 1), edge(1, Next, 2)],
                settings: Default::default(),
                positions: Default::default(),
                nodes: BTreeMap::from([
                    (1, Step::DrainHealth { amount: 6 }),
                    (2, Step::Say("The brass key fits the east door.".into())),
                ]),
            },
        )]),
    };
    greeting.events.insert(
        Trigger::Look,
        EventGraph {
            nodes: BTreeMap::from([(
                1,
                Step::Say("The Warden’s bones are scored with old sword cuts.".into()),
            )]),
            wires: vec![edge(0, Next, 1)],
            ..Default::default()
        },
    );
    let trade = Behavior {
        owner: Some(Owner::Actor(3)),
        prompt: "Talk to Innkeeper".into(),
        speaker: Some(3),
        events: BTreeMap::from([(
            Trigger::Interact,
            EventGraph {
                settings: Default::default(),
                positions: Default::default(),
                wires: vec![edge(0, Next, 1), edge(1, Yes, 2), edge(1, No, 3)],
                nodes: BTreeMap::from([
                    (
                        1,
                        Step::Op(Operation {
                            kind: Kind::Choice,
                            key: "Need a lantern for the crypt?".into(),
                            value: 0,
                            extra: 0,
                        }),
                    ),
                    (
                        2,
                        Step::Op(Operation {
                            kind: Kind::Shop,
                            key: String::new(),
                            value: 6,
                            extra: 0,
                        }),
                    ),
                    (
                        3,
                        Step::Op(Operation {
                            kind: Kind::Healer,
                            key: String::new(),
                            value: 3,
                            extra: 0,
                        }),
                    ),
                ]),
            },
        )]),
    };
    let mut rules = Rules {
        catalogs: Default::default(),
        player: 1,
        actors: BTreeMap::from([(1, player), (2, warden), (3, innkeeper)]),
        items: BTreeMap::from([
            (1, item("Brass key", 480, ItemKind::Key, 1, 1)),
            (2, item("Dagger", 353, ItemKind::Weapon, 5, 12)),
            (3, item("Oak shield", 354, ItemKind::Armor, 2, 15)),
            (4, item("Bread", 335, ItemKind::Food, 3, 2)),
            (5, item("Red potion", 425, ItemKind::Potion, 10, 6)),
            (6, item("Lantern", 485, ItemKind::Torch, 80, 8)),
            (7, item("Blue vial", 323, ItemKind::Mana, 6, 4)),
            (8, item("Rune stone", 436, ItemKind::Misc, 1, 2)),
            (9, item("Throwing knife", 353, ItemKind::Ranged, 6, 15)),
        ]),
        spells: BTreeMap::from([
            (1, spell("Heal", 778, Magic::Heal, 8, 4)),
            (2, spell("Fire bolt", 492, Magic::Strike, 9, 3)),
            (3, spell("Witchlight", 327, Magic::Light, 50, 2)),
            (4, spell("Ward", 761, Magic::Shield, 6, 3)),
            (5, spell("Unlock", 480, Magic::Unlock, 1, 6)),
            (6, spell("Recall", 503, Magic::Recall, 1, 5)),
            (
                7,
                Spell {
                    reagents: BTreeMap::from([(8, 1)]),
                    ..spell("Draw mana", 316, Magic::Mana, 6, 0)
                },
            ),
        ]),
        behaviors: BTreeMap::from([(1, chest), (2, lock), (3, greeting), (4, trade)]),
    };
    for (i, &effect) in Magic::ALL.iter().skip(7).enumerate() {
        let mut v = spell(
            effect.label(),
            [503, 761, 492, 327, 778][i % 5],
            effect,
            5,
            3,
        );
        v.range = 6;
        v.duration = 6;
        rules.spells.insert(i as u32 + 8, v);
    }
    let mut fireball = spell("Fireball", 492, Magic::Strike, 7, 5);
    fireball.radius = 2;
    fireball.range = 7;
    rules.spells.insert(100, fireball);
    super::provisions::stock(&mut rules);
    // Models belong to definitions. Renaming or copying an item preserves its shape.
    for (id, gear) in [
        (2, Gear::Knife),
        (3, Gear::Shield),
        (9, Gear::Knife),
        (10, Gear::Knife),
        (11, Gear::Hammer),
        (12, Gear::Hammer),
        (13, Gear::Knife),
        (14, Gear::Flail),
        (15, Gear::Stone),
        (16, Gear::Bomb),
        (17, Gear::Tunic),
        (18, Gear::Robe),
        (19, Gear::Leather),
        (20, Gear::Mail),
        (21, Gear::Plate),
        (22, Gear::Buckler),
        (23, Gear::Hood),
    ] {
        rules.items.get_mut(&id).unwrap().goods.gear = Some(gear);
    }
    for id in [1, 3, 4, 5, 6] {
        let gear = rules.actors[&id].loadout(&rules);
        let profile = &mut rules.actors.get_mut(&id).unwrap().profile;
        profile.loadout = Some(gear);
        profile.humanoid = true;
        profile.appearance = creator::BUILTINS[match id {
            3 => 7,
            4 => 1,
            5 => 6,
            6 => 2,
            _ => 0,
        }]
        .1;
    }
    let talk = EventGraph {
        nodes: BTreeMap::from([(
            1,
            Step::Op(Operation {
                kind: Kind::Recruit,
                key: String::new(),
                value: 0,
                extra: 0,
            }),
        )]),
        wires: vec![edge(0, Next, 1)],
        ..Default::default()
    };
    rules.behaviors.insert(
        5,
        Behavior {
            owner: Some(Owner::Actor(4)),
            speaker: Some(4),
            prompt: "Talk to Scout".into(),
            events: BTreeMap::from([(Trigger::Talk, talk.clone()), (Trigger::Interact, talk)]),
        },
    );
    rules.actors.get_mut(&2).unwrap().profile.undead = true;
    rules
}

pub(super) fn accepts(event: &Behavior, door: bool) -> bool {
    // Without On Interact, an ordinary door still opens and closes normally.
    if door && !event.events.contains_key(&Trigger::Interact) {
        return event.owner.is_none() && event.speaker.is_none();
    }
    event.steps().any(|step| {
        matches!(
            step,
            Step::Unlock
                | Step::Op(Operation {
                    kind: Kind::Open,
                    ..
                })
        )
    }) == door
}

impl Editor {
    pub(super) fn cycle_behavior(&mut self, delta: i32) {
        let Some(p) = self.selected else { return };
        let Some(cell) = self.cells().get(&p).copied() else {
            return;
        };
        let Some(brush) = cell.object else { return };
        if cell.gate.is_some() || self.playing.is_some() {
            return;
        }
        // Keep a behavior bound to one kind of object, even when it only has On Look.
        let door = self.lib.is_door(brush);
        let incompatible: BTreeSet<_> = self
            .state
            .project
            .maps
            .iter()
            .flat_map(|map| map.layers())
            .flat_map(|(_, cells)| cells.values())
            .filter_map(|c| (self.lib.is_door(c.object?) != door).then_some(c.binding?.behavior))
            .collect();
        let mut options = vec![None];
        options.extend(
            self.state
                .project
                .rules
                .behaviors
                .iter()
                .filter(|(id, b)| !incompatible.contains(id) && accepts(b, door))
                .map(|(&id, _)| Some(id)),
        );
        let at = options
            .iter()
            .position(|&id| id == cell.binding.map(|b| b.behavior))
            .unwrap_or(0);
        let next = options[(at as i32 + delta).rem_euclid(options.len() as i32) as usize];
        let mut serial = self.state.project.next_placement;
        let binding = if let Some(behavior) = next {
            let placement = if let Some(b) = cell.binding {
                b.placement
            } else {
                let Some(n) = serial.checked_add(1) else {
                    self.message("No free placement IDs");
                    return;
                };
                serial = n;
                n - 1
            };
            Some(Binding {
                behavior,
                placement,
            })
        } else {
            None
        };
        self.begin();
        self.state.project.next_placement = serial;
        self.cells_mut().get_mut(&p).unwrap().binding = binding;
        self.commit();
    }

    pub(super) fn focus_hint(&self) -> Option<String> {
        let session = self.playing.as_ref()?;
        let p = self.interaction_ahead()?;
        let c = self.cells()[&p];
        let project = &self.state.project;
        if let Some(g) = c.gate {
            return Some(format!(
                "Enter {}",
                project.maps[project.index(g.map)?].name
            ));
        }
        if let Some(loose) = c.loose {
            return Some(format!("Take {}", project.rules.items[&loose.item]));
        }
        if c.fixture.kind != setup::Type::None {
            return Some(format!("{:?}", c.fixture.kind));
        }
        if let Some(b) = c.binding {
            if !session.fixtures.unlocked.contains(&b.placement)
                && session.fixtures.claimed.contains(&b.placement)
            {
                return Some("Empty".into());
            }
            if !session.fixtures.unlocked.contains(&b.placement) {
                let behavior = project.rules.behaviors.get(&b.behavior)?;
                if behavior.events.contains_key(&Trigger::Interact) {
                    return Some(behavior.prompt.clone());
                }
                if !c.object.is_some_and(|id| self.lib.is_door(id)) {
                    return None;
                }
            }
        }
        if self.camera.point() == p {
            return None;
        }
        Some(
            if self.opened.contains(&(self.camera.level, p)) {
                "Close door"
            } else {
                "Open door"
            }
            .into(),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Field {
    Preset,
    Setup(setup::Edit),
    Setting(graph::Setting),
    Amount(library::Prop, i32),
    GraphAmount(bool, i32),
    Parameter(usize, i32),
    CancelMessage(u32),
    Operand(u32, Trigger, u32),
    Actor(u32),
    Item(u32),
    Dialogue(u32, Trigger, u32),
    Prompt(u32),
    Quantity(u32, Trigger, u32),
    Drain(u32, Trigger, u32),
    Spell(u32),
}
impl Field {
    fn text(self, rules: &mut Rules) -> Option<&mut String> {
        Some(match self {
            Self::Actor(id) => &mut rules.actors.get_mut(&id)?.name,
            Self::Item(id) => &mut rules.items.get_mut(&id)?.name,
            Self::Operand(event, trigger, node) => {
                let Step::Op(op) = rules
                    .behaviors
                    .get_mut(&event)?
                    .events
                    .get_mut(&trigger)?
                    .nodes
                    .get_mut(&node)?
                else {
                    return None;
                };
                &mut op.key
            }
            Self::Spell(id) => &mut rules.spells.get_mut(&id)?.name,
            Self::Prompt(id) => &mut rules.behaviors.get_mut(&id)?.prompt,
            Self::Dialogue(event, trigger, node) => {
                let Step::Say(line) = rules
                    .behaviors
                    .get_mut(&event)?
                    .events
                    .get_mut(&trigger)?
                    .nodes
                    .get_mut(&node)?
                else {
                    return None;
                };
                line
            }
            _ => return None,
        })
    }
    fn number(self, rules: &mut Rules) -> Option<&mut u32> {
        Some(match self {
            Self::Quantity(event, trigger, node) => {
                let Step::GiveItem { count, .. } = rules
                    .behaviors
                    .get_mut(&event)?
                    .events
                    .get_mut(&trigger)?
                    .nodes
                    .get_mut(&node)?
                else {
                    return None;
                };
                count
            }
            Self::Drain(event, trigger, node) => {
                let Step::DrainHealth { amount, .. } = rules
                    .behaviors
                    .get_mut(&event)?
                    .events
                    .get_mut(&trigger)?
                    .nodes
                    .get_mut(&node)?
                else {
                    return None;
                };
                amount
            }
            _ => return None,
        })
    }
    pub(super) fn limit(self) -> usize {
        if self == Self::Preset {
            Appearance::MAX_NAME
        } else if matches!(self, Self::Dialogue(..)) {
            512
        } else if matches!(
            self,
            Self::CancelMessage(..) | Self::Operand(..) | Self::Setting(_) | Self::Setup(_)
        ) {
            54
        } else {
            20
        }
    }
}
impl Editor {
    pub(super) fn edit_rule(&mut self, field: Field, delta: i32) {
        if self.playing.is_some() && self.graph.is_none() {
            return;
        }
        if delta == 0 {
            self.rule_text = Some((field, String::new()));
            return;
        }
        let rules = if let Some(g) = &mut self.graph {
            g.editable()
        } else {
            self.begin();
            &mut self.state.project.rules
        };
        if let Some(n) = field.number(rules) {
            let min = if matches!(field, Field::Drain(..)) {
                0
            } else {
                1
            };
            *n = n.saturating_add_signed(delta).clamp(min, 999);
        }
        self.commit();
    }
    pub(super) fn commit_rule_text(&mut self, field: Field, value: &str) {
        let value = value.trim();
        if field == Field::Preset {
            if let Some(c) = &mut self.creator {
                c.save(value);
            }
            return;
        }
        if let Field::CancelMessage(id) = field {
            if let Some(g) = self.graph.as_mut() {
                g.cancel_message(id, value);
            }
            return;
        }
        if let Field::Setup(k) = field
            && (!value.is_empty() || k == setup::Edit::Search)
        {
            self.setup_edit(k, 0, Some(value));
            return;
        }
        if value.is_empty() {
            return;
        }
        if let Field::Setting(k) = field
            && let Some(g) = &mut self.graph
        {
            g.configure(k, 0, Some(value));
            return;
        }
        if let Field::Parameter(index, old) = field {
            if let Ok(n) = value.parse::<i32>() {
                self.graph_command(graph::Command::Parameter(index, n.saturating_sub(old)))
            }
            return;
        }
        if matches!(field, Field::Amount(..) | Field::GraphAmount(..)) {
            let Ok(n) = value.parse::<i32>() else { return };
            let n = n.clamp(-100000, 100000);
            match field {
                Field::Amount(prop, old) => {
                    self.book_cmd(library::Cmd::Adjust(prop, n.saturating_sub(old)))
                }
                Field::GraphAmount(second, old) => {
                    self.graph_command(graph::Command::Operand(second, n.saturating_sub(old)))
                }
                _ => unreachable!(),
            }
            return;
        }
        let rules = if let Some(g) = &mut self.graph {
            g.editable()
        } else {
            self.begin();
            &mut self.state.project.rules
        };
        if let Some(text) = field.text(rules) {
            *text = value.to_owned();
        }
        self.commit();
    }
}
