use super::*;
use crate::rpg_color::{fx, palette};
use styles::{Asset, Control, StyleBook};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Section {
    #[default]
    Rendering,
    Atmosphere,
    Artwork,
    Fx,
    Output,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum OutputField {
    Strength,
    Amount,
    Scale,
}
impl OutputField {
    pub fn spec(self, cfg: &crate::rpg_color::output::Output) -> (&'static str, i16, i16, i16) {
        match self {
            Self::Strength => ("Strength", 0, 100, cfg.strength.into()),
            Self::Amount => ("Amount", 0, 100, cfg.amount.into()),
            Self::Scale => ("Pixel size", 1, 8, cfg.scale.into()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum StyleAction {
    Open,
    Apply,
    Cancel,
    Reset,
    Compare,
    Duplicate,
    Rename,
    Section(Section),
    Technique(i32),
    Control(Control),
    Ink(usize),
    Back,
    ArtSet(bool),
    Props(PropMode),
    Palette(i32),
    Lospec,
    Find,
    Result(usize),
    Results(i32),
    Pattern(i32),
    OutputSlider(OutputField),
    Grade(i32),
    Page(usize),
    Slider(Option<usize>),
    Tint(usize),
    Pick,
    Swatch(u32),
    ClearBrush,
    Frame(i32),
}

#[derive(Default)]
pub(super) struct StyleDraft {
    pub book: StyleBook,
    pub classic: bool,
    pub props: PropMode,
    pub section: Section,
    pub page: usize,
    pub source: Option<(BrushId, u32)>,
    pub tint: Option<usize>,
    pub ink: Option<usize>,
    pub rename: Option<String>,
    pub lospec: Option<lospec::Search>,
}

impl StyleDraft {
    fn current_palette(&self) -> Option<&palette::Palette> {
        let colors = &self.book.current().colors;
        if self.section == Section::Output {
            colors.output.palette.as_ref()
        } else {
            colors.palette.as_ref()
        }
    }

    fn set_palette(&mut self, p: Option<palette::Palette>) {
        if self.current_palette() == p.as_ref() {
            return;
        }
        let output = self.section == Section::Output;
        let colors = &mut self.book.edit().colors;
        if output {
            colors.output.palette = p;
        } else {
            colors.palette = p;
        }
    }

    fn step_palette(&mut self, step: i32) {
        let current = self.current_palette();
        let output = self.section == Section::Output;
        let mut choices: Vec<_> = palette::PRESETS.iter().map(|p| p.palette()).collect();
        if output {
            choices.push(super::colors::native_palette());
        }
        choices.extend(self.book.imports.iter().cloned());
        let index = choices
            .iter()
            .position(|p| Some(p) == current)
            .map_or(0, |i| i + 1);
        let next = (index as i32 + step).rem_euclid(choices.len() as i32 + 1);
        self.set_palette((next > 0).then(|| choices.swap_remove(next as usize - 1)));
    }

    pub fn select(&mut self, id: styles::StyleId) {
        self.lospec = None;
        self.book.active = id;
        self.tint = None;
        self.ink = None;
        self.source = None;
    }
}

impl StyleBook {
    pub fn display<'a>(
        &'a self,
        preview: styles::StyleId,
        draft: Option<&'a StyleDraft>,
        drag: Option<Drag>,
    ) -> &'a Asset {
        if matches!(drag, Some(Drag::Compare)) {
            self.get(preview)
        } else if let Some(d) = draft {
            d.book.current()
        } else {
            self.get(preview)
        }
    }
}

impl Editor {
    pub fn finding_palette(&self) -> bool {
        self.draft.as_ref().is_some_and(|d| d.lospec.is_some())
    }
    pub(super) fn adjust_output(&mut self, r: Rect, field: OutputField) {
        let Some(d) = &mut self.draft else { return };
        let (_, lo, hi, current) = field.spec(&d.book.current().colors.output);
        let v = slider_value(self.mouse[0], r, lo, hi);
        if current == v {
            return;
        }
        let output = &mut d.book.edit().colors.output;
        match field {
            OutputField::Strength => output.strength = v as u8,
            OutputField::Amount => output.amount = v as u8,
            OutputField::Scale => output.scale = v as u8,
        }
    }
    pub(super) fn input_value(&self) -> Option<&str> {
        self.rule_text
            .as_ref()
            .map(|(_, v)| v.as_str())
            .or_else(|| self.number.as_ref().map(|(_, v)| v.as_str()))
            .or(self.map_name.as_deref())
            .or_else(|| self.draft.as_ref()?.rename.as_deref())
    }
    pub fn renaming(&self) -> bool {
        self.rule_text.is_some()
            || self.number.is_some()
            || self.map_name.is_some()
            || self.draft.as_ref().is_some_and(|d| d.rename.is_some())
    }
    pub(super) fn finish_name(&mut self, accept: bool) {
        if let Some((field, text)) = self.number.take() {
            if accept && !text.trim().is_empty() {
                self.apply_number(field, text.trim());
            }
            return;
        }
        if let Some((field, text)) = self.rule_text.take() {
            if accept {
                self.commit_rule_text(field, &text);
            }
            return;
        }
        if let Some(text) = self.map_name.take() {
            let name = text.trim();
            if accept && !name.is_empty() && name != self.map().name {
                self.begin();
                self.map_mut().name = name.into();
                self.commit();
            }
            return;
        }
        if let Some(d) = &mut self.draft
            && let Some(text) = d.rename.take()
            && accept
        {
            let name = text.trim();
            if name.is_empty() || name == d.book.current().name {
                return;
            }
            if Style::ALL
                .iter()
                .any(|s| s.name().eq_ignore_ascii_case(name))
                || d.book
                    .custom
                    .iter()
                    .any(|(&id, a)| id != d.book.active && a.name.eq_ignore_ascii_case(name))
            {
                self.message("That style name is already in use");
                return;
            }
            d.book.edit().name = name.to_owned();
        }
    }
    pub(super) fn adjust_style(&mut self, r: Rect, key: Control) {
        let Some(d) = &mut self.draft else { return };
        let (_, lo, _, hi) = key.spec();
        let value = slider_value(self.mouse[0], r, lo, hi);
        if value != d.book.current().settings().get(key) {
            d.book.edit().settings_mut().values.insert(key, value);
        }
    }
    pub(super) fn adjust_grade(&mut self, r: Rect, index: Option<usize>) {
        let Some(d) = &mut self.draft else { return };
        if let Some(i) = index {
            let (_, lo, hi) = fx::FIELDS[i];
            let value = slider_value(self.mouse[0], r, lo, hi);
            if value != d.book.current().colors.grade().values[i] {
                d.book.edit().colors.edit_grade().values[i] = value;
            }
        } else {
            let value = slider_value(self.mouse[0], r, 0, 100) as u8;
            if value != d.book.current().colors.strength {
                d.book.edit().colors.strength = value;
            }
        }
    }

    pub(super) fn style_action(&mut self, action: StyleAction, r: Rect) {
        use StyleAction::*;
        if action == Open {
            if self.draft.is_none() {
                let mut book = self.state.project.styles.clone();
                book.active = self.preview;
                self.draft = Some(StyleDraft {
                    classic: self.state.project.classic,
                    props: self.state.project.props,
                    book,
                    ..Default::default()
                });
            }
            return;
        }
        let Some(d) = &mut self.draft else { return };
        match action {
            Open => unreachable!(),
            Apply => {
                self.begin();
                let draft = self.draft.take().unwrap();
                self.state.project.classic = draft.classic;
                self.state.project.props = draft.props;
                let mut book = draft.book;
                if self.map().visual.style.is_some()
                    || (self.map_panel && book.active != self.state.project.styles.active)
                {
                    self.map_mut().visual.style = Some(book.active);
                    book.active = self.state.project.styles.active;
                }
                self.state.project.styles = book;
                self.preview = self.resolved();
                self.commit();
            }
            Cancel => {
                self.draft = None;
                self.sync_art();
            }
            Props(mode) => {
                d.props = mode;
                self.sync_art();
            }
            ArtSet(classic) => {
                d.classic = classic;
                d.source = None;
                self.sync_art();
            }
            Compare => self.drag = Some(Drag::Compare),
            Duplicate => d.book.duplicate(),
            Rename => {
                d.rename = Some(d.book.current().name.clone());
                self.cursor.focus(d.rename.as_deref().unwrap());
            }
            Reset => {
                let a = d.book.current();
                if !a.colors.is_default() || !a.settings.is_empty() {
                    let a = d.book.edit();
                    a.colors = Default::default();
                    a.settings.clear();
                }
                d.select(d.book.active);
            }
            Section(s) => {
                d.lospec = None;
                d.section = s;
                d.tint = None;
                d.ink = None;
            }
            Technique(step) => {
                let a = d.book.edit();
                let next = (a.technique as i32 + step).rem_euclid(Style::ALL.len() as i32);
                a.technique = Style::ALL[next as usize];
                d.ink = None;
            }
            Control(key) => {
                self.drag = Some(Drag::Control(r, key));
                self.adjust_style(r, key);
            }
            Ink(i) => d.ink = Some(i),
            Back => {
                d.lospec = None;
                d.ink = None;
                d.tint = None;
            }
            Palette(step) => d.step_palette(step),
            Lospec => d.lospec.get_or_insert_with(lospec::Search::default).typing = true,
            Find => {
                if let Some(search) = &mut d.lospec {
                    search.submit();
                }
            }
            Results(step) => {
                if let Some(search) = &mut d.lospec {
                    search.page = search
                        .page
                        .saturating_add_signed(step as isize)
                        .min(search.entries.len().saturating_sub(1) / 4);
                }
            }
            Result(i) => {
                if let Some(search) = &mut d.lospec
                    && let Some(p) = search.entries.get(i).cloned()
                {
                    if p.colors.len() > crate::rpg_color::output::MAX_COLORS {
                        self.message("Use a palette with up to 256 colors");
                        return;
                    }
                    if !d.book.imports.contains(&p)
                        && !palette::PRESETS.iter().any(|item| item.palette() == p)
                    {
                        d.book.imports.push(p.clone());
                    }
                    d.set_palette(Some(p));
                    d.lospec = None;
                }
            }
            Pattern(step) => {
                let output = &mut d.book.edit().colors.output;
                let modes = crate::rpg_color::output::Dither::ALL;
                let index = modes.iter().position(|&v| v == output.dither).unwrap();
                output.dither =
                    modes[(index as i32 + step).rem_euclid(modes.len() as i32) as usize];
            }
            OutputSlider(field) => {
                self.drag = Some(Drag::Output(r, field));
                self.adjust_output(r, field);
            }
            Grade(step) => {
                let look = &mut d.book.edit().colors;
                let ids: Vec<_> = look.fx.ids().collect();
                let current = ids.iter().position(|&id| id == look.fx.active).unwrap();
                look.fx.active = ids[(current as i32 + step).rem_euclid(ids.len() as i32) as usize];
                d.tint = None;
            }
            Page(page) => {
                d.page = page;
                d.tint = None;
            }
            Slider(index) => {
                self.drag = Some(Drag::Grade(r, index));
                self.adjust_grade(r, index);
            }
            Tint(i) => d.tint = Some(i),
            Frame(step) => {
                let count = self.lib.brush(self.brush).frames.len() as i32;
                self.frame = (self.frame as i32 + step).rem_euclid(count) as usize;
                self.animate = false;
            }
            Pick => {
                let uv = self.lib.uv(self.brush, self.frame);
                let x = uv.x + (self.mouse[0] - r.x) / r.w * uv.w;
                let y = uv.y + (self.mouse[1] - r.y) / r.h * uv.h;
                let [red, g, b, a] = self.lib.pixels[(
                    x.min(uv.right() - 1.) as u32,
                    y.min(uv.bottom() - 1.) as u32,
                )]
                    .0;
                d.source = (a != 0).then_some((self.brush, u32::from_be_bytes([0, red, g, b])));
            }
            Swatch(color) => {
                if let Some(i) = d.ink.take() {
                    d.book.edit().settings_mut().inks.insert(i, color);
                } else if let Some(i) = d.tint.take() {
                    d.book.edit().colors.edit_grade().colors[i] = color;
                } else if let Some((id, source)) = d.source
                    && id == self.brush
                {
                    d.book
                        .edit()
                        .colors
                        .fx
                        .recolors
                        .entry(id)
                        .or_default()
                        .insert(source, color);
                }
            }
            ClearBrush => {
                if d.book
                    .current()
                    .colors
                    .fx
                    .recolors
                    .contains_key(&self.brush)
                {
                    d.book.edit().colors.fx.recolors.remove(&self.brush);
                }
                d.source = None;
            }
        }
    }
}
fn slider_value(x: f32, r: Rect, lo: i16, hi: i16) -> i16 {
    lo + (((x - r.x) / r.w).clamp(0., 1.) * f32::from(hi - lo)).round() as i16
}
