//! Controls for a running test. The two views share one simulation.
//! Changes made with the live tools belong to the disposable session.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Launch {
    Project,
    Play,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PlayMode {
    Editor,
    Full,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Origin {
    Start,
    Here,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edit {
    Inspect,
    Plan,
    Brush(BrushId),
    Group(i32),
    Page(i32),
    Follow,
    Hour(i32),
    Light(i32),
    Mode,
}

pub(super) struct Test {
    pub mode: PlayMode,
    pub selected: Option<(Level, Point)>,
    pub brush: Option<BrushId>,
    pub group: usize,
    pub page: usize,
}

pub(super) const PAGE: usize = 12;
impl Test {
    pub fn new(mode: PlayMode) -> Self {
        Self {
            mode,
            selected: None,
            brush: None,
            group: 0,
            page: 0,
        }
    }
}
impl Editor {
    pub(super) fn test_edit(&mut self, action: Edit) {
        use Edit::*;
        let now = self.now_ms();
        let Some(s) = self.playing.as_mut() else {
            return;
        };
        let t = &mut s.test;
        match action {
            Mode => {
                t.mode = if t.mode == PlayMode::Editor {
                    PlayMode::Full
                } else {
                    PlayMode::Editor
                };
                self.clear_entry();
            }
            Hour(d) => {
                s.clock.minute = (s.clock.minute_at(now) as i32 + d * 60).rem_euclid(1440) as u16;
                s.clock.start_ms = now;
                s.adventure.clock_elapsed = 0;
            }
            Group(d) => {
                t.group = (t.group as i32 + d).rem_euclid(self.lib.groups.len() as i32) as usize;
                t.page = 0;
            }
            Page(d) => {
                let pages = self.lib.groups[t.group].all.len().div_ceil(PAGE);
                t.page = (t.page as i32 + d).rem_euclid(pages as i32) as usize;
            }
            Brush(id) => t.brush = Some(id),
            Inspect => t.brush = None,
            Follow => {
                t.selected = None;
                t.brush = None;
                s.adventure.scripts = 0;
            }
            Light(d) => {
                if let Some((l, p)) = t.selected
                    && l == self.camera.level
                    && let Some(light) = self.cells_mut().get_mut(&p).and_then(|c| c.light.as_mut())
                {
                    light.intensity = (light.intensity + d as f32 * 0.1).clamp(0., 2.);
                }
            }
            Plan => {
                let p = self.plan.at(self.mouse);
                let level = self.camera.level;
                t.selected = Some((level, p));
                s.adventure.scripts = 0;
                let Some(id) = t.brush else { return };
                let Some(c) = self.cells().get(&p).copied() else {
                    self.message("Choose an existing tile for the test");
                    return;
                };
                let wall = matches!(self.lib.rules.get(&id), Some(Placement::Wall));
                if c.binding.is_some()
                    || c.gate.is_some()
                    || c.object.is_some_and(|i| self.lib.is_door(i))
                    || p == self.camera.point()
                    || self.lib.is_door(id)
                    || (c.wall.is_some() && !wall && id != TORCH && !self.lib.ground_brush(id))
                {
                    self.message("Edit doors, actors and occupied tiles after Stop");
                    return;
                }
                let dest = if id == TORCH && c.wall.is_some() {
                    self.torch_cell(p)
                } else {
                    Some(p)
                };
                let old = (self.tool, self.brush);
                self.tool = Tool::Paint;
                self.brush = id;
                self.paint(p);
                (self.tool, self.brush) = old;
                self.playing.as_mut().unwrap().test.selected = dest.map(|p| (level, p));
            }
        }
    }
}
