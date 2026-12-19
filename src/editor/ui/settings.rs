use super::super::{encounter::Field, setup::Edit as E};
use super::*;
impl Editor {
    pub(super) fn settings_ui(&mut self, p: Rect) {
        let rows = self.setup_rows();
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(p);
        let w = (p.w - 28.) * 0.5;
        for (i, title) in [
            if self.book.is_some() {
                "Details"
            } else {
                "Fixture"
            },
            "Locations",
            "Flags",
            "Sounds",
        ]
        .into_iter()
        .enumerate()
        {
            ui.button(
                rect(
                    p.x + 12. + (w + 4.) * (i % 2) as f32,
                    p.y + 10. + (i / 2) as f32 * 39.,
                    w,
                    35.,
                ),
                Action::Setup(E::Tab(i), 0),
                title,
                self.setup.page == i,
            );
        }
        let area = rect(p.x + 14., p.y + 96., p.w - 28., p.h - 151.);
        self.events.area = area;
        self.events.limit = (rows.len() as f32 * 68. - area.h).max(0.);
        self.events.scroll = self.events.scroll.min(self.events.limit);
        let clip = ui.c.clip;
        ui.c.clip = area;
        if rows.is_empty() {
            ui.c.label(
                "Select a tile or definition",
                rect(area.x, area.y, area.w, 42.),
                16.,
                MUTED,
            );
        }
        for (i, (key, label, value)) in rows.into_iter().enumerate() {
            let y = area.y + i as f32 * 68. - self.events.scroll;
            let r = rect(area.x, y + 23., area.w, 38.);
            if r.bottom() < area.y || y > area.bottom() {
                continue;
            }
            ui.c.text(
                label,
                rect(area.x, y, area.w, 21.),
                15.,
                Face::Body,
                GOLD,
                false,
            );
            if key.button() {
                ui.button(r, Action::Setup(key, 0), &value, false);
                continue;
            }
            let spin = !key.text() || key == E::Flag;
            let mid = if spin {
                ui.button(
                    rect(r.x, y + 23., 34., 38.),
                    Action::Setup(key, -1),
                    "‹",
                    false,
                );
                ui.button(
                    rect(r.right() - 34., y + 23., 34., 38.),
                    Action::Setup(key, 1),
                    "›",
                    false,
                );
                rect(r.x + 37., r.y, r.w - 74., r.h)
            } else {
                r
            };
            if key.text() || value.parse::<i32>().is_ok() {
                ui.inline_event(mid, Field::Setup(key), &value, &self.rule_text);
            } else {
                ui.c.label(&value, mid, 16., TEXT);
            }
        }
        ui.c.clip = clip;
        let y = p.bottom() - 49.;
        ui.icon(
            rect(area.x, y, 44., 38.),
            Action::Event(events::Command::Scroll(136)),
            UP,
            "Scroll settings",
            false,
            false,
        );
        ui.icon(
            rect(area.right() - 44., y, 44., 38.),
            Action::Event(events::Command::Scroll(-136)),
            DOWN,
            "Scroll settings",
            false,
            false,
        );
        ui.button(
            rect(area.x + 50., y, area.w - 100., 38.),
            Action::Setup(E::Toggle, 0),
            "Done",
            false,
        );
    }
}
