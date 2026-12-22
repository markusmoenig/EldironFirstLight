//! First Light bindings for the shared activation and magic vocabulary.
//! Built-ins are templates, never special cases in the cast dispatcher.
use super::*;
use crate::rpg_rules::{
    behavior::{self, Output, OutputPort, Wire},
    encounter::{EventGraph, Id, ItemKind, Kind, Magic as M, Rules, Spell, Step},
    magic::{
        Aim, Ally, EnemySpell as Enemy, FieldKind, InitialAction, MemberSpell as Member, Preset,
        SpellEffect as Fx, Target,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Scripts {
    pub spells: BTreeMap<Id, Script>,
    pub items: BTreeMap<Id, Script>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Owner {
    Cast(Id),
    Use(Id),
}
impl Owner {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cast(_) => "On Cast",
            Self::Use(_) => "On Use",
        }
    }
    pub fn from_book(b: library::Book) -> Option<Self> {
        match b.tab {
            library::Tab::Items => Some(Self::Use(b.id)),
            library::Tab::Spells => Some(Self::Cast(b.id)),
            _ => None,
        }
    }
}
impl Scripts {
    pub fn empty(&self) -> bool {
        self.spells.is_empty() && self.items.is_empty()
    }
    pub fn map(&mut self, owner: Owner) -> &mut BTreeMap<Id, Script> {
        match owner {
            Owner::Cast(_) => &mut self.spells,
            Owner::Use(_) => &mut self.items,
        }
    }
    pub fn duplicate(&mut self, owner: Owner, new: Id) {
        let old = match owner {
            Owner::Cast(i) | Owner::Use(i) => i,
        };
        let scripts = self.map(owner);
        let Some(mut copy) = scripts.get(&old).cloned() else {
            return;
        };
        if matches!(owner, Owner::Use(_)) {
            for node in copy.event.nodes.values_mut() {
                match node {
                    Step::HasItem { item }
                    | Step::GiveItem { item, .. }
                    | Step::TakeItem { item }
                        if *item == old =>
                    {
                        *item = new
                    }
                    Step::Op(op) if op.kind == Kind::Missing && op.value as Id == old => {
                        op.value = new as i32
                    }
                    _ => (),
                }
            }
            for cfg in copy.event.settings.values_mut() {
                if cfg.item == old {
                    cfg.item = new;
                }
            }
        }
        scripts.insert(new, copy);
    }
    pub fn valid(&self, r: &Rules) -> bool {
        self.spells
            .iter()
            .all(|(&id, s)| r.spells.contains_key(&id) && s.validate(Owner::Cast(id), r).is_ok())
            && self
                .items
                .iter()
                .all(|(&id, s)| r.items.contains_key(&id) && s.validate(Owner::Use(id), r).is_ok())
    }
}

// Ordinary inventory, dialogue and property nodes live in the native event.
// Magic and activation-only nodes share its local ID space, positions and wires.
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Script {
    pub aim: Aim,
    pub event: EventGraph,
    pub actions: BTreeMap<Id, Action>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Magic(Fx),
    Heal(u32),
    Cleanse,
    Damage(u32),
    Mana(u32),
    Recall,
    Ascend,
    Descend,
    Travel,
    BuiltIn,
    Cancel,
}
impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Magic(Fx::Wind) => "Push loose item",
            Self::Magic(f) => f.label(),
            Self::Heal(_) => "Heal target",
            Self::Cleanse => "Cleanse target",
            Self::Damage(_) => "Deal damage",
            Self::Mana(_) => "Restore mana",
            Self::Recall => "Recall to start",
            Self::Ascend => "Ascend",
            Self::Descend => "Descend",
            Self::Travel => "Travel to location",
            Self::BuiltIn => "Built-in effect",
            Self::Cancel => "Cancel",
        }
    }
    pub fn icon(self) -> BrushId {
        use self::Action::*;
        // These are stable First Light picture IDs, never behavior selectors.
        let id = match self {
            Cancel => return 480,
            BuiltIn => return 425,
            Heal(_) => 1,
            Damage(_) => 2,
            Mana(_) => 7,
            Cleanse => 8,
            Recall => 6,
            Ascend => 30,
            Descend => 31,
            Travel => 21,
            Magic(f) => match f {
                Fx::Strike { .. } => 100,
                Fx::Light(_) => 3,
                Fx::Ward(_) => 4,
                Fx::Unlock => 5,
                Fx::Member(Member::Wake) => 9,
                Fx::Member(Member::Revive) => 10,
                Fx::Member(Member::Invisible(_)) => 16,
                Fx::Condition(kind, ..) => match kind {
                    Enemy::Sleep => 11,
                    Enemy::Poison => 12,
                    Enemy::Charm => 13,
                    Enemy::Fear => 14,
                    Enemy::Confuse => 15,
                    Enemy::Shrink => 37,
                },
                Fx::Haste => 17,
                Fx::TimeStop(_) => 18,
                Fx::Drain(_) => 19,
                Fx::Blink => 20,
                Fx::Field(kind, _) => match kind {
                    FieldKind::Fire => 22,
                    FieldKind::Poison => 23,
                    FieldKind::Sleep => 24,
                    FieldKind::Barrier => 25,
                    FieldKind::Energy => 39,
                },
                Fx::Dispel => 26,
                Fx::Seal => 27,
                Fx::Expose(_) => 28,
                Fx::Summon { .. } => 29,
                Fx::Locate => 32,
                Fx::Vanish => 33,
                Fx::Nullify => 35,
                Fx::BanishUndead { .. } => 36,
                Fx::Clone { .. } => 38,
                Fx::XRay(_) => 40,
                Fx::Survey(_) => 41,
                Fx::Unseal => 42,
                Fx::Wind => 103,
                _ => 2,
            },
        };
        art::SPELLS + id
    }
    pub fn settings(&mut self) -> Vec<(&'static str, &mut u32, u32, u32)> {
        match self {
            Self::Magic(f) => f.settings(),
            Self::Heal(n) => vec![("HP", n, 1, 65535)],
            Self::Mana(n) => vec![("MP", n, 1, 65535)],
            Self::Damage(n) => vec![("Damage", n, 1, 65535)],
            _ => vec![],
        }
    }
    pub fn summary(mut self) -> String {
        self.settings()
            .into_iter()
            .map(|(key, n, _, _)| format!("{key} {n}"))
            .collect::<Vec<_>>()
            .join(" · ")
    }
    fn valid(mut self, owner: Owner, aim: Aim) -> bool {
        use self::Action::*;
        let allowed = match self {
            Magic(f) => matches!(owner, Owner::Cast(_)) && f.valid() && compatible(f, aim),
            BuiltIn => matches!(owner, Owner::Use(_)),
            Heal(_) | Cleanse | Mana(_) => matches!(aim, Aim::Party | Aim::Immediate),
            Damage(_) => aim != Aim::Tile,
            Travel | Recall => aim == Aim::Immediate,
            Ascend | Descend => aim == Aim::Immediate && matches!(owner, Owner::Cast(_)),
            Cancel => true,
        };
        allowed
            && self
                .settings()
                .into_iter()
                .all(|(_, v, min, max)| (min..=max).contains(v))
    }
}
fn compatible(f: Fx, aim: Aim) -> bool {
    // First Light summons occupy actual, player-selected map cells.
    if matches!(f, Fx::Summon { .. } | Fx::Clone { .. }) {
        aim == Aim::Tile
    } else {
        f.allowed(Fx::Script(aim))
    }
}
pub fn aim(f: Fx) -> Aim {
    if matches!(f, Fx::Summon { .. } | Fx::Clone { .. }) {
        return Aim::Tile;
    }
    match f.target() {
        Target::Party => Aim::Party,
        Target::Immediate => Aim::Immediate,
        Target::Tile if f.targets_foes() => Aim::Enemy,
        Target::Tile => Aim::Tile,
    }
}
impl Script {
    pub fn one(aim: Aim, action: Action) -> Self {
        let mut s = Self {
            aim,
            ..Default::default()
        };
        s.actions.insert(1, action);
        s.event.wires.push(Wire {
            from: OutputPort {
                node: 0,
                output: Output::Next,
            },
            to: 1,
        });
        s
    }
    pub fn preset(f: Fx, r: &Rules) -> Self {
        use InitialAction::*;
        let Some(node) = f.initial_action() else {
            return Self {
                aim: aim(f),
                ..Default::default()
            };
        };
        let a = match node {
            HealTarget(n) => Action::Heal(n),
            Damage(n) => Action::Damage(n),
            CleanseTarget => Action::Cleanse,
            Magic(f) => Action::Magic(f),
            Travel => Action::Travel,
            GiveFood => {
                let Some((&item, _)) = r.items.iter().find(|(_, i)| i.kind == ItemKind::Food)
                else {
                    return Self::default();
                };
                let mut s = Self::one(Aim::Immediate, Action::Cancel);
                s.actions.clear();
                s.event.nodes.insert(1, Step::GiveItem { item, count: 1 });
                return s;
            }
        };
        Self::one(aim(f), a)
    }
    pub fn original(s: &Spell, r: &Rules) -> Self {
        let n = s.power;
        let t = if s.duration == 0 { n } else { s.duration };
        let radius = s.radius;
        let effect = match s.effect {
            M::Mana => return Self::one(Aim::Party, Action::Mana(n)),
            M::Recall => return Self::one(Aim::Immediate, Action::Recall),
            M::Ascend => return Self::one(Aim::Immediate, Action::Ascend),
            M::Descend => return Self::one(Aim::Immediate, Action::Descend),
            M::Heal => Fx::Member(Member::Heal(n)),
            M::Awaken => Preset::Awaken.effect(),
            M::Cure => Preset::CurePoison.effect(),
            M::Revive => Preset::Resurrect.effect(),
            M::Invisible => Fx::Member(Member::Invisible(t)),
            M::Strike => Fx::Strike { damage: n, radius },
            M::Drain => Fx::Drain(n),
            M::Shield => Fx::Ward(n),
            M::Light => Fx::Light(n),
            M::Haste => Fx::Haste,
            M::TimeStop => Fx::TimeStop(t),
            M::TurnUndead => Fx::BanishUndead {
                damage: n,
                radius: s.range,
                turns: t,
            },
            M::Rat => Fx::Condition(Enemy::Shrink, radius, t),
            M::Sleep => Fx::Condition(Enemy::Sleep, radius, t),
            M::Fear => Fx::Condition(Enemy::Fear, radius, t),
            M::Poison => Fx::Condition(Enemy::Poison, radius, t),
            M::Charm => Fx::Condition(Enemy::Charm, radius, t),
            M::Confuse => Fx::Condition(Enemy::Confuse, radius, t),
            M::Fire => Fx::Field(FieldKind::Fire, t),
            M::Venom => Fx::Field(FieldKind::Poison, t),
            M::Energy => Fx::Field(FieldKind::Energy, t),
            M::Slumber => Fx::Field(FieldKind::Sleep, t),
            M::Barrier => Fx::Field(FieldKind::Barrier, t),
            M::Dispel => Fx::Dispel,
            M::Summon => Fx::Summon {
                ally: Ally::Guardian,
                damage: n,
                count: 1,
                turns: t,
            },
            M::Mirror => Fx::Clone {
                damage: n,
                turns: t,
            },
            M::Locate => Fx::Locate,
            M::Blink => Fx::Blink,
            M::Vanish => Fx::Vanish,
            M::Reveal => Fx::Expose(s.range),
            M::Survey => Fx::Survey(t),
            M::Sight => Fx::XRay(t),
            M::Unlock => Fx::Unlock,
            M::Seal => Fx::Seal,
            M::Unseal => Fx::Unseal,
            M::Travel => Fx::Travel,
            M::Nullify => Fx::Nullify,
            M::Food => Fx::Food,
        };
        let mut out = Self::preset(effect, r);
        if let Some(Step::GiveItem { count, .. }) = out.event.nodes.get_mut(&1) {
            *count = n;
        }
        out
    }
    pub fn area(&self, base: &Spell) -> (u32, bool) {
        let mut radius = 0;
        for a in self.actions.values() {
            match a {
                Action::Magic(Fx::Strike { radius: r, .. } | Fx::Condition(_, r, _)) => {
                    radius = radius.max(*r)
                }
                Action::Magic(Fx::Field(..)) => return (base.radius, true),
                _ => (),
            }
        }
        (radius, false)
    }
    pub fn outputs(&self, id: Id) -> &'static [Output] {
        if self.actions.get(&id) == Some(&Action::Cancel) {
            &[]
        } else {
            self.event.outputs(id)
        }
    }
    pub fn validate(&self, owner: Owner, r: &Rules) -> Result<(), &'static str> {
        if let Owner::Use(id) = owner
            && matches!(r.items[&id].kind, ItemKind::Key | ItemKind::Misc)
            && self.actions.values().any(|a| *a == Action::BuiltIn)
        {
            return Err("This item has no built-in effect");
        }
        if matches!(owner, Owner::Use(_)) && self.aim != Aim::Immediate {
            return Err("Items use the current party member");
        }
        let e = &self.event;
        if self
            .actions
            .iter()
            .any(|(i, a)| e.nodes.contains_key(i) || !a.valid(owner, self.aim))
        {
            return Err("Choose actions that match the target");
        }
        if e.positions
            .keys()
            .chain(e.settings.keys())
            .any(|i| *i != 0 && !self.actions.contains_key(i) && !e.nodes.contains_key(i))
            || e.settings.values().any(|s| {
                (s.item != 0 && !r.items.contains_key(&s.item))
                    || (s.cue != 0 && !r.catalogs.sounds.contains_key(&s.cue))
                    || (s.location != 0 && !r.catalogs.locations.contains_key(&s.location))
            })
            || e.nodes.values().any(|step| {
                !ordinary(graph::Kind::of(step), self.aim)
                    || step.item_id().is_some_and(|id| !r.items.contains_key(&id))
                    || matches!(step, Step::GiveItem { count: 0, .. })
                    || matches!(step,Step::Op(op) if !op.valid(r))
            })
        {
            return Err("Check the actions and library references");
        }
        if self.actions.is_empty() && e.nodes.is_empty() && e.wires.is_empty() {
            return Ok(());
        }
        behavior::validate(
            0,
            e.nodes.keys().chain(self.actions.keys()).copied(),
            &e.wires,
            |id| self.outputs(id),
        )?;
        // Two different branches may each use the item, but a merged path
        // must never run the built-in twice.
        if self
            .actions
            .values()
            .filter(|a| **a == Action::BuiltIn)
            .count()
            > 1
        {
            let mut seen = BTreeSet::new();
            let mut stack = vec![(0, false)];
            while let Some((id, paid)) = stack.pop() {
                if !seen.insert((id, paid)) {
                    continue;
                }
                let builtin = self.actions.get(&id) == Some(&Action::BuiltIn);
                if paid && builtin {
                    return Err("Run the built-in effect only once per path");
                }
                stack.extend(
                    e.wires
                        .iter()
                        .filter(|w| w.from.node == id)
                        .map(|w| (w.to, paid || builtin)),
                );
            }
        }
        Ok(())
    }
}
fn ordinary(kind: graph::Kind, aim: Aim) -> bool {
    use Kind::*;
    if matches!(kind, graph::Kind::Op(Blocking | Hide)) {
        return matches!(aim, Aim::Tile | Aim::Enemy);
    }

    matches!(
        kind,
        graph::Kind::Say
            | graph::Kind::Check
            | graph::Kind::Give
            | graph::Kind::Take
            | graph::Kind::Op(
                Always
                    | Missing
                    | Active
                    | Complete
                    | Flag
                    | Chance
                    | Hours
                    | Time
                    | Attribute
                    | Property
                    | Set
                    | Clear
                    | Modify
                    | Sound
                    | Xp
                    | Gold
            )
    )
}
pub fn choices(owner: Owner, a: Aim) -> Vec<graph::Kind> {
    use self::Action::*;
    let mut extra = vec![
        BuiltIn,
        Cancel,
        Heal(8),
        Cleanse,
        Damage(5),
        Mana(6),
        Recall,
        Travel,
        Ascend,
        Descend,
    ];
    for f in Fx::Script(a).templates().chain(
        Fx::Script(Aim::Immediate)
            .templates()
            .filter(|f| matches!(f, Fx::Summon { .. } | Fx::Clone { .. })),
    ) {
        if compatible(f, a) && !extra.iter().any(|v| v.label() == Action::Magic(f).label()) {
            extra.push(Magic(f))
        }
    }
    extra
        .into_iter()
        .filter(|act| act.valid(owner, a))
        .map(graph::Kind::Action)
        .chain(
            (0..graph::GROUPS.len())
                .flat_map(graph::choices)
                .filter(|&k| ordinary(k, a)),
        )
        .collect()
}

