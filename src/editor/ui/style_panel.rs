use super::Section as Tab;
use super::*;
use crate::rpg_color::fx::FIELDS;
use StyleAction::*;
use colors::NATIVE;
use style_editor::OutputField;

impl Panel<'_> {
    fn cycle(&mut self, r: Rect, name: &str, action: fn(i32) -> StyleAction) {
        for (x, step, label) in [(r.x, -1, "‹"), (r.right() - 35., 1, "›")] {
            self.button(
                rect(x, r.y, 35., r.h),
                Action::Inspect(action(step)),
                label,
                false,
            );
        }
        let mid = rect(r.x + 36., r.y, r.w - 72., r.h);
        self.c.label(name, mid, 17., TEXT);
        self.hit(mid, Action::Inspect(action(1)), name);
    }

    fn color_slider(&mut self, r: Rect, index: Option<usize>, value: i16) {
        let (name, min, max) = index.map_or(("Strength", 0, 100), |i| FIELDS[i]);
        self.slider(r, Slider(index), name, min, max, value);
    }
    fn slider(&mut self, r: Rect, action: StyleAction, name: &str, min: i16, max: i16, value: i16) {
        let t = f32::from(value - min) / f32::from(max - min);
        self.c
            .text(name, rect(r.x, r.y, 86., r.h), 16., Face::Body, TEXT, false);
        let slider = rect(r.x + 90., r.y, r.w - 130., r.h);
        let rail = rect(slider.x, slider.cy() - 2., slider.w, 4.);
        self.c.fill(rail.inset(-2.), INK);
        self.c.fill(rail, EDGE);
        self.c
            .fill(rect(rail.x, rail.y, rail.w * t, 4.), rgb(0xda8346));
        self.c.jewel(
            slider.x + slider.w * t,
            slider.cy(),
            if slider.has(self.mouse) { 22. } else { 18. },
        );
        if !matches!(action, Control(_)) {
            self.c.label(
                &value.to_string(),
                rect(r.right() - 36., r.y, 36., r.h),
                16.,
                MUTED,
            );
        }
        self.hit(slider, Action::Inspect(action), name);
    }

    fn strip(&mut self, r: Rect, colors: &[u32]) {
        let step = r.w / colors.len() as f32;
        for (i, &color) in colors.iter().enumerate() {
            self.c
                .fill(rect(r.x + step * i as f32, r.y, step, r.h), rgb(color));
        }
    }
    fn lookup_panel(&mut self, r: Rect, search: &lospec::Search) {
        let row = |y, h| rect(r.x, r.y + y, r.w, h);
        self.c.text(
            "Lospec palettes",
            row(0., 28.),
            18.,
            Face::Body,
            GOLD,
            false,
        );
        let field = rect(r.x, r.y + 33., r.w - 56., 36.);
        self.c.fill(field, INK);
        self.c
            .edge(field, 1., if search.typing { GOLD } else { EDGE });
        let input = if search.query.is_empty() {
            "Name or link".to_owned()
        } else {
            let start = search
                .query
                .char_indices()
                .rev()
                .nth(20)
                .map_or(0, |(i, _)| i);
            format!(
                "{}{}",
                &search.query[start..],
                if search.typing { "|" } else { "" }
            )
        };
        self.c
            .text(&input, field.inset(5.), 16., Face::Body, TEXT, false);
        self.hit(
            field,
            Action::Inspect(Lospec),
            "Palette name, slug or Lospec link",
        );
        self.button(
            rect(r.right() - 52., field.y, 52., field.h),
            Action::Inspect(Find),
            "Find",
            false,
        );
        if search.entries.is_empty() {
            let msg = if search.message.is_empty() {
                "Try ENDESGA 32"
            } else {
                &search.message
            };
            self.c.label(msg, row(88., 38.), 16., MUTED);
        }
        let stride = ((r.h - 133.) / 4.).min(82.);
        for (i, p) in search
            .entries
            .iter()
            .enumerate()
            .skip(search.page * 4)
            .take(4)
        {
            let item = row(82. + (i % 4) as f32 * stride, stride - 4.);
            self.c.fill(item, INK);
            let name = format!("{}  ·  {}", p.name, p.colors.len());
            self.c.text(
                &name,
                rect(item.x + 6., item.y, item.w - 12., item.h * 0.53),
                16.,
                Face::Body,
                TEXT,
                false,
            );
            self.strip(
                rect(
                    item.x + 6.,
                    item.y + item.h * 0.54,
                    item.w - 12.,
                    item.h * 0.36,
                ),
                &p.colors,
            );
            if item.has(self.mouse) {
                self.c.edge(item, 1., GOLD);
            }
            self.hit(item, Action::Inspect(Result(i)), &p.author);
        }
        let more = search.entries.len() > 4;
        self.button(
            rect(
                r.x,
                r.bottom() - 43.,
                if more { r.w - 90. } else { r.w },
                36.,
            ),
            Action::Inspect(Back),
            "Back",
            false,
        );
        if more {
            self.button(
                rect(r.right() - 85., r.bottom() - 43., 40., 36.),
                Action::Inspect(Results(-1)),
                "‹",
                false,
            );
            self.button(
                rect(r.right() - 42., r.bottom() - 43., 40., 36.),
                Action::Inspect(Results(1)),
                "›",
                false,
            );
        }
    }
    fn output_panel(&mut self, r: Rect, output: &crate::rpg_color::output::Output) {
        let row = |y, h| rect(r.x, r.y + y, r.w, h);
        self.c.text(
            "Output palette",
            rect(r.x, r.y, r.w - 76., 35.),
            17.,
            Face::Body,
            GOLD,
            false,
        );
        self.button(
            rect(r.right() - 72., r.y, 72., 34.),
            Action::Inspect(Lospec),
            "Lospec",
            false,
        );
        self.c.fill(row(42., 36.), INK);
        self.cycle(
            row(42., 36.),
            output.palette.as_ref().map_or("Off", |p| &p.name),
            Palette,
        );
        let Some(palette) = &output.palette else {
            self.c
                .label("Choose a palette above", row(102., 32.), 17., TEXT);
            self.c
                .label("Applies to 3D and Play", row(136., 28.), 16., MUTED);
            return;
        };
        let band = row(86., 22.);
        self.strip(band, &palette.colors);
        let detail = if palette.author.is_empty() {
            format!("{} colors", palette.colors.len())
        } else {
            format!("{} colors  ·  {}", palette.colors.len(), palette.author)
        };
        self.c
            .text(&detail, row(110., 26.), 15., Face::Body, MUTED, false);
        let slider = |ui: &mut Self, y, field: OutputField| {
            let (label, min, max, v) = field.spec(output);
            ui.slider(row(y, 40.), OutputSlider(field), label, min, max, v);
        };
        slider(self, 142., OutputField::Strength);
        self.c.fill(row(191., 1.), EDGE);
        self.c
            .text("Dithering", row(197., 31.), 17., Face::Body, GOLD, false);
        let n = output.dither.side();
        let name = if n == 0 {
            "Off".to_string()
        } else {
            format!("Bayer {n} × {n}")
        };
        self.c.fill(row(233., 36.), INK);
        self.cycle(row(233., 36.), &name, Pattern);
        if n != 0 {
            slider(self, 277., OutputField::Amount);
            slider(self, 321., OutputField::Scale);
        }
    }
    fn swatches(&mut self, r: Rect, colors: &[u32], selected: Option<u32>) {
        let columns = match colors.len() {
            0..=16 => 8,
            17..=50 => 10,
            n => ((n as f32 * r.w / r.h).sqrt().ceil() as usize).max(1),
        };
        let size = (r.w / columns as f32).min(r.h / colors.len().div_ceil(columns) as f32);
        let x = r.cx() - size * columns as f32 / 2.;
        for (i, &color) in colors.iter().enumerate() {
            let tile = rect(
                x + (i % columns) as f32 * size,
                r.y + (i / columns) as f32 * size,
                size,
                size,
            );
            let on = selected == Some(color);
            self.c.fill(tile.inset(1.), rgb(color));
            self.c.edge(
                tile,
                if on { 2. } else { 1. },
                if on {
                    GOLD
                } else if tile.has(self.mouse) {
                    WHITE
                } else {
                    INK
                },
            );
            self.hit(
                tile,
                Action::Inspect(Swatch(color)),
                &format!("#{color:06X}"),
            );
        }
    }
}

