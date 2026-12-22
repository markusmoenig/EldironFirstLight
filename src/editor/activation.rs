//! Resolve a single use or cast against a draft. No map edits, audio, UI
//! notifications or secondary encounters escape before the payment succeeds.
use super::{
    scripts::{Action as Card, Owner, Script},
    *,
};
use crate::rpg_rules::{
    activation::{self, Step as Flow},
    actor,
    behavior::{self, Output},
    encounter::{
        Binding, Condition, Effect, Error, Fixtures, Id, ItemKind, Kind, Player, Report, Rules,
        Spell, Step,
    },
    inventory,
    magic::{Aim, EnemySpell as Enemy, MemberSpell as Member, PartyMagic, SpellEffect as Fx},
    shared::Shared,
    spell,
};

#[derive(Clone)]
struct Draft {
    player: Shared<Player>,
    fixtures: Shared<Fixtures>,
    timed: PartyMagic,
    companion_conditions: Shared<BTreeMap<Id, BTreeMap<Condition, u32>>>,
    seed: u32,
    report: Report,
    world: Vec<(Id, Point, Spell)>,
    hits: BTreeMap<Point, Binding>,
    revived: bool,
    gust: Option<(Point, Point)>,
}
struct Call<'a> {
    editor: &'a Editor,
    owner: Owner,
    script: &'a Script,
    rules: &'a Rules,
    caster: Id,
    recipient: Id,
    point: Point,
    minute: u16,
    turn: u64,
}