impl Project {
    pub fn script(&self, owner: Owner) -> Script {
        match owner {
            Owner::Cast(id) => self
                .scripts
                .spells
                .get(&id)
                .cloned()
                .unwrap_or_else(|| Script::original(&self.rules.spells[&id], &self.rules)),
            Owner::Use(id) => self.scripts.items.get(&id).cloned().unwrap_or_else(|| {
                if matches!(self.rules.items[&id].kind, ItemKind::Key | ItemKind::Misc) {
                    Script::default()
                } else {
                    Script::one(Aim::Immediate, Action::BuiltIn)
                }
            }),
        }
    }
    pub fn aim(&self, id: Id) -> Aim {
        self.scripts
            .spells
            .get(&id)
            .map_or_else(|| self.script(Owner::Cast(id)).aim, |s| s.aim)
    }
    pub fn aimed(&self, id: Id) -> bool {
        matches!(self.aim(id), Aim::Tile | Aim::Enemy)
    }
}

// Translate only spatial operations into the map renderer's vocabulary.
// Power/width on walls and named locations remain First Light metadata.
impl Action {
    pub fn world(self, base: &Spell) -> Option<Spell> {
        let mut s = base.clone();
        s.effect = match self {
            Self::Ascend => M::Ascend,
            Self::Descend => M::Descend,
            Self::Travel if s.destination != 0 => M::Travel,
            Self::Magic(f) => match f {
                Fx::Field(kind, t) => {
                    s.duration = t;
                    match kind {
                        FieldKind::Fire => M::Fire,
                        FieldKind::Poison => M::Venom,
                        FieldKind::Energy => M::Energy,
                        FieldKind::Barrier => M::Barrier,
                        FieldKind::Sleep => M::Slumber,
                    }
                }
                Fx::Dispel => M::Dispel,
                Fx::Blink => M::Blink,
                Fx::Unlock => M::Unlock,
                Fx::Seal => M::Seal,
                Fx::Unseal => M::Unseal,
                Fx::Vanish => M::Vanish,
                Fx::Locate => M::Locate,
                Fx::Expose(radius) => {
                    s.range = radius;
                    M::Reveal
                }
                Fx::BanishUndead {
                    damage,
                    radius,
                    turns,
                } => {
                    s.range = radius;
                    s.power = damage;
                    s.duration = turns;
                    M::TurnUndead
                }
                Fx::Summon { damage, turns, .. } => {
                    s.power = damage;
                    s.duration = turns;
                    M::Summon
                }
                Fx::Clone { damage, turns } => {
                    s.power = damage;
                    s.duration = turns;
                    M::Mirror
                }
                _ => return None,
            },
            _ => return None,
        };
        Some(s)
    }
}
