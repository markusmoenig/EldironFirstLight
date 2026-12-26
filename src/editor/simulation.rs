use super::*;
use crate::rpg_rules::encounter::*;
use std::collections::VecDeque;

impl Editor {
    pub(super) fn local_bindings(&self) -> Vec<(Point, Binding)> {
        let mut list: Vec<_> = self
            .cells()
            .iter()
            .flat_map(|(&p, c)| {
                [c.tile, c.binding, c.ground]
                    .into_iter()
                    .flatten()
                    .map(move |b| (p, b))
            })
            .collect();
        let rules = &self.state.project.rules;
        if let Some((&id, _)) = rules
            .behaviors
            .iter()
            .find(|(_, b)| b.owner == Some(Owner::Actor(rules.player)))
        {
            list.push((
                self.camera.point(),
                Binding {
                    behavior: id,
                    placement: Id::MAX,
                },
            ));
        }
        list
    }
    pub(super) fn poll_changes(&mut self, initial: bool) {
        let now = self.now_ms();
        let mut pending = Vec::new();
        for (at, b) in self.local_bindings() {
            let rules = &self.state.project.rules;
            let Some(s) = self.playing.as_mut() else {
                return;
            };
            let minute = s.clock.minute_at(now) as u16;
            s.adventure.minute = Some(minute);
            for (&trigger, graph) in &rules.behaviors[&b.behavior].events {
                if !trigger.watch() {
                    continue;
                }
                let settings = graph.settings.get(&0).cloned().unwrap_or_default();
                let Some(current) =
                    settings.read(rules, &s.player, &s.fixtures, b, minute, &settings.name)
                else {
                    continue;
                };
                let key = (b.placement, trigger);
                let Some(previous) = s.adventure.samples.insert(key, current) else {
                    continue;
                };
                let c = Change { previous, current };
                if !initial
                    && settings.edge.matches(c, settings.threshold)
                    && s.adventure.fired.insert(key)
                {
                    pending.push((at, b, trigger, c));
                }
            }
        }
        for (at, b, t, c) in pending {
            self.enqueue(at, b, t, None);
            if let Some(req) = self.playing.as_mut().unwrap().adventure.queue.back_mut() {
                req.ctx.change = Some(c);
            }
        }
    }

    pub(super) fn next_step(&self, start: Point, goal: Point, player: Point) -> Option<Point> {
        if start == goal {
            return None;
        }
        let mut queue = VecDeque::from([(start, start)]);
        let mut visited = BTreeSet::from([start]);
        while let Some((at, first)) = queue.pop_front() {
            if visited.len() > 8192 {
                return None;
            }
            for [dx, dz] in DIRECTIONS {
                let q = [at[0] + dx, at[1] + dz];
                let next = if at == start { q } else { first };
                if q == player && q == goal && !self.map().barrier(self.camera.level, at, q) {
                    return (at != start).then_some(first);
                }
                if !visited.contains(&q) && self.npc_can_step(at, q, player) {
                    if q == goal {
                        return Some(next);
                    }
                    visited.insert(q);
                    queue.push_back((q, next));
                }
            }
        }
        None
    }
    pub(super) fn npc_can_step(&self, p: Point, q: Point, player: Point) -> bool {
        // Compare the two surfaces at their shared edge. Centre samples
        // confuse continuous slopes with cliffs.
        let mid = [(p[0] + q[0]) as f32 * 0.5, (p[1] + q[1]) as f32 * 0.5];
        let seam = |at| self.map().span(self.camera.level, at, mid[0], mid[1]);
        q != player
            && !self.map().barrier(self.camera.level, p, q)
            && self.passable(q)
            && self.cells()[&q].object.is_none()
            && seam(p).zip(seam(q)).is_some_and(|(a, b)| a.connects(b))
    }
    pub(super) fn within_patrol(&self, b: Binding, q: Point) -> bool {
        let a = &self.playing.as_ref().unwrap().adventure;
        let Some(&(home, radius)) = a.patrol.get(&b.placement) else {
            return true;
        };
        radius == 0 || home[0].abs_diff(q[0]).max(home[1].abs_diff(q[1])) <= radius
    }
    pub(super) fn start_routine(&mut self, at: Point, b: Binding, config: &Settings, kind: Kind) {
        let place = self
            .state
            .project
            .rules
            .catalogs
            .locations
            .get(&config.location)
            .filter(|l| l.map == self.map().id && l.level == self.camera.level);
        let a = &mut self.playing.as_mut().unwrap().adventure;
        let id = b.placement;
        if kind == Kind::Walk {
            if let Some(place) = place {
                a.goals.insert(id, place.point);
            }
            return;
        }
        a.goals.remove(&id);
        if kind == Kind::Wander {
            let origin = *a.homes.entry(id).or_insert(at);
            a.patrol.insert(
                id,
                place.map_or((origin, config.radius), |l| (l.point, l.radius)),
            );
            a.pauses.insert(id, config.pause);
        } else {
            a.patrol.remove(&id);
            a.pauses.remove(&id);
            a.rest.remove(&id);
        }
    }
}
