//! Editing state belongs to the focused field. Its undo stack lives only until
//! Apply or Cancel, so editing a sentence is one project history entry.
use super::*;
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Default)]
struct Mark {
    anchor: usize,
    caret: usize,
}
#[derive(Default)]
pub(super) struct Cursor {
    mark: Mark,
    undo: Vec<(String, Mark)>,
    redo: Vec<(String, Mark)>,
    pub dragging: bool,
    pub field: Rect,
    pub apply: Rect,
    pub cancel: Rect,
    pub rows: Vec<Vec<(usize, f32)>>,
    pub top: usize,
    pub changed: Option<Instant>,
    click: Option<(Instant, usize)>,
}
impl Cursor {
    pub fn focus(&mut self, value: &str) {
        *self = Self::default();
        self.jump(value.len(), true);
    }
    pub fn range(&self) -> Range<usize> {
        let Mark { anchor, caret } = self.mark;
        anchor.min(caret)..anchor.max(caret)
    }
    pub fn caret(&self) -> usize {
        self.mark.caret
    }
    fn jump(&mut self, pos: usize, extend: bool) {
        if !extend {
            self.mark.anchor = pos;
        }
        self.mark.caret = pos;
        self.changed = Some(Instant::now());
    }
    pub fn row(&self) -> usize {
        self.rows
            .iter()
            .rposition(|r| r[0].0 <= self.caret())
            .unwrap_or(0)
    }
    fn near(row: &[(usize, f32)], x: f32) -> usize {
        row.iter()
            .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
            .unwrap()
            .0
    }
    fn index(&self, [x, y]: [f32; 2]) -> Option<usize> {
        let row = self
            .top
            .saturating_add(((y - self.field.y) / LINE) as usize);
        let line = self.rows.get(row).or_else(|| self.rows.last())?;
        Some(Self::near(line, x))
    }
    pub fn drag(&mut self, p: [f32; 2]) {
        if let Some(i) = self.index(p) {
            self.jump(i, true);
        }
    }
    fn press(&mut self, p: [f32; 2], value: &str) {
        let Some(i) = self.index(p) else { return };
        if self
            .click
            .take()
            .is_some_and(|(t, k)| k == i && t.elapsed().as_millis() < 400)
            && let Some((a, w)) = value
                .unicode_word_indices()
                .find(|(a, w)| *a <= i && i <= a + w.len())
        {
            self.jump(a, false);
            self.jump(a + w.len(), true);
        } else {
            self.click = Some((Instant::now(), i));
            self.jump(i, false);
            self.dragging = true;
        }
    }
    fn splice(&mut self, s: &mut String, input: &str, max: usize, multi: bool) {
        let range = self.range();
        let mut available =
            max.saturating_sub(s.chars().count() - s[range.clone()].chars().count());
        let clean: String = input
            .chars()
            .filter(|c| !c.is_control() || *c == '\n' && multi)
            .collect();
        let mut insert = String::new();
        for g in clean.graphemes(true) {
            let Some(left) = available.checked_sub(g.chars().count()) else {
                break;
            };
            available = left;
            insert.push_str(g);
        }
        if !input.is_empty() && insert.is_empty() {
            return;
        }
        if s[range.clone()] != insert {
            if self.undo.len() >= 100 {
                self.undo.remove(0);
            }
            self.undo.push((s.clone(), self.mark.clone()));
            self.redo.clear();
            s.replace_range(range.clone(), &insert);
        }
        self.jump(range.start + insert.len(), false);
    }
    fn command(&mut self, s: &mut String, key: &str, max: usize, multi: bool) {
        let caret = self.caret();
        let range = self.range();
        let shift = key.starts_with("Shift+");
        let cmd = key.strip_prefix("Shift+").unwrap_or(key);
        match cmd {
            "SelectAll" => {
                self.jump(0, false);
                self.jump(s.len(), true);
            }
            "Undo" | "Redo" => {
                let (from, to) = if cmd == "Undo" {
                    (&mut self.undo, &mut self.redo)
                } else {
                    (&mut self.redo, &mut self.undo)
                };
                if let Some((value, mark)) = from.pop() {
                    to.push((
                        std::mem::replace(s, value),
                        std::mem::replace(&mut self.mark, mark),
                    ));
                    self.changed = Some(Instant::now());
                }
            }
            "Home" | "End" => self.jump(if cmd == "Home" { 0 } else { s.len() }, shift),
            "Up" | "Down" => {
                let row = self.row();
                let x = self
                    .rows
                    .get(row)
                    .and_then(|r| r.iter().find(|v| v.0 == caret))
                    .map(|v| v.1);
                let line = if cmd == "Up" {
                    row.checked_sub(1)
                } else {
                    Some(row + 1)
                };
                let index = line
                    .and_then(|n| self.rows.get(n))
                    .zip(x)
                    .map(|(r, x)| Self::near(r, x))
                    .unwrap_or(if cmd == "Up" { 0 } else { s.len() });
                self.jump(index, shift);
            }
            "left" | "right" | "Left" | "Right" | "Backspace" | "Delete" => {
                let left = matches!(cmd, "Left" | "left" | "Backspace");
                let pos = if left {
                    s.grapheme_indices(true)
                        .rev()
                        .find(|(i, _)| *i < caret)
                        .map_or(0, |p| p.0)
                } else {
                    s.grapheme_indices(true)
                        .find(|(i, _)| *i > caret)
                        .map_or(s.len(), |p| p.0)
                };
                if matches!(cmd, "Backspace" | "Delete") {
                    if range.is_empty() {
                        self.jump(pos, true);
                    }
                    self.splice(s, "", max, multi);
                } else if !shift && !range.is_empty() {
                    self.jump(if left { range.start } else { range.end }, false);
                } else {
                    self.jump(pos, shift);
                }
            }
            _ => self.splice(s, key, max, multi),
        }
    }
}
pub(super) const LINE: f32 = 27.;
impl Editor {
    pub(super) fn text_value(&self) -> Option<&str> {
        self.input_value()
            .or_else(|| self.search.then_some(self.query.as_str()))
            .or_else(|| Some(&self.draft.as_ref()?.lospec.as_ref()?.query[..]))
    }
    pub fn selected_text(&self) -> &str {
        self.text_value()
            .and_then(|s| s.get(self.cursor.range()))
            .unwrap_or("")
    }
    pub(super) fn multiline(&self) -> bool {
        matches!(self.rule_text, Some((encounter::Field::Dialogue(..), _)))
    }
    pub(super) fn focus_field(&mut self) {
        let Some(value) = self.text_value().map(str::to_owned) else {
            return;
        };
        self.cursor.focus(&value);
        self.clear_keys();
    }
    pub fn insert_text(&mut self, text: &str) {
        if !text.is_empty() {
            self.edit_text(text, true);
        }
    }
    pub(super) fn edit_text(&mut self, key: &str, paste: bool) {
        let multi = self.multiline();
        let (s, max) = if let Some((f, s)) = &mut self.rule_text {
            (s, f.limit())
        } else if let Some((_, s)) = &mut self.number {
            (s, 16)
        } else if let Some(s) = &mut self.map_name {
            (s, 32)
        } else if self.search {
            self.scroll = 0.;
            (&mut self.query, 40)
        } else if let Some(d) = &mut self.draft {
            if let Some(name) = &mut d.rename {
                (name, 32)
            } else if let Some(search) = &mut d.lospec {
                search.edit("");
                (&mut search.query, 160)
            } else {
                return;
            }
        } else {
            return;
        };
        if paste {
            self.cursor.splice(s, key, max, multi);
        } else {
            self.cursor.command(s, key, max, multi);
        }
    }
    pub(super) fn text_press(&mut self) -> bool {
        if !self.searching() {
            return false;
        }
        let p = self.mouse;
        if self.cursor.field.has(p) {
            let value = self.text_value().unwrap_or("").to_owned();
            self.cursor.press(p, &value);
            return true;
        }
        if !self.renaming() {
            return false;
        }
        if self.cursor.apply.has(p) {
            self.finish_name(true);
        } else if self.cursor.cancel.has(p) {
            self.finish_name(false);
        }
        true
    }
}
