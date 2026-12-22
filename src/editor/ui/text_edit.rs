use super::super::text_edit::LINE;
use super::*;
use unicode_segmentation::UnicodeSegmentation;

impl Editor {
    pub(super) fn draw_input(&mut self) {
        let Some(value) = self.text_value().map(str::to_owned) else {
            return;
        };
        let multi = self.multiline();
        let size = if self.renaming() { 20. } else { 16. };
        let screen = self.canvas.screen;
        self.canvas.clip = screen;
        let field = if self.renaming() {
            use encounter::Field::*;
            let title = match self.rule_text.as_ref().map(|v| v.0) {
                Some(Dialogue(..)) => "Dialogue",
                Some(Prompt(_)) => "Interaction prompt",
                Some(Preset) => "Save appearance preset",
                Some(Actor(_)) => "Actor name",
                Some(Item(_)) => "Item name",
                Some(Spell(_)) => "Spell name",
                Some(Amount(..) | GraphAmount(..) | Parameter(..)) => "Edit value",
                Some(_) => "Edit text",
                None if self.map_name.is_some() => "Map name",
                None if self.number.is_some() => "Edit value",
                None => "Style name",
            };
            let mut ui = Panel {
                c: &mut self.canvas,
                hits: &mut self.hits,
                mouse: self.mouse,
            };
            ui.hits.clear();
            ui.c.fill(screen, [0.01, 0.02, 0.04, 0.60]);
            let h = if multi { 376. } else { 185. };
            let r = rect(screen.cx() - 320., screen.cy() - h / 2., 640., h);
            ui.panel(r);
            ui.c.frame(r);
            ui.c.text(
                title,
                rect(r.x + 24., r.y + 14., 540., 39.),
                23.,
                Face::Title,
                GOLD,
                false,
            );
            let y = r.bottom() - 62.;
            self.cursor.cancel = rect(r.right() - 271., y, 118., 41.);
            self.cursor.apply = rect(r.right() - 144., y, 120., 41.);
            for (b, label, on) in [
                (self.cursor.cancel, "Cancel", false),
                (self.cursor.apply, "Apply", true),
            ] {
                ui.c.button(b, on, b.has(ui.mouse));
                ui.c.label(label, b, 18., if on { INK } else { TEXT });
            }
            ui.c.text(
                if multi {
                    "Shift+Enter for a new line"
                } else {
                    "Enter to apply"
                },
                rect(r.x + 24., y, 330., 41.),
                16.,
                Face::Body,
                MUTED,
                false,
            );
            rect(r.x + 24., r.y + 60., r.w - 48., h - 138.)
        } else {
            let target = if self.search {
                Action::Search
            } else {
                Action::Inspect(StyleAction::Lospec)
            };
            let Some(hit) = self.hits.iter().rev().find(|h| h.action == target) else {
                return;
            };
            let mut r = hit.rect;
            if self.search {
                r.w -= 32.;
            }
            r
        };
        let c = &mut self.canvas;
        c.fill(field, INK);
        c.edge(field, 1., GOLD);
        let rows = if multi { 8 } else { 1 };
        let content = rect(
            field.x + 8.,
            field.cy() - LINE * rows as f32 / 2.,
            field.w - 16.,
            LINE * rows as f32,
        );
        let cursor = &mut self.cursor;
        cursor.field = content;
        let lines = &mut cursor.rows;
        lines.clear();
        lines.push(vec![(0, 0.)]);
        let mut x = 0.;
        for (i, g) in value.grapheme_indices(true) {
            let width = c.advance(g, size);
            if g == "\n" || (multi && x + width > content.w - 2.) {
                let start = if g == "\n" { i + 1 } else { i };
                lines.push(vec![(start, 0.)]);
                x = 0.;
                if g == "\n" {
                    continue;
                }
            }
            x += width;
            lines.last_mut().unwrap().push((i + g.len(), x));
        }
        let current = cursor.row();
        cursor.top = cursor
            .top
            .min(current)
            .max((current + 1).saturating_sub(rows));
        let range = cursor.range();
        let caret = cursor.caret();
        c.clip = content;
        for (n, line) in cursor
            .rows
            .iter_mut()
            .enumerate()
            .skip(cursor.top)
            .take(rows)
        {
            let active = line.iter().find(|p| p.0 == caret).map(|p| p.1);
            let origin = content.x - (active.unwrap_or(0.) - content.w + 3.).max(0.);
            for point in line.iter_mut() {
                point.1 += origin;
            }
            let start = line[0].0;
            let end = line.last().unwrap().0;
            let y = content.y + (n - cursor.top) as f32 * LINE;
            let offset = |at: usize| {
                line.iter()
                    .find(|p| p.0 >= at)
                    .unwrap_or(line.last().unwrap())
                    .1
            };
            if range.start < end && range.end > start {
                let left = offset(range.start);
                c.fill(
                    rect(left, y + 1., offset(range.end) - left, LINE - 2.),
                    rgb(0x385978),
                );
            }
            c.text(
                &value[start..end],
                rect(origin, y, 100000., LINE),
                size,
                Face::Body,
                TEXT,
                false,
            );
            if n == current
                && range.is_empty()
                && cursor
                    .changed
                    .is_none_or(|t| t.elapsed().as_millis() % 1000 < 560)
            {
                c.fill(rect(offset(caret), y + 2., 2., LINE - 4.), GOLD);
            }
        }
        c.clip = screen;
    }
}
