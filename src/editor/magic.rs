use super::*;
use crate::rpg_rules::encounter::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Field {
    previous: Option<Light>,
    map: usize,
    level: Level,
    p: Point,
    effect: Magic,
    remaining: u32,
    power: u32,
}
#[cfg(feature = "desktop")]
impl Field {
    pub fn valid(&self, p: &Project) -> bool {
        p.maps
            .get(self.map)
            .is_some_and(|m| m.has_level(self.level) && m.layer(self.level).contains_key(&self.p))
            && self.previous.is_none_or(|l| {
                l.tint < TINTS.len()
                    && (1.0..=10.).contains(&l.radius)
                    && (0.0..=2.).contains(&l.intensity)
            })
    }
}
impl Editor {
    pub(super) fn clear_ray(&self, from: Point, to: Point) -> bool {
        let dx = to[0] - from[0];
        let dz = to[1] - from[1];
        let n = 2 * dx.abs().max(dz.abs());
        (1..n).all(|i| {
            let t = i as f32 / n as f32;
            let q = [
                from[0] + (dx as f32 * t).round() as i32,
                from[1] + (dz as f32 * t).round() as i32,
            ];
            q == from || q == to || self.passable(q)
        })
    }

    pub(super) fn front(&self) -> Point {
        let [dx, dz] = self.camera.forward();
        [
            (self.camera.x + dx).round() as i32,
            (self.camera.y + dz).round() as i32,
        ]
    }
    pub(super) fn landing(&self, range: u32) -> Option<Point> {
        let [dx, dz] = self.camera.forward();
        let mut best = None;
        for n in 1..=range.clamp(1, 32) * 4 {
            let t = n as f32 * 0.25;
            let q = [
                (self.camera.x + dx * t).round() as i32,
                (self.camera.y + dz * t).round() as i32,
            ];
            if q == self.camera.point() {
                continue;
            }
            if !self.passable(q) || self.cells()[&q].object.is_some() {
                break;
            }
            best = Some(q);
        }
        best
    }
    pub(super) fn valid_destination(&self, id: Id) -> bool {
        self.arrival_in(id).is_some()
    }
    pub(super) fn arrival_in(&self, id: Id) -> Option<(Id, Arrival)> {
        let l = self.state.project.rules.catalogs.locations.get(&id)?;
        let m = &self.state.project.maps[self.state.project.index(l.map)?];
        let cells = m.layer(l.level);
        let point = cells
            .iter()
            .filter_map(|(&p, c)| {
                let distance = super::party::distance(l.point, p);
                (distance <= l.radius
                    && (c.wing.is_none() || cells[&opening::anchor(cells, p)].object.is_none())
                    && c.wall.is_none()
                    && c.gate.is_none()
                    && c.field != Some(Magic::Barrier)
                    && m.ground(l.level, p).walkable()
                    && !m.too_deep(l.level, p)
                    && m.cap(l.level, p, *c) - m.high(l.level, p, *c) >= HEADROOM
                    && !self.lib.tile_blocked(&self.state.project, c)
                    && c.object.is_none_or(|id| {
                        !self.lib.is_door(id) && self.lib.brush(id).sheet != "actors"
                    }))
                .then_some((distance, p))
            })
            .min()?
            .1;
        Some((
            l.map,
            Arrival {
                point,
                level: l.level,
                facing: 0,
            },
        ))
    }
    fn undead(&self, range: u32) -> Vec<(Point, Binding)> {
        let here = self.camera.point();
        self.cells()
            .iter()
            .filter_map(|(&p, c)| {
                let b = c.binding?;
                let a = self.state.project.rules.behaviors[&b.behavior].speaker?;
                (self.state.project.rules.actors[&a].profile.undead
                    && p[0].abs_diff(here[0]) + p[1].abs_diff(here[1]) <= range
                    && self.clear_ray(here, p))
                .then_some((p, b))
            })
            .collect()
    }
    pub(super) fn gust_target(&self, at: Point) -> Option<Point> {
        self.cells().get(&at)?.loose?;
        let here = self.camera.point();
        let q = [
            at[0] + (at[0] - here[0]).signum(),
            at[1] + (at[1] - here[1]).signum(),
        ];
        let c = self.cells().get(&q)?;
        (self.passable(q)
            && c.object.is_none()
            && c.field.is_none()
            && c.fixture.kind == setup::Type::None
            && c.gate.is_none()
            && c.light.is_none())
        .then_some(q)
    }
    pub(super) fn push_loose(&mut self, from: Point, to: Point) {
        let cells = self.cells_mut();
        let src = cells.get_mut(&from).unwrap();
        let Some(loose) = src.loose.take() else {
            return;
        };
        let icon = src.object.take();
        let light = if loose.lit { src.light.take() } else { None };
        let dest = cells.get_mut(&to).unwrap();
        dest.object = icon;
        dest.loose = Some(loose);
        dest.light = light;
    }
    pub(super) fn valid_spell_target(&self, id: Id, at: Point) -> bool {
        let Some(s) = self.state.project.rules.spells.get(&id) else {
            return false;
        };
        let script = self.state.project.script(scripts::Owner::Cast(id));
        self.target_matches(&script, s, at)
    }
    fn target_matches(&self, script: &scripts::Script, s: &Spell, at: Point) -> bool {
        use crate::rpg_rules::magic::Aim;
        if script.actions.len() == 1
            && script.actions.values().any(|a| {
                matches!(
                    a,
                    scripts::Action::Magic(crate::rpg_rules::magic::SpellEffect::Wind)
                )
            })
        {
            return self.gust_target(at).is_some();
        }
        if script.aim == Aim::Enemy
            && !self
                .cells()
                .get(&at)
                .and_then(|c| c.binding)
                .is_some_and(|b| {
                    self.state.project.rules.behaviors[&b.behavior]
                        .speaker
                        .is_some()
                })
        {
            return false;
        }
        if script.aim == Aim::Tile && !self.cells().contains_key(&at) {
            return false;
        }
        // Branches can have different target requirements. Recheck the
        // actual effect on the chosen path before committing it.
        if script.event.nodes.is_empty()
            && script.actions.len() == 1
            && let Some(effect) = script.actions.values().next().and_then(|a| a.world(s))
        {
            return self.valid_effect_target(&effect, at);
        }
        true
    }
    pub(super) fn valid_effect_target(&self, s: &Spell, at: Point) -> bool {
        match s.effect {
            Magic::Blink => {
                at != self.camera.point()
                    && self.passable(at)
                    && self.cells()[&at].object.is_none()
                    && self.clear_ray(self.camera.point(), at)
            }
            Magic::Strike
            | Magic::Drain
            | Magic::Rat
            | Magic::Poison
            | Magic::Fear
            | Magic::Confuse
            | Magic::Charm
            | Magic::Sleep => self
                .cells()
                .get(&at)
                .and_then(|c| c.binding)
                .is_some_and(|b| {
                    self.state.project.rules.behaviors[&b.behavior]
                        .speaker
                        .is_some()
                }),
            Magic::Dispel => self.playing.as_ref().is_some_and(|s| {
                s.adventure
                    .fields
                    .iter()
                    .any(|f| f.map == self.state.map && f.level == self.camera.level && f.p == at)
            }),
            Magic::Mirror
            | Magic::Energy
            | Magic::Summon
            | Magic::Barrier
            | Magic::Fire
            | Magic::Venom
            | Magic::Slumber => {
                at != self.camera.point()
                    && self.passable(at)
                    && self.cells().get(&at).is_some_and(|c| {
                        c.field.is_none()
                            && c.object.is_none()
                            && c.wall.is_none()
                            && c.gate.is_none()
                    })
            }
            Magic::Ascend | Magic::Descend => self.passable_at(
                self.camera
                    .level
                    .saturating_add(if s.effect == Magic::Ascend { 1 } else { -1 }),
                self.camera.point(),
            ),
            Magic::Vanish => self.cells().get(&at).is_some_and(|c| {
                c.object.is_some() && c.gate.is_none() && c.binding.is_none() && c.loose.is_none()
            }),
            Magic::Unseal => self.cells().get(&at).is_some_and(|c| c.fixture.sealed),
            Magic::Unlock => self.cells().get(&at).is_some_and(|c| {
                !c.fixture.sealed && c.object.is_some_and(|id| self.lib.is_door(id))
            }),
            Magic::TurnUndead => !self.undead(s.range).is_empty(),
            Magic::Seal => self
                .cells()
                .get(&at)
                .is_some_and(|c| c.gate.is_none() && c.object.is_some_and(|i| self.lib.is_door(i))),
            Magic::Travel => self.valid_destination(s.destination),
            _ => true,
        }
    }
    pub(super) fn magic_effect(&mut self, id: Id, p: Point) {
        let s = self.state.project.rules.spells[&id].clone();
        self.apply_magic(id, p, &s);
    }
    pub(super) fn apply_magic(&mut self, id: Id, p: Point, s: &Spell) {
        let duration = if s.duration == 0 { s.power } else { s.duration };
        match s.effect {
            Magic::Unseal => {
                if let Some(c) = self.cells_mut().get_mut(&p) {
                    c.fixture.sealed = false;
                }
            }
            Magic::TurnUndead => {
                for (q, b) in self.undead(s.range) {
                    let a = self.playing.as_mut().unwrap();
                    a.fixtures
                        .conditions
                        .entry(b.placement)
                        .or_default()
                        .insert(Condition::Fear, duration);
                    if self
                        .state
                        .project
                        .rules
                        .strike(b, &mut a.fixtures, &mut a.player, Some(s.power), 0)
                        .is_ok()
                    {
                        self.after_attack(q, b);
                    }
                }
            }
            Magic::Rat
            | Magic::Sleep
            | Magic::Poison
            | Magic::Fear
            | Magic::Charm
            | Magic::Confuse => {
                let condition = match s.effect {
                    Magic::Rat => Condition::Rat,
                    Magic::Sleep => Condition::Sleep,
                    Magic::Fear => Condition::Fear,
                    Magic::Poison => Condition::Poison,
                    Magic::Charm => Condition::Charm,
                    _ => Condition::Confused,
                };
                for (q, b) in self.local_bindings() {
                    if b.placement != Id::MAX
                        && q != p
                        && p[0].abs_diff(q[0]) + p[1].abs_diff(q[1]) <= s.radius
                        && self.state.project.rules.behaviors[&b.behavior]
                            .speaker
                            .is_some()
                        && self.clear_ray(p, q)
                    {
                        self.playing
                            .as_mut()
                            .unwrap()
                            .fixtures
                            .conditions
                            .entry(b.placement)
                            .or_default()
                            .insert(condition, duration);
                    }
                }
            }
            Magic::Strike | Magic::Drain => {
                let others = self
                    .local_bindings()
                    .into_iter()
                    .filter(|(q, b)| {
                        *q != p
                            && p[0].abs_diff(q[0]) + p[1].abs_diff(q[1]) <= s.radius
                            && self.state.project.rules.behaviors[&b.behavior]
                                .speaker
                                .is_some()
                            && b.placement != Id::MAX
                            && self.clear_ray(p, *q)
                    })
                    .collect::<Vec<_>>();
                for (q, b) in others {
                    let session = self.playing.as_mut().unwrap();
                    if self
                        .state
                        .project
                        .rules
                        .strike(
                            b,
                            &mut session.fixtures,
                            &mut session.player,
                            Some(s.power),
                            0,
                        )
                        .is_ok()
                    {
                        self.after_attack(q, b);
                    }
                }
            }
            Magic::Blink => {
                self.camera.x = p[0] as f32;
                self.camera.y = p[1] as f32;
            }
            Magic::Ascend => self.camera.level += 1,
            Magic::Descend => self.camera.level -= 1,
            Magic::Reveal => {
                let n = self
                    .cells()
                    .iter()
                    .filter(|(q, c)| {
                        party::distance(self.camera.point(), **q) <= s.range
                            && matches!(c.fixture.kind, setup::Type::Trap | setup::Type::Secret)
                            && !c.fixture.active
                    })
                    .count();
                self.message(format!("{n} traps or secrets on this floor"));
            }
            Magic::Locate => self.message(format!(
                "{} · floor {} · {:?}",
                self.map().name,
                self.camera.level,
                self.camera.point()
            )),
            Magic::Seal => {
                self.opened.remove(&(self.camera.level, p));
                if let Some(c) = self.cells_mut().get_mut(&p) {
                    c.fixture.sealed = true;
                }
            }
            Magic::Vanish => {
                if let Some(c) = self.cells_mut().get_mut(&p) {
                    c.object = None;
                    c.light = None;
                }
            }
            Magic::Summon | Magic::Mirror => {
                let q = p;
                let proj = &mut self.state.project;
                let actor = if s.effect == Magic::Mirror {
                    proj.rules.player
                } else {
                    proj.rules
                        .catalogs
                        .summon
                        .get(&id)
                        .copied()
                        .unwrap_or(proj.rules.player)
                };
                let Some(source) = proj.rules.actors.get(&actor) else {
                    return;
                };
                let icon = source.icon;
                let placement = proj.next_placement;
                let Some(next) = placement.checked_add(1) else {
                    return;
                };
                let Some(behavior) = proj
                    .rules
                    .behaviors
                    .keys()
                    .next_back()
                    .copied()
                    .unwrap_or(0)
                    .checked_add(1)
                else {
                    return;
                };
                proj.next_placement = next;
                proj.rules.behaviors.insert(
                    behavior,
                    Behavior {
                        owner: None,
                        prompt: "Guardian".into(),
                        speaker: Some(actor),
                        events: Default::default(),
                    },
                );
                let c = self.cells_mut().get_mut(&q).unwrap();
                c.object = Some(icon);
                c.binding = Some(Binding {
                    placement,
                    behavior,
                });
                let a = self.playing.as_mut().unwrap();
                a.fixtures.conjured.insert(placement);
                a.adventure.summons.insert(placement, duration);
                a.adventure.summon_power.insert(placement, s.power);
                a.fixtures.reactions.insert(placement, Reaction::Friendly);
            }
            Magic::Dispel => {
                let level = self.camera.level;
                let map = self.state.map;
                let fields = std::mem::take(&mut self.playing.as_mut().unwrap().adventure.fields);
                for f in fields {
                    if f.level == level && f.map == map && f.p == p {
                        if let Some(c) = self.cells_mut().get_mut(&f.p) {
                            c.field = None;
                            c.light = f.previous;
                        }
                    } else {
                        self.playing.as_mut().unwrap().adventure.fields.push(f);
                    }
                }
            }
            effect @ (Magic::Energy
            | Magic::Fire
            | Magic::Venom
            | Magic::Slumber
            | Magic::Barrier) => {
                let center = p;
                let mut spots = vec![];
                for n in -(s.radius.min(8) as i32)..=s.radius.min(8) as i32 {
                    let q = if self.camera.forward()[0].abs() > 0.7 {
                        [center[0], center[1] + n]
                    } else {
                        [center[0] + n, center[1]]
                    };
                    if self.passable(q)
                        && self.cells()[&q].field.is_none()
                        && self.clear_ray(center, q)
                        && self.cells()[&q].object.is_none()
                        && q != self.camera.point()
                    {
                        spots.push(q)
                    }
                }
                for q in spots {
                    let previous = self.cells()[&q].light;
                    self.playing.as_mut().unwrap().adventure.fields.push(Field {
                        previous,
                        map: self.state.map,
                        level: self.camera.level,
                        p: q,
                        effect,
                        remaining: duration,
                        power: s.power,
                    });
                }
            }
            _ => (),
        }
        self.render_fields();
    }
    fn render_fields(&mut self) {
        let fields = self.playing.as_ref().unwrap().adventure.fields.clone();
        for f in fields {
            if let Some(c) = self.state.project.maps[f.map]
                .layer_mut(f.level)
                .get_mut(&f.p)
            {
                c.field = Some(f.effect);
                c.light = Some(Light {
                    radius: 2.,
                    intensity: 0.9,
                    tint: if f.effect == Magic::Fire { 0 } else { 1 },
                    ..Default::default()
                });
            }
        }
    }
    pub(super) fn tick_magic(&mut self) {
        let here = self.camera.point();
        let level = self.camera.level;
        let session = self.playing.as_mut().unwrap();
        let turn = u64::from(session.adventure.steps);
        let timed = &mut session.adventure.timed;
        if timed.ward_until != 0 && turn > timed.ward_until {
            session.player.shield = 0;
            timed.ward_until = 0;
        }
        if let Some((_, skip)) = &mut timed.haste {
            *skip = !*skip;
        }
        let mut hits = Vec::new();
        let mut allies = Vec::new();
        for (&p, c) in self.state.project.maps[self.state.map].layer(level) {
            if let Some(b) = c.binding
                && session.adventure.summons.contains_key(&b.placement)
            {
                allies.push((p, b));
            }
        }
        if session.player.conditions.contains_key(&Condition::Poison) {
            session.player.damage(1);
        }
        for f in &mut session.adventure.fields {
            if f.map == self.state.map && f.level == level {
                if f.p == here {
                    match f.effect {
                        Magic::Energy | Magic::Fire => session.player.damage(f.power),
                        Magic::Venom => {
                            session.player.conditions.insert(Condition::Poison, 5);
                        }
                        Magic::Slumber => {
                            session.player.conditions.insert(Condition::Sleep, 3);
                        }
                        _ => (),
                    }
                }
                if let Some(b) = self.state.project.maps[f.map]
                    .layer(level)
                    .get(&f.p)
                    .and_then(|c| c.binding)
                {
                    match f.effect {
                        Magic::Energy | Magic::Fire => hits.push((f.p, b, f.power)),
                        Magic::Venom | Magic::Slumber => {
                            session
                                .fixtures
                                .conditions
                                .entry(b.placement)
                                .or_default()
                                .insert(
                                    if f.effect == Magic::Venom {
                                        Condition::Poison
                                    } else {
                                        Condition::Sleep
                                    },
                                    4,
                                );
                        }
                        _ => (),
                    }
                }
            }
            f.remaining = f.remaining.saturating_sub(1);
            if f.remaining == 0
                && let Some(c) = self.state.project.maps[f.map]
                    .layer_mut(f.level)
                    .get_mut(&f.p)
            {
                c.light = f.previous;
                c.field = None;
            }
        }
        session.adventure.fields.retain(|f| f.remaining != 0);
        for (&q, c) in self.state.project.maps[self.state.map].layer(level) {
            if let Some(b) = c.binding
                && session
                    .fixtures
                    .conditions
                    .get(&b.placement)
                    .is_some_and(|states| states.contains_key(&Condition::Poison))
            {
                hits.push((q, b, 1))
            }
        }
        let decay = |_: &Condition, v: &mut u32| {
            *v = v.saturating_sub(1);
            *v != 0
        };
        session.player.conditions.retain(decay);
        if !session.player.conditions.contains_key(&Condition::Haste) {
            session.adventure.timed.haste = None;
        }
        session
            .adventure
            .companion_conditions
            .retain(|_, conditions| {
                conditions.retain(decay);
                !conditions.is_empty()
            });
        for states in session.fixtures.conditions.values_mut() {
            states.retain(decay);
        }
        for (p, b) in allies {
            let n = session.adventure.summons.get_mut(&b.placement).unwrap();
            *n = n.saturating_sub(1);
            if *n == 0 {
                session.fixtures.conjured.remove(&b.placement);
                session.adventure.summons.remove(&b.placement);
                session.adventure.summon_power.remove(&b.placement);
                if let Some(c) = self.state.project.maps[self.state.map]
                    .layer_mut(level)
                    .get_mut(&p)
                {
                    c.object = None;
                    c.binding = None;
                }
            } else {
                let power = session
                    .adventure
                    .summon_power
                    .get(&b.placement)
                    .copied()
                    .unwrap_or(3);
                for (&q, c) in self.state.project.maps[self.state.map].layer(level) {
                    if let Some(b) = c.binding
                        && p[0].abs_diff(q[0]) + p[1].abs_diff(q[1]) < 4
                        && self.state.project.rules.behaviors[&b.behavior]
                            .speaker
                            .is_some_and(|id| {
                                session
                                    .fixtures
                                    .reactions
                                    .get(&b.placement)
                                    .copied()
                                    .unwrap_or(self.state.project.rules.actors[&id].reaction)
                                    == Reaction::Hostile
                            })
                    {
                        hits.push((q, b, power));
                        break;
                    }
                }
            }
        }
        if session.player.hp == 0 {
            self.broadcast(Trigger::Death);
            return;
        }
        for (p, b, n) in hits {
            let s = self.playing.as_mut().unwrap();
            if self
                .state
                .project
                .rules
                .strike(b, &mut s.fixtures, &mut s.player, Some(n), 0)
                .is_ok()
                && s.fixtures.hp.get(&b.placement) == Some(&0)
            {
                self.after_attack(p, b);
            }
        }
    }
}

impl Editor {
    pub(super) fn in_spell_range(&self, s: &Spell, p: Point) -> bool {
        let here = self.camera.point();
        let range = if s.range == 0 { 2 } else { s.range.min(32) };
        let delta = [p[0] as f32 - self.camera.x, p[1] as f32 - self.camera.y];
        let [x, z] = self.camera.forward();
        let depth = delta[0] * x + delta[1] * z;
        here != p
            && super::party::distance(here, p) <= range
            && depth > 0.1
            && (delta[1] * x - delta[0] * z).abs() < depth * 0.8
            && self.clear_ray(here, p)
    }
    pub(super) fn spell_targets(&self, id: Id) -> Vec<Point> {
        let Some(s) = self.state.project.rules.spells.get(&id) else {
            return vec![];
        };
        let here = self.camera.point();
        let script = self.state.project.script(scripts::Owner::Cast(id));
        let mut v = self
            .cells()
            .keys()
            .copied()
            .filter(|&p| self.in_spell_range(s, p) && self.target_matches(&script, s, p))
            .collect::<Vec<_>>();
        v.sort_by_key(|&p| (super::party::distance(p, here), p));
        v
    }
}