impl Editor {
    // A cast in an encounter sees the inventory at that point in the path.
    // Hold map writes until the entire event commits, including any replies.
    pub(super) fn scripted_event(&mut self, req: &adventure::Request) -> Result<Report, String> {
        let rules = &self.state.project.rules;
        let a = &self.playing.as_ref().unwrap().adventure;
        let turn = u64::from(a.steps);
        let mut pending = Draft {
            player: Default::default(),
            fixtures: Default::default(),
            timed: a.timed.clone(),
            seed: a.seed,
            companion_conditions: a.companion_conditions.clone(),
            report: Report::default(),
            world: vec![],
            hits: Default::default(),
            revived: false,
            gust: None,
        };
        let s = self.playing.as_mut().unwrap();
        let mut player = std::mem::take(&mut s.player);
        let mut fixtures = s.fixtures.clone();
        let mut issue = None;
        let result = rules.execute_with_cast(
            req.binding,
            req.trigger,
            &req.ctx,
            &mut fixtures,
            &mut player,
            |id, p, w| {
                let owner = Owner::Cast(id);
                let script = self.state.project.script(owner);
                if self.state.project.aimed(id)
                    && (!self.in_spell_range(&rules.spells[&id], req.at)
                        || !self.valid_spell_target(id, req.at))
                {
                    return Err(Error::Target);
                }
                pending.player = std::mem::take(p).into();
                pending.fixtures = std::mem::take(w).into();
                let call = Call {
                    editor: self,
                    rules,
                    script: &script,
                    owner,
                    caster: 0,
                    recipient: 0,
                    point: req.at,
                    minute: req.ctx.minute,
                    turn,
                };
                if let Err(reason) = call.run(&mut pending) {
                    issue = Some(reason);
                    return Err(Error::Invalid);
                }
                *p = std::mem::take(&mut pending.player).into_inner();
                *w = std::mem::take(&mut pending.fixtures).into_inner();
                Ok(std::mem::take(&mut pending.report))
            },
        );
        let s = self.playing.as_mut().unwrap();
        s.player = player;
        s.fixtures = fixtures;
        let report =
            result.map_err(|e| issue.unwrap_or_else(|| adventure::error_message(e, rules)))?;
        if report.question.is_none()
            && report.effects.iter().all(|effect| match effect {
                Effect::Destination(id) => self.valid_destination(*id),
                _ => true,
            })
        {
            let a = &mut self.playing.as_mut().unwrap().adventure;
            a.timed = pending.timed;
            a.seed = pending.seed;
            a.companion_conditions = pending.companion_conditions;
            if let Some((from, to)) = pending.gust {
                self.push_loose(from, to);
            }
            for (id, q, spell) in pending.world {
                self.apply_magic(id, q, &spell);
            }
            for (q, b) in pending.hits {
                if b != req.binding {
                    self.after_attack(q, b);
                }
            }
            if pending.revived {
                self.broadcast(crate::rpg_rules::encounter::Trigger::Resurrection);
            }
        }
        Ok(report)
    }
    pub(super) fn run_activation(
        &mut self,
        owner: Owner,
        caster: Id,
        recipient: Id,
        point: Point,
    ) -> Result<(), String> {
        let proj = &self.state.project;
        let rules = &proj.rules;
        match owner {
            Owner::Cast(id) => {
                let spell = rules.spells.get(&id).ok_or("Unknown spell")?;
                if proj.aimed(id)
                    && (!self.in_spell_range(spell, point) || !self.valid_spell_target(id, point))
                {
                    return Err("No valid target in reach".into());
                }
            }
            Owner::Use(id) if !rules.items.contains_key(&id) => return Err("Unknown item".into()),
            _ => (),
        }
        let script = proj.script(owner);
        script.validate(owner, rules)?;
        let recipient = if script.aim == Aim::Party {
            recipient
        } else {
            caster
        };
        let s = self.playing.as_mut().ok_or("Not playing")?;
        let minute = s.clock.minute_at(self.start.elapsed().as_millis() as u64) as u16;
        let turn = u64::from(s.adventure.steps);
        // Keep the fixture snapshot available to spatial queries. A rejected
        // path returns the original player and fixture allocations unchanged.
        let mut draft = Draft {
            player: std::mem::take(&mut s.player).into(),
            fixtures: s.fixtures.clone(),
            companion_conditions: s.adventure.companion_conditions.clone(),
            timed: s.adventure.timed.clone(),
            seed: s.adventure.seed,
            report: Default::default(),
            world: vec![],
            hits: Default::default(),
            revived: false,
            gust: None,
        };
        let call = Call {
            editor: self,
            owner,
            script: &script,
            rules,
            caster,
            recipient,
            point,
            minute,
            turn,
        };
        let result = call.run(&mut draft);
        let s = self.playing.as_mut().unwrap();
        s.player = draft.player.into_inner();
        s.fixtures = draft.fixtures;
        result?;
        s.adventure.seed = draft.seed;
        s.adventure.timed = draft.timed;
        s.adventure.companion_conditions = draft.companion_conditions;
        let binding = self.state.project.maps[self.state.map]
            .layer(self.camera.level)
            .get(&point)
            .and_then(|c| c.binding);
        if let Owner::Cast(id) = owner {
            let actor = if caster == 0 { s.player.actor } else { caster };
            let motion = direction::Motion::new(rules.actors[&actor].icon, direction::Act::Cast);
            if caster == 0 {
                s.adventure.motion = Some(motion)
            } else {
                s.adventure.companion_motion.insert(caster, motion);
            }
            if !draft.hits.is_empty() {
                s.adventure.bolt = Some((point, id, Instant::now()));
            }
            if draft.report.message.is_empty() {
                draft.report.message = rules.spells[&id].name.clone();
            }
        }
        self.apply_report(point, binding, draft.report);
        if let Some((from, to)) = draft.gust {
            self.push_loose(from, to);
        }
        for (id, q, effect) in draft.world {
            self.apply_magic(id, q, &effect);
        }
        if draft.revived {
            self.broadcast(crate::rpg_rules::encounter::Trigger::Resurrection);
        }
        for (q, b) in draft.hits {
            self.after_attack(q, b);
        }
        Ok(())
    }
}

