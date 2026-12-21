//! A travelling companion belongs to a player. Its position never replaces a map binding.
use super::*;
use crate::rpg_rules::encounter::*;
pub(super) fn distance(a: Point, b: Point) -> u32 {
    a[0].abs_diff(b[0]).saturating_add(a[1].abs_diff(b[1]))
}
impl Editor {
    pub(super) fn advance_companions(&mut self) {
        let here = self.camera.point();
        let map = self.map().id;
        let level = self.camera.level;
        let mut occupied = BTreeSet::new();
        let ids = self
            .playing
            .as_ref()
            .unwrap()
            .player
            .companions
            .keys()
            .copied()
            .collect::<Vec<_>>();
        for id in ids {
            let s = self.playing.as_ref().unwrap();
            let c = &s.player.companions[&id];
            if c.hp == 0 {
                continue;
            }
            let prior = c
                .position
                .filter(|&(m, l, _)| m == map && l == level)
                .map(|v| v.2);
            if c.order == Order::Hold && prior.is_none() && c.position.is_some() {
                continue;
            }
            let mut q = prior;
            if c.order != Order::Hold
                && let Some(p) = prior.filter(|&p| distance(p, here) > 1)
            {
                q = self.next_step(p, here, here).or(Some(p));
            }
            if q.is_none_or(|p| {
                p == here
                    || occupied.contains(&p)
                    || !self.passable(p)
                    || self.cells()[&p].object.is_some()
            }) {
                q = DIRECTIONS
                    .into_iter()
                    .map(|[x, z]| [here[0] + x, here[1] + z])
                    .find(|p| !occupied.contains(p) && self.npc_can_step(here, *p, here));
            }
            let Some(q) = q else { continue };
            occupied.insert(q);
            let rules = &self.state.project.rules;
            let a = &rules.actors[&id];
            let weapon = c.equipped.weapon.and_then(|i| rules.items.get(&i));
            let reach = weapon.map_or(1, |i| i.goods.reach.max(1));
            let dmg = weapon
                .map_or(2, |i| i.power)
                .saturating_add(u32::from(a.attributes[0]) / 4);
            let heal = c.order == Order::Assist
                && s.player.hp < crate::rpg_rules::actor::max_hp(s.player.xp) / 2
                && c.spells
                    .iter()
                    .any(|i| rules.spells[i].effect == Magic::Heal);
            let spell = c
                .spells
                .iter()
                .copied()
                .find(|i| rules.spells[i].effect == Magic::Heal);
            let state = &mut self.playing.as_mut().unwrap().adventure;
            if let Some(old) = prior.filter(|&old| old != q) {
                state.headings.insert(id, direction::towards(old, q));
                state
                    .companion_motion
                    .insert(id, direction::Motion::new(a.icon, direction::Act::Walk));
            } else if prior.is_none() {
                state.headings.insert(id, direction::towards(q, here));
            }
            self.playing
                .as_mut()
                .unwrap()
                .player
                .companions
                .get_mut(&id)
                .unwrap()
                .position = Some((map, level, q));
            if heal
                && let Some(spell) = spell
                && self.cast_party(spell, id, 0, None, false).is_ok()
            {
                continue;
            }
            self.ally_attack(q, 0, reach, dmg);
            if self.playing.as_ref().unwrap().modal() || self.map().id != map {
                break;
            }
        }
    }
    pub(super) fn ally_attack(&mut self, from: Point, exclude: Id, reach: u32, power: u32) -> bool {
        let s = self.playing.as_ref().unwrap();
        let r = &self.state.project.rules;
        let target = self
            .cells()
            .iter()
            .filter_map(|(&p, c)| {
                let b = c.binding?;
                let a = r.behaviors[&b.behavior].speaker?;
                let dist = distance(from, p);
                (b.placement != exclude
                    && dist <= reach
                    && s.fixtures
                        .reactions
                        .get(&b.placement)
                        .copied()
                        .unwrap_or(r.actors[&a].reaction)
                        == Reaction::Hostile
                    && !s
                        .fixtures
                        .conditions
                        .get(&b.placement)
                        .is_some_and(|c| c.contains_key(&Condition::Charm))
                    && self.clear_ray(from, p))
                .then_some((dist, p, b))
            })
            .min_by_key(|v| (v.0, v.1));
        let Some((_, q, b)) = target else {
            return false;
        };
        let s = self.playing.as_mut().unwrap();
        if r.strike(
            b,
            &mut s.fixtures,
            &mut s.player,
            Some(power),
            s.adventure.roll(),
        )
        .is_err()
        {
            return false;
        }
        let dead = s.fixtures.hp.get(&b.placement) == Some(&0);
        if let Some((&id, _)) = s.player.companions.iter().find(|(_, c)| {
            c.position
                == Some((
                    self.state.project.maps[self.state.map].id,
                    self.camera.level,
                    from,
                ))
        }) {
            s.adventure.headings.insert(id, direction::towards(from, q));
            s.adventure.companion_motion.insert(
                id,
                direction::Motion::new(r.actors[&id].icon, direction::Act::Attack),
            );
        } else if let Some(c) = self.cells_mut().get_mut(&from)
            && let Some(id) = c.object
        {
            c.heading = direction::towards(from, q);
            c.motion = Some(direction::Motion::new(id, direction::Act::Attack));
        }
        self.react_at(q, dead);
        self.enqueue(q, b, Trigger::Attack, None);
        if dead {
            self.enqueue(q, b, Trigger::Defeated, None);
            self.apply_report(q, Some(b), Report::default());
        }
        self.process_events();
        true
    }
    pub(super) fn cast_party(
        &mut self,
        id: Id,
        caster: Id,
        recipient: Id,
        target: Option<Binding>,
        door: bool,
    ) -> Result<Report, Error> {
        let s = self.playing.as_mut().unwrap();
        let report = self.state.project.rules.cast_as(
            id,
            caster,
            recipient,
            &mut s.player,
            &mut s.fixtures,
            target,
            door,
        )?;
        if let Some(a) = self.state.project.rules.actors.get(&caster) {
            s.adventure
                .companion_motion
                .insert(caster, direction::Motion::new(a.icon, direction::Act::Cast));
        }
        Ok(report)
    }
}
