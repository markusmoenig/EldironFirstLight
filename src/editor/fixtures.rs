use super::*;
use crate::rpg_rules::encounter::*;
use setup::Type;
impl Editor {
    pub(super) fn local_recipe(&self) -> Id {
        self.interaction_ahead()
            .and_then(|p| self.cells().get(&p))
            .filter(|c| c.fixture.kind == Type::Station)
            .map_or(0, |c| c.fixture.key)
    }
    pub(super) fn station(&self) -> Station {
        self.interaction_ahead()
            .and_then(|p| self.cells().get(&p))
            .filter(|c| c.fixture.kind == Type::Station)
            .map_or(Station::Hand, |c| c.fixture.station)
    }
    pub(super) fn fixture_action(&mut self, p: Point, enter: bool, search: bool) -> bool {
        let cell = self.cells()[&p];
        let f = cell.fixture;
        let Some(s) = &self.playing else { return false };
        let steps = s.adventure.steps;
        if enter && !matches!(f.kind, Type::Plate | Type::Trap) {
            return false;
        }
        if search && f.kind != Type::Trap {
            return false;
        }
        if matches!(f.kind, Type::Chest | Type::Door)
            && f.key != 0
            && !f.active
            && !s.player.inventory.contains_key(&f.key)
        {
            self.message(format!(
                "Needs {}",
                self.state.project.rules.items[&f.key].name
            ));
            return true;
        }
        let mut handled = true;
        match f.kind {
            Type::None => return false,
            Type::Door | Type::Chest => {
                if f.kind == Type::Chest && f.active {
                    self.message("Already open");
                    return true;
                }
                if cell.binding.is_some() {
                    return false;
                }
                if f.kind == Type::Door {
                    self.toggle_door(p)
                } else {
                    self.message("Chest opened")
                }
            }
            Type::Trap => {
                if f.active {
                    return false;
                }
                if search {
                    self.message("Trap disarmed")
                } else {
                    let s = self.playing.as_mut().unwrap();
                    let n = f.amount.max(1);
                    s.player.damage(n);
                    let dead = s.player.hp == 0;
                    self.message(format!("Trap · −{n} HP"));
                    if dead {
                        self.broadcast(Trigger::Death);
                    }
                }
            }
            Type::Lever | Type::Plate | Type::Secret => {
                let q = if f.kind == Type::Secret { p } else { f.target };
                if let Some(c) = self.cells().get(&q).copied() {
                    if c.object.is_some_and(|id| self.lib.is_door(id)) {
                        self.toggle_door(q)
                    } else if q != self.camera.point() {
                        self.cells_mut().get_mut(&q).unwrap().wall =
                            if c.wall.is_some() { None } else { Some(WALL) };
                    }
                }
                handled = cell.binding.is_none();
            }
            Type::Chair => {
                let state = &mut self.playing.as_mut().unwrap().adventure;
                state.seated = !state.seated;
                if state.seated {
                    self.camera.yaw = f32::from(f.facing % 4) * std::f32::consts::FRAC_PI_2;
                }
                let standing = !state.seated;
                self.message(if standing {
                    "Standing"
                } else {
                    "Seated · move to stand"
                });
                return true;
            }
            Type::Bed => {
                let s = self.playing.as_mut().unwrap();
                s.player.hp = crate::rpg_rules::actor::max_hp(s.player.xp);
                s.player.mp = s
                    .player
                    .stats(&self.state.project.rules.actors[&s.player.actor])[2]
                    .into();
                let hours = if f.hours == 0 { 8 } else { f.hours.min(24) };
                s.adventure.elapsed_minutes =
                    s.adventure.elapsed_minutes.saturating_add(hours * 60);
                s.clock.minute = (s.clock.minute + (hours * 60) as u16) % 1440;
                self.refresh_crops();
                let s = self.playing.as_mut().unwrap();
                for (&id, c) in &mut s.player.companions {
                    if c.hp > 0 {
                        c.hp = crate::rpg_rules::actor::max_hp(c.xp);
                        c.mp = self.state.project.rules.actors[&id].attributes[2] as u32;
                    }
                }
                self.message(format!("Rested for {hours} hours"));
                return true;
            }
            Type::Book => {
                let text = self
                    .state
                    .project
                    .rules
                    .catalogs
                    .books
                    .get(&f.text)
                    .cloned()
                    .unwrap_or_else(|| "Blank pages".into());
                self.message(text);
                return true;
            }
            Type::Station => {
                self.play_cmd(adventure::Cmd::Crafting);
                return true;
            }
            Type::Plot | Type::Harvest => {
                let rules = &self.state.project.rules;
                let Some(item) = rules.items.get(&f.key) else {
                    self.message("Choose a harvest item");
                    return true;
                };
                let timed = item.goods.days != 0;
                let steps = if timed {
                    s.adventure.elapsed_minutes
                } else {
                    steps
                };
                let wait = if timed {
                    item.goods.days.saturating_mul(1440)
                } else {
                    item.goods.harvest
                };
                let plot = f.kind == Type::Plot;
                let mut next = s.player.clone();
                if plot && !f.planted {
                    let Some(seed) = rules.items.get(&f.seed) else {
                        self.message("Choose a seed");
                        return true;
                    };
                    if next.remove(f.seed, 1).is_err() {
                        self.message(format!("Needs {}", seed.name));
                        return true;
                    }
                    let msg = format!(
                        "Planted {} · {}",
                        seed.name,
                        if timed {
                            format!("{} days", item.goods.days)
                        } else {
                            format!("{} steps", wait.max(1))
                        }
                    );
                    let state = &mut self.cells_mut().get_mut(&p).unwrap().fixture;
                    state.planted = true;
                    state.ready = steps.saturating_add(wait.max(1));
                    self.message(msg);
                } else {
                    if f.ready == u32::MAX || steps < f.ready {
                        self.message(if f.ready == u32::MAX {
                            "Depleted"
                        } else {
                            "Still growing"
                        });
                        return true;
                    }
                    let base = f.amount.max(1);
                    let count = base
                        + self.playing.as_mut().unwrap().adventure.roll()
                            % (f.max_yield.max(base) - base + 1);
                    let msg = format!("Gathered {} × {count}", item.name);
                    use crate::rpg_rules::inventory::give;
                    if give(&mut next.inventory, f.key, count as usize).is_err()
                        || (plot && f.return_seed && give(&mut next.inventory, f.seed, 1).is_err())
                    {
                        self.message("Bag full");
                        return true;
                    }
                    let state = &mut self.cells_mut().get_mut(&p).unwrap().fixture;
                    state.ready = if plot {
                        0
                    } else if wait == 0 {
                        u32::MAX
                    } else {
                        steps.saturating_add(wait)
                    };
                    state.planted = false;
                    self.message(msg);
                    if !plot || f.active {
                        self.toggle_fixture(p);
                    }
                }
                self.playing.as_mut().unwrap().player = next;
                self.process_events();
                return true;
            }
        }
        self.toggle_fixture(p);
        self.process_events();
        handled
    }
    pub(super) fn toggle_fixture(&mut self, p: Point) {
        let Some(c) = self.cells_mut().get_mut(&p) else {
            return;
        };
        let f = &mut c.fixture;
        f.active = !f.active;
        if f.art != 0
            && let Some(id) = &mut c.object
        {
            std::mem::swap(id, &mut f.art);
        }
    }
    pub(super) fn spawn_groups(&mut self) {
        let originals = self.local_bindings();
        for (p, b) in originals {
            if self.cells()[&p].binding != Some(b) {
                continue;
            }
            let rules = &self.state.project.rules;
            let Some(actor) = rules.behaviors[&b.behavior].speaker else {
                continue;
            };
            let profile = &rules.actors[&actor].profile;
            let count = profile.group.clamp(1, 12);
            if count == 1 {
                continue;
            }
            let mut spots = self
                .cells()
                .keys()
                .copied()
                .filter(|&q| {
                    self.npc_can_step(p, q, self.camera.point())
                        && p[0].abs_diff(q[0]) + p[1].abs_diff(q[1]) <= 4
                })
                .collect::<Vec<_>>();
            spots.sort_by_key(|q| p[0].abs_diff(q[0]) + p[1].abs_diff(q[1]));
            self.playing
                .as_mut()
                .unwrap()
                .fixtures
                .groups
                .insert(b.placement, b.placement);
            for q in spots.into_iter().take(count as usize - 1) {
                let id = self.state.project.next_placement;
                let Some(next) = id.checked_add(1) else {
                    return;
                };
                self.state.project.next_placement = next;
                let icon = self.cells()[&p].object;
                let dst = self.cells_mut().get_mut(&q).unwrap();
                dst.object = icon;
                dst.binding = Some(Binding { placement: id, ..b });
                self.playing
                    .as_mut()
                    .unwrap()
                    .fixtures
                    .groups
                    .insert(id, b.placement);
            }
        }
    }
}