impl Call<'_> {
    fn run(&self, draft: &mut Draft) -> Result<(), String> {
        let script = self.script;
        let rules = self.rules;
        activation::run(
            draft,
            |port| behavior::wire(&script.event.wires, port).map(|w| w.to),
            |d| self.cost(d, false),
            |d, node| self.step(d, node),
            |d| {
                let Owner::Use(id) = self.owner else {
                    return Err("Choose an item".into());
                };
                d.report.message = rules
                    .use_item(id, &mut d.player)
                    .map_err(|e| adventure::error_message(e, rules))?;
                Ok(())
            },
            |d| self.cost(d, true),
            None,
        )
    }

    fn cost(&self, d: &mut Draft, pay: bool) -> Result<(), String> {
        let error = |e| adventure::error_message(e, self.rules);
        let p = &*d.player;
        match self.owner {
            Owner::Use(id) => {
                let consumable = matches!(
                    self.rules.items[&id].kind,
                    ItemKind::Food | ItemKind::Potion | ItemKind::Mana
                );
                if !pay && (p.hp == 0 || !p.inventory.contains_key(&id)) {
                    return Err(error(Error::MissingItem(id)));
                }
                if pay && consumable {
                    d.player.remove(id, 1).map_err(error)?
                }
            }
            Owner::Cast(id) => {
                let s = &self.rules.spells[&id];
                let (hp, mp, xp, known) = if self.caster == 0 {
                    (p.hp, p.mp, p.xp, &p.spells)
                } else {
                    let c = p.companions.get(&self.caster).ok_or("Unknown caster")?;
                    (c.hp, c.mp, c.xp, &c.spells)
                };
                if !known.contains(&id) {
                    return Err(error(Error::UnknownSpell));
                }
                if !pay
                    && hp == 0
                    && !(self.recipient == self.caster
                        && self
                            .script
                            .actions
                            .values()
                            .any(|a| matches!(a, Card::Magic(Fx::Member(Member::Revive)))))
                {
                    return Err(error(Error::Target));
                }
                if self.recipient != 0 && !p.companions.contains_key(&self.recipient) {
                    return Err(error(Error::Target));
                }
                let stacks = spell::payment(
                    actor::level(xp),
                    mp,
                    s.level,
                    s.mana,
                    &s.reagents,
                    &p.inventory,
                    |key| key,
                )
                .map_err(|e| error(Error::Cost(e)))?;
                if pay {
                    for (item, n) in stacks {
                        d.player.remove(item, n).map_err(error)?
                    }
                    if self.caster == 0 {
                        d.player.mp -= s.mana
                    } else {
                        d.player.companions.get_mut(&self.caster).unwrap().mp -= s.mana
                    }
                }
            }
        }
        Ok(())
    }
    fn step(&self, d: &mut Draft, node: Id) -> Result<Flow, String> {
        if let Some(&card) = self.script.actions.get(&node) {
            match card {
                Card::Cancel => {
                    return Ok(Flow::Cancel(
                        self.script
                            .event
                            .settings
                            .get(&node)
                            .map_or_else(String::new, |s| s.name.clone()),
                    ));
                }
                Card::BuiltIn => return Ok(Flow::BuiltIn),
                Card::Travel
                    if self
                        .script
                        .event
                        .settings
                        .get(&node)
                        .is_some_and(|s| s.location != 0) =>
                {
                    let destination = self.script.event.settings[&node].location;
                    if !self.editor.valid_destination(destination) {
                        return Err("No valid destination".into());
                    }
                    d.report.effects.push(Effect::Destination(destination));
                }
                _ => self.effect(d, card)?,
            }
            return Ok(Flow::Continue(Output::Next));
        }
        let e = &self.script.event;
        let step = e.nodes.get(&node).ok_or("Missing action")?;
        let test = |v| Ok(Flow::Continue(Output::branch(v)));
        let error = |e| adventure::error_message(e, self.rules);
        let p = &mut d.player;
        match step {
            Step::HasItem { item } => return test(p.inventory.contains_key(item)),
            Step::TakeItem { item } => p.remove(*item, 1).map_err(error)?,
            Step::GiveItem { item, count } => {
                inventory::give(&mut p.inventory, *item, *count as usize)
                    .map_err(|_| error(Error::Overflow))?;
            }
            Step::Say(line) => {
                d.report.lines.push(line.clone());
                d.report.message = line.clone();
            }
            Step::Op(op) => {
                use Kind::*;
                let cfg = e.settings.get(&node).cloned().unwrap_or_default();
                let key = &op.key;
                let n = op.value as u32;
                let hour = i32::from(self.minute / 60);
                match op.kind {
                    Blocking | Hide => {
                        let b = self
                            .editor
                            .cells()
                            .get(&self.point)
                            .and_then(|c| c.binding)
                            .ok_or("Choose a placed object")?;
                        if op.kind == Hide {
                            d.fixtures.hidden.insert(b.placement);
                        } else if n == 2 {
                            d.fixtures.blocking.remove(&b.placement);
                        } else {
                            d.fixtures.blocking.insert(b.placement, n != 0);
                        }
                    }
                    Always => return test(true),
                    Missing => return test(!p.inventory.contains_key(&n)),
                    Active => return test(p.quests.contains_key(key)),
                    Complete => return test(p.completed.contains(key)),
                    Flag => return test(p.flags.contains(key)),
                    Set => {
                        p.flags.insert(key.clone());
                    }
                    Clear => {
                        p.flags.remove(key);
                    }
                    Gold => p.gold = p.gold.checked_add(n).ok_or("Gold overflow")?,
                    Xp => p.xp = p.xp.checked_add(n).ok_or("XP overflow")?,
                    Attribute => {
                        return test(
                            i32::from(p.stats(&self.rules.actors[&p.actor])[op.extra as usize])
                                >= op.value,
                        );
                    }
                    Chance => {
                        d.seed = d.seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        return test((d.seed >> 8) % 100 < n);
                    }
                    Hours => {
                        return test(if op.value < op.extra {
                            (op.value..op.extra).contains(&hour)
                        } else {
                            hour >= op.value || hour < op.extra
                        });
                    }
                    Time => {
                        return test(
                            n == match hour {
                                6..=17 => 0,
                                18..=20 => 1,
                                _ => 2,
                            },
                        );
                    }
                    Property | Modify => {
                        let b = self
                            .editor
                            .cells()
                            .get(&self.point)
                            .and_then(|c| c.binding)
                            .unwrap_or(Binding {
                                placement: 0,
                                behavior: 0,
                            });
                        let old = cfg.read(self.rules, p, &d.fixtures, b, self.minute, key);
                        if op.kind == Property {
                            return test(old.is_some_and(|v| cfg.compare.test(v, op.value)));
                        }
                        let cap = p.stats(&self.rules.actors[&p.actor])[2];
                        let max = self
                            .rules
                            .behaviors
                            .get(&b.behavior)
                            .and_then(|e| e.speaker)
                            .map_or(0, |a| 10 + u32::from(self.rules.actors[&a].attributes[0]));
                        cfg.write(
                            p,
                            &mut d.fixtures,
                            b.placement,
                            key,
                            old.ok_or("Missing property")?,
                            op.value,
                            [max, cap.into()],
                        )
                        .map_err(error)?;
                    }
                    Sound => d.report.effects.push(if cfg.cue == 0 {
                        Effect::Sound(n as u8)
                    } else {
                        Effect::Tone(cfg.cue)
                    }),
                    _ => return Err("Unsupported activation node".into()),
                }
            }
            _ => return Err("Unsupported activation node".into()),
        }
        Ok(Flow::Continue(Output::Next))
    }

    fn effect(&self, d: &mut Draft, card: Card) -> Result<(), String> {
        use Card::*;
        let binding = self.editor.cells().get(&self.point).and_then(|c| c.binding);
        let error = |e| adventure::error_message(e, self.rules);
        let p = &mut *d.player;
        if let Owner::Cast(id) = self.owner {
            let base = &self.rules.spells[&id];
            if let Some(s) = card.world(base) {
                if !self.editor.valid_effect_target(&s, self.point) {
                    return Err("No valid target in reach".into());
                }
                match card {
                    Travel => d.report.effects.push(Effect::Destination(s.destination)),
                    Magic(Fx::Unlock) => {
                        if let Some(b) = binding {
                            d.fixtures.unlocked.insert(b.placement);
                        }
                        d.report.effects.push(Effect::Open);
                    }
                    Magic(Fx::Summon { .. } | Fx::Clone { .. }) => {
                        let count = if let Magic(Fx::Summon { count, .. }) = card {
                            count
                        } else {
                            1
                        };
                        let mut cells = self
                            .editor
                            .cells()
                            .keys()
                            .copied()
                            .filter(|&q| {
                                party::distance(self.point, q) <= 2
                                    && self.editor.clear_ray(self.point, q)
                                    && self.editor.valid_effect_target(&s, q)
                                    && !d.world.iter().any(|(_, p, _)| *p == q)
                            })
                            .collect::<Vec<_>>();
                        cells.sort_by_key(|&q| (party::distance(self.point, q), q));
                        let proj = &self.editor.state.project;
                        let need = d.world.len() as u32 + count;
                        if cells.len() < count as usize
                            || proj.next_placement.checked_add(need).is_none()
                            || proj
                                .rules
                                .behaviors
                                .keys()
                                .next_back()
                                .copied()
                                .unwrap_or(0)
                                .checked_add(need)
                                .is_none()
                        {
                            return Err("No space for summons".into());
                        }
                        for q in cells.into_iter().take(count as usize) {
                            d.world.push((id, q, s.clone()));
                        }
                    }
                    _ => {
                        if matches!(card, Magic(Fx::Expose(_))) {
                            p.conditions.insert(Condition::Sight, base.duration.max(1));
                        }
                        d.world.push((id, self.point, s));
                    }
                }
                return Ok(());
            }
        }
        if let Magic(f) = card
            && d.timed.apply(f, self.turn, self.caster as usize)
        {
            // Use the shared deadlines. The player also carries the visible
            // remaining counts for the journal and the existing room protocol.
            let left = |end: u64| end.saturating_sub(self.turn).min(u64::from(u32::MAX)) as u32;
            match f {
                Fx::Light(_) => {
                    p.light = p
                        .light
                        .saturating_add(left(d.timed.light_until).saturating_sub(1));
                    d.timed.light_until = self.turn + u64::from(p.light) + 1;
                }
                Fx::Ward(_) => p.shield = p.shield.saturating_add(left(d.timed.ward_until)),
                Fx::Haste => {
                    p.conditions.insert(Condition::Haste, self.base_duration());
                }
                Fx::TimeStop(_) => {
                    p.conditions
                        .insert(Condition::Frozen, left(d.timed.stop_until));
                }
                Fx::Survey(_) => {
                    p.conditions.insert(
                        Condition::Survey,
                        left(d.timed.survey_until).saturating_sub(1),
                    );
                }
                Fx::XRay(_) => {
                    p.conditions
                        .insert(Condition::Sight, left(d.timed.xray_until));
                }
                _ => (),
            }
            return Ok(());
        }
        match card {
            Magic(Fx::Wind) => {
                if d.gust.is_some() {
                    return Err("Push once per cast".into());
                }
                d.gust = Some((
                    self.point,
                    self.editor
                        .gust_target(self.point)
                        .ok_or("Choose a loose item with space behind it")?,
                ));
            }
            Recall | Travel => d.report.effects.push(Effect::Recall),
            Magic(Fx::Nullify) => {
                p.conditions.clear();
                p.shield = 0;
                p.tint = None;
                p.light = 0;
                d.timed = Default::default();
                d.fixtures.conditions.clear();
                d.report
                    .effects
                    .push(Effect::ClearVisual(Default::default()));
            }
            Magic(Fx::Condition(kind, radius, turns)) => {
                let condition = match kind {
                    Enemy::Shrink => Condition::Rat,
                    Enemy::Confuse => Condition::Confused,
                    Enemy::Sleep => Condition::Sleep,
                    Enemy::Fear => Condition::Fear,
                    Enemy::Charm => Condition::Charm,
                    Enemy::Poison => Condition::Poison,
                };
                for (_, b) in self.foes(radius)? {
                    d.fixtures
                        .conditions
                        .entry(b.placement)
                        .or_default()
                        .insert(condition, turns);
                }
            }
            Damage(n) if self.script.aim != Aim::Enemy => {
                if self.recipient == 0 {
                    p.damage(n)
                } else {
                    let c = p
                        .companions
                        .get_mut(&self.recipient)
                        .ok_or("Unknown party member")?;
                    c.hp = c.hp.saturating_sub(n)
                }
            }
            Damage(n) | Magic(Fx::Strike { damage: n, .. } | Fx::Drain(n)) => {
                let radius = if let Magic(Fx::Strike { radius, .. }) = card {
                    radius
                } else {
                    0
                };
                for (q, b) in self.foes(radius)? {
                    let message = self
                        .rules
                        .strike(b, &mut d.fixtures, p, Some(n), 0)
                        .map_err(error)?;
                    if q == self.point {
                        d.report.message = message
                    }
                    d.hits.insert(q, b);
                }
                if matches!(card, Magic(Fx::Drain(_))) {
                    if self.caster == 0 {
                        actor::heal(&mut p.hp, actor::max_hp(p.xp), n);
                    } else if let Some(c) = p.companions.get_mut(&self.caster) {
                        actor::heal(&mut c.hp, actor::max_hp(c.xp), n);
                    }
                }
            }
            Heal(_) | Mana(_) | Cleanse | Magic(Fx::Member(_)) => {
                let actor = if self.recipient == 0 {
                    p.actor
                } else {
                    self.recipient
                };
                let cap = if self.recipient == 0 {
                    p.stats(&self.rules.actors[&actor])[2]
                } else {
                    self.rules.actors[&actor].attributes[2]
                };
                let (hp, mp, xp) = if self.recipient == 0 {
                    (&mut p.hp, &mut p.mp, p.xp)
                } else {
                    let c = p
                        .companions
                        .get_mut(&self.recipient)
                        .ok_or("Unknown party member")?;
                    (&mut c.hp, &mut c.mp, c.xp)
                };
                let max = actor::max_hp(xp);
                if (*hp == 0) != matches!(card, Magic(Fx::Member(Member::Revive))) {
                    return Err(error(Error::Target));
                }
                match card {
                    Heal(n) => {
                        if actor::heal(hp, max, n) == 0 {
                            return Err(error(Error::Full));
                        }
                    }
                    Mana(n) => {
                        if actor::heal(mp, cap.into(), n) == 0 {
                            return Err(error(Error::Full));
                        }
                    }
                    Magic(Fx::Member(Member::Revive)) => {
                        *hp = self.base_power().min(max);
                        if self.recipient == 0 {
                            p.conditions.clear();
                            d.revived = true;
                        }
                    }
                    _ => {
                        let conditions = if self.recipient == 0 {
                            &mut p.conditions
                        } else {
                            d.companion_conditions.entry(self.recipient).or_default()
                        };
                        match card {
                            Magic(Fx::Member(Member::Invisible(t))) => {
                                conditions.insert(Condition::Invisible, t);
                            }
                            Cleanse => {
                                if conditions.remove(&Condition::Poison).is_none() {
                                    return Err(error(Error::Target));
                                }
                            }
                            Magic(Fx::Member(Member::Wake)) => {
                                if conditions.remove(&Condition::Sleep).is_none() {
                                    return Err(error(Error::Target));
                                }
                            }
                            _ => return Err(error(Error::Invalid)),
                        }
                    }
                }
            }
            _ => return Err("Invalid action".into()),
        }
        Ok(())
    }
    fn base_duration(&self) -> u32 {
        if let Owner::Cast(id) = self.owner {
            let s = &self.rules.spells[&id];
            if s.duration != 0 {
                return s.duration;
            }
        }
        self.base_power()
    }
    fn base_power(&self) -> u32 {
        match self.owner {
            Owner::Cast(id) => self.rules.spells[&id].power,
            Owner::Use(id) => self.rules.items[&id].power,
        }
    }
    fn foes(&self, radius: u32) -> Result<Vec<(Point, Binding)>, String> {
        let mut targets = Vec::new();
        for (q, b) in self.editor.local_bindings() {
            if b.placement != Id::MAX
                && party::distance(q, self.point) <= radius
                && self.rules.behaviors[&b.behavior].speaker.is_some()
                && self.editor.clear_ray(self.point, q)
            {
                targets.push((q, b))
            }
        }
        if !targets.iter().any(|(q, _)| *q == self.point) {
            return Err("Choose an enemy".into());
        }
        Ok(targets)
    }
}
