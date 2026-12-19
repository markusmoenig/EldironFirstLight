use super::*;
use crate::rpg_rules::encounter::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Loose {
    pub item: Id,
    pub fuel: u32,
    pub lit: bool,
}
impl Editor {
    pub(super) fn drop_item(&mut self, id: Id) {
        let [dx, dz] = self.camera.forward();
        let p = [
            (self.camera.x + dx).round() as i32,
            (self.camera.y + dz).round() as i32,
        ];
        if !self.passable(p)
            || self.cells()[&p].object.is_some()
            || self.cells()[&p].fixture.kind != setup::Type::None
        {
            self.message("Face an empty floor");
            return;
        }
        let item = &self.state.project.rules.items[&id];
        let s = self.playing.as_mut().unwrap();
        let Ok((fuel, lit)) = s.player.drop_item(id) else {
            return;
        };
        let icon = if lit && item.goods.lit != 0 {
            item.goods.lit
        } else {
            item.icon
        };
        let radius = if item.goods.reach > 0 {
            item.goods.reach.min(10) as f32
        } else {
            6.
        };
        s.adventure.panel = None;
        let c = self.cells_mut().get_mut(&p).unwrap();
        c.object = Some(icon);
        c.loose = Some(Loose {
            item: id,
            fuel,
            lit,
        });
        if lit {
            c.light = Some(Light {
                radius,
                ..Default::default()
            });
        }
        self.process_events();
    }
    pub(super) fn pickup(&mut self, p: Point, loose: Loose) {
        let s = self.playing.as_mut().unwrap();
        if s.player
            .recover(
                loose.item,
                &self.state.project.rules.items[&loose.item],
                loose.fuel,
                loose.lit,
            )
            .is_err()
        {
            return;
        }
        let c = self.cells_mut().get_mut(&p).unwrap();
        c.object = None;
        c.light = None;
        c.loose = None;
        self.process_events();
    }
    pub(super) fn tick_items(&mut self) {
        self.update_goods(true)
    }
    pub(super) fn refresh_crops(&mut self) {
        self.update_goods(false)
    }
    fn update_goods(&mut self, tick: bool) {
        let a = &self.playing.as_ref().unwrap().adventure;
        let steps = a.steps;
        let project = &mut self.state.project;
        for map in &mut project.maps {
            for layer in std::iter::once(&mut map.cells)
                .chain(map.storeys.values_mut().map(|l| &mut l.cells))
            {
                for c in layer.values_mut() {
                    let f = &mut c.fixture;
                    let steps = if project
                        .rules
                        .items
                        .get(&f.key)
                        .is_some_and(|i| i.goods.days > 0)
                    {
                        a.elapsed_minutes
                    } else {
                        steps
                    };
                    let ripe = f.planted && f.kind == setup::Type::Plot && !f.active;
                    let renewed = f.kind == setup::Type::Harvest && f.active;
                    if f.ready != u32::MAX && steps >= f.ready && (ripe || renewed) {
                        f.active = ripe;
                        if f.art != 0
                            && let Some(id) = &mut c.object
                        {
                            std::mem::swap(id, &mut f.art);
                        }
                    }
                    if let Some(loose) = &mut c.loose
                        && tick
                        && loose.lit
                    {
                        loose.fuel = loose.fuel.saturating_sub(1);
                        if loose.fuel == 0 {
                            let spent = project.rules.items[&loose.item].goods.spent;
                            c.object = (spent != 0).then_some(spent);
                            c.light = None;
                            c.loose = None;
                        }
                    }
                }
            }
        }
    }
}