impl Editor {
    pub(super) fn style_panel(&mut self, p: Rect) {
        let draft = self.draft.as_ref().unwrap();
        let asset = draft.book.current();
        let style = asset.technique;
        let look = &asset.colors;
        let grade = look.grade();
        let (palette, swatches) = look
            .palette
            .as_ref()
            .map_or(("Original", NATIVE.as_slice()), |v| {
                (v.name.as_str(), v.colors.as_slice())
            });
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.panel(p);
        let (x, w) = (p.x + 14., p.w - 28.);
        let row = |y, h| rect(x, p.y + y, w, h);
        ui.c.text("Style", row(3., 44.), 22., Face::Title, TEXT, false);
        ui.button(
            rect(x + w - 143., p.y + 9., 84., 32.),
            Action::Inspect(Duplicate),
            "Duplicate",
            false,
        );
        ui.button(
            rect(x + w - 56., p.y + 9., 56., 32.),
            Action::Inspect(Reset),
            "Reset",
            false,
        );
        let selector = row(50., 38.);
        ui.c.fill(selector, INK);
        for (left, delta, label) in [(x, -1, "‹"), (x + w - 35., 1, "›")] {
            ui.button(
                rect(left, selector.y, 35., 38.),
                Action::Style(delta),
                label,
                false,
            );
        }
        let name = rect(x + 36., selector.y, w - 72., 38.);
        if let Some(input) = &draft.rename {
            ui.c.edge(name, 1., GOLD);
            ui.c.label(&format!("{input}|"), name.inset(3.), 16., TEXT);
        } else {
            ui.c.label(
                &asset.name,
                rect(name.x + 2., name.y, name.w - 22., name.h),
                17.,
                if name.has(self.mouse) { GOLD } else { TEXT },
            );
            ui.icon(
                rect(name.right() - 23., name.cy() - 11., 22., 22.),
                Action::Inspect(Rename),
                &[
                    0x006, 0x00f, 0x017, 0x02a, 0x054, 0x0a8, 0x150, 0x2a0, 0x340, 0x380,
                ],
                "Rename style",
                false,
                true,
            );
            ui.hit(name, Action::Inspect(Rename), "Rename style");
        }
        for (i, (section, title)) in [
            (Tab::Rendering, "Rendering"),
            (Tab::Atmosphere, "Atmosphere"),
            (Tab::Artwork, "Artwork"),
            (Tab::Fx, "Color FX"),
            (Tab::Output, "Output"),
        ]
        .iter()
        .enumerate()
        {
            let (col, y, width) = if i < 2 {
                (i, 98., (w + 3.) / 2.)
            } else {
                (i - 2, 136., (w + 3.) / 3.)
            };
            let r = rect(x + col as f32 * width, p.y + y, width - 3., 35.);
            ui.button(
                r,
                Action::Inspect(Section(*section)),
                title,
                draft.section == *section,
            );
        }
        let foot = p.h - 58.;
        let h = foot - 181.;
        let body = |y, height| row(181. + y, height);
        if let Some(search) = &draft.lospec {
            ui.lookup_panel(body(0., h), search);
        } else if draft.section == Tab::Output {
            ui.output_panel(body(0., h), &look.output);
        } else if draft.ink.is_some() || draft.tint.is_some() {
            let (label, original) = if let Some(i) = draft.ink {
                (style.inks()[i].0, asset.settings().ink(style, i))
            } else {
                let i = draft.tint.unwrap();
                (FIELDS[i + 6].0, rgb(grade.colors[i]))
            };
            ui.c.fill(rect(x, p.y + 187., 25., 25.), original);
            ui.c.label(label, body(0., 36.), 18., GOLD);
            ui.c.text(
                if look.palette.is_some() {
                    "Artwork palette"
                } else {
                    "First Light"
                },
                body(41., 28.),
                16.,
                Face::Body,
                MUTED,
                false,
            );
            let color = original[..3]
                .iter()
                .fold(0, |acc, v| (acc << 8) | (v * 255.).round() as u32);
            if look.palette.is_some() {
                ui.swatches(body(71., 79.), swatches, Some(color));
                ui.c.text(
                    "First Light",
                    body(152., 26.),
                    16.,
                    Face::Body,
                    MUTED,
                    false,
                );
            }
            let y = if look.palette.is_some() { 182. } else { 71. };
            ui.swatches(body(y, h - y - 54.), &NATIVE, Some(color));
            let input = body(h - 46., 36.);
            let hex = rect(input.x, input.y, input.w - 72., 36.);
            ui.number(
                hex,
                Number::Hex,
                &format!("Hex  #{color:06X}"),
                &self.number,
            );
            ui.button(
                rect(hex.right() + 5., input.y, 67., 36.),
                Action::Inspect(Back),
                "Back",
                false,
            );
        } else if matches!(draft.section, Tab::Rendering | Tab::Atmosphere) {
            let atmosphere = draft.section == Tab::Atmosphere;
            if atmosphere {
                ui.c.text(
                    "Scene lighting",
                    body(0., 38.),
                    18.,
                    Face::Body,
                    GOLD,
                    false,
                );
            } else {
                ui.c.text("Technique", body(0., 27.), 16., Face::Body, GOLD, false);
                ui.c.fill(body(29., 38.), INK);
                ui.cycle(body(29., 38.), style.name(), Technique);
            }
            let inks = style.inks();
            let fields = style.controls(atmosphere);
            let count = inks.len();
            let cols = if count > 8 { count.div_ceil(2) } else { count };
            let ink_area = if atmosphere {
                0.
            } else if count > 8 {
                106.
            } else {
                72.
            };
            let top = if atmosphere { 44. } else { 73. };
            let spacing = ((h - top - 6. - ink_area) / fields.len() as f32).min(58.);
            for (i, &key) in fields.iter().enumerate() {
                let (name, min, _, max) = key.spec();
                let line = body(top + i as f32 * spacing, spacing);
                ui.slider(
                    line,
                    Control(key),
                    name,
                    min,
                    max,
                    asset.settings().get(key),
                );
                ui.numeric_value(
                    rect(line.right() - 36., line.y, 36., line.h),
                    Number::Control(key),
                    &asset.settings().get(key).to_string(),
                    &self.number,
                );
            }
            if !atmosphere {
                let y = top + 6. + fields.len() as f32 * spacing;
                ui.c.fill(body(y, 1.), EDGE);
                let label = match style {
                    Style::FirstLight => "Ambient  /  Fog",
                    Style::Gothic => "Stone  /  Fire  /  Fog",
                    Style::Classic => "Ink  /  Stone  /  Warm  /  Cool",
                    Style::Woodcut => "Ink  /  Paper",
                    Style::Storybook => "Ink and paint",
                };
                ui.c.text(label, body(y + 2., 29.), 16., Face::Body, GOLD, false);
                let size = w / cols as f32;
                for (i, &(title, _)) in inks.iter().enumerate() {
                    let tile = rect(
                        x + size * (i % cols) as f32,
                        p.y + 181. + y + 32. + (i / cols) as f32 * 33.,
                        size,
                        33.,
                    );
                    ui.c.fill(tile.inset(1.5), asset.settings().ink(style, i));
                    ui.c.edge(tile, 1.5, if tile.has(self.mouse) { GOLD } else { INK });
                    ui.hit(tile, Action::Inspect(Ink(i)), title);
                }
            }
        } else if draft.section == Tab::Artwork {
            for (i, title) in ["First Light", "Classic"].iter().enumerate() {
                let classic = i == 1;
                let width = (w + 4.) / 2.;
                let button = rect(x + i as f32 * width, body(0., 32.).y, width - 4., 32.);
                ui.c.button(button, classic == draft.classic, button.has(self.mouse));
                ui.c.label(
                    title,
                    button,
                    16.,
                    if classic == draft.classic { INK } else { TEXT },
                );
                ui.hit(
                    button,
                    Action::Inspect(ArtSet(classic)),
                    "Artwork for the entire project",
                );
            }
            for (i, (mode, title)) in [
                (PropMode::Objects, "3D Objects"),
                (PropMode::Billboards, "Billboards"),
            ]
            .into_iter()
            .enumerate()
            {
                let width = (w + 4.) / 2.;
                let button = rect(x + i as f32 * width, body(36., 32.).y, width - 4., 32.);
                ui.button(
                    button,
                    Action::Inspect(Props(mode)),
                    title,
                    mode == draft.props,
                );
            }
            ui.c.fill(body(74., 32.), INK);
            ui.cycle(body(74., 32.), palette, Palette);
            ui.strip(rect(x, p.y + 296., w - 78., 16.), swatches);
            ui.button(
                rect(x + w - 72., p.y + 289., 72., 30.),
                Action::Inspect(Lospec),
                "Lospec",
                false,
            );
            let brush = self.lib.brush(self.brush);
            let uv = self.lib.uv(self.brush, self.frame);
            let source = draft
                .source
                .filter(|&(id, _)| id == self.brush)
                .map(|(_, c)| c);
            let mapped = source.and_then(|s| look.fx.recolors.get(&self.brush)?.get(&s).copied());
            if brush.frames.len() > 1 {
                ui.cycle(
                    body(141., 31.),
                    &format!("{}  {}/{}", brush.name, self.frame + 1, brush.frames.len()),
                    Frame,
                );
            } else {
                ui.c.label(&brush.name, body(141., 31.), 17., TEXT);
            }
            let block = body(174., (h * 0.20).min(105.).min((h - 344.).max(42.)));
            let left = rect(x, block.y, w * 0.48, block.h);
            let right = rect(x + w * 0.52, block.y, w * 0.48, block.h);
            for box_r in [left, right] {
                ui.c.fill(box_r, INK);
                ui.c.edge(box_r, 1., EDGE);
            }
            let image = left.inset(3.).fit(uv.w, uv.h);
            ui.c.sprite(image, uv, WHITE);
            ui.c.world_sprite(right.inset(3.).fit(uv.w, uv.h), uv, WHITE);
            ui.hit(image, Action::Inspect(Pick), "Pick a source color");
            let y = block.bottom();
            if let Some(color) = source {
                ui.c.fill(rect(x, y + 5., 22., 22.), rgb(color));
                ui.c.label(
                    "Choose replacement",
                    rect(x + 24., y, w - 24., 31.),
                    16.,
                    TEXT,
                );
            } else {
                ui.c.label("Pick a pixel on the left", rect(x, y, w, 31.), 16., TEXT);
            }
            ui.swatches(rect(x, y + 33., w, p.y + foot - y - 80.), swatches, mapped);
            ui.button(
                row(foot - 42., 34.),
                Action::Inspect(ClearBrush),
                "Clear brush changes",
                false,
            );
        } else {
            ui.c.fill(body(0., 36.), INK);
            ui.cycle(
                body(0., 36.),
                if look.fx.active == 0 {
                    "Neutral"
                } else {
                    &grade.name
                },
                Grade,
            );
            ui.color_slider(body(40., 38.), None, i16::from(look.strength));
            for (i, name) in ["Tone", "Tint", "FX"].iter().enumerate() {
                let tab = rect(x + i as f32 * w / 3., p.y + 263., w / 3. - 1., 36.);
                ui.button(tab, Action::Inspect(Page(i)), name, draft.page == i);
            }
            let fields = match draft.page {
                0 => 0..6,
                1 => 6..10,
                _ => 10..15,
            };
            let spacing = ((h - 130.) / fields.len() as f32).min(56.);
            for (line, i) in fields.enumerate() {
                let mut r = body(124. + line as f32 * spacing, spacing);
                if draft.page == 1 {
                    let tile = rect(x, r.cy() - 13., 26., 26.);
                    ui.c.fill(tile, rgb(grade.colors[i - 6]));
                    ui.c.edge(tile, 1., if tile.has(self.mouse) { GOLD } else { EDGE });
                    ui.hit(tile, Action::Inspect(Tint(i - 6)), "Change color");
                    r.x += 31.;
                    r.w -= 31.;
                }
                ui.color_slider(r, Some(i), grade.values[i]);
            }
        }
        ui.c.fill(row(foot, 1.), EDGE);
        let w3 = (w - 8.) * 0.31;
        ui.button(
            rect(x, p.bottom() - 48., w3, 38.),
            Action::Inspect(Cancel),
            "Cancel",
            false,
        );
        ui.button(
            rect(x + w3 + 4., p.bottom() - 48., w - w3 * 2. - 8., 38.),
            Action::Inspect(Compare),
            "Compare",
            matches!(self.drag, Some(Drag::Compare)),
        );
        ui.button(
            rect(x + w - w3, p.bottom() - 48., w3, 38.),
            Action::Inspect(Apply),
            "Apply",
            true,
        );
    }
}
