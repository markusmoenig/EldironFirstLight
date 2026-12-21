use super::*;
use crate::editor::creator::{BEARDS, Creator, Edit as E, HAIRSTYLES};
use crate::rpg_rules::encounter::{Rules, Slot};
use direction::{Costume, HUMAN, PORTRAIT};

// Draw once per visit, at the same coarse resolution as the lantern. The
// floor recedes into the wall and catches some of the light from the left.
pub(in crate::editor) fn creator_stage() -> RgbaImage {
    let hash = |x: i32, y: i32| {
        let mut n = (x as u32).wrapping_mul(314159) ^ (y as u32).wrapping_mul(8675309);
        n = (n ^ (n >> 13)).wrapping_mul(0x85ebca6b);
        ((n ^ (n >> 16)) % 15) as f32 - 7.
    };
    RgbaImage::from_fn(264, 210, |x, y| {
        let (x, y) = (x as i32, y as i32);
        let dx = (x - 132) as f32;
        let dy = (y - 183) as f32;
        let floor = y >= 163;
        let (u, v) = if floor {
            let z = 1. + (y - 163) as f32 / 20.;
            ((dx * 2.4 / z) as i32 + 500, (z.ln() * 40.) as i32)
        } else {
            (x + 35, y + 4)
        };
        let row = v / 14;
        let width = 30 + (hash(0, row) as i32);
        let u = u + row % 2 * 17;
        let col = u / width;
        let a = u % width;
        let b = v % 14;
        let grain = hash(x, y) * 0.52 + hash(x / 3, y / 3) * 0.45;
        let chip = hash(x / 2, y / 2) > 5.;
        let crack = if b == 0
            || a == 0
            || (floor && (a == 1 || b == 1))
            || (a.min(width - a) + b.min(14 - b) <= 2)
        {
            -14.
        } else if b == 1 || a == 1 {
            if chip { -7. } else { 6. }
        } else if b >= 12 || a == width - 1 || chip && b == 2 {
            -6.
        } else {
            0.
        };
        let lamp = if floor {
            (-(((x - 52) as f32 / 38.).powi(2) + (dy / 22.).powi(2))).exp() * 0.47
        } else {
            (-(((x - 54) as f32 / 33.).powi(2) + ((y - 46) as f32 / 35.).powi(2))).exp()
        };
        let shade = if floor {
            ((y - 163) as f32 / 12.).min(1.) * 31.
        } else {
            0.
        };
        let vignette = 1. - 0.48 * (dx / 140.).powi(2) - 0.23 * ((y - 108) as f32 / 110.).powi(2);
        let shadow = (dx / 44.).powi(2) + (dy / 6.).powi(2);
        let light = (grain + hash(col, row) * 0.8 + crack + shade + 6.).max(-7.);
        let ink = |base: f32, w: f32| {
            let value = (base + light + (w + light * 0.8) * lamp) * vignette;
            (if shadow < 1. {
                value * 0.22
            } else if shadow < 2. {
                value * 0.62
            } else {
                value
            })
            .clamp(3., 240.) as u8
        };
        image::Rgba([ink(12., 128.), ink(21., 71.), ink(34., 12.), 255])
    })
}

impl Editor {
    pub(super) fn draw_creator(&mut self) {
        self.hits.clear();
        self.plan = Plan::default();
        self.palette = Rect::default();
        let r = self.canvas.screen;
        let c = self.creator.as_ref().unwrap();
        let rules = &self.state.project.rules;
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        let w = r.w;
        let h = r.h;
        let left = (w * 0.22).min(392.);
        let right = (w * 0.27).clamp(343., 486.);
        let top = 74.;
        ui.panel(rect(0., 0., w, top));
        brand(&mut ui, 3.);
        for x in [247., 625.] {
            ui.c.fill(rect(x, 17., 2., 38.), EDGE);
        }
        ui.c.text(
            "Character Creator",
            rect(273., 0., 346., top),
            29.,
            Face::Title,
            TEXT,
            false,
        );
        ui.c.text(
            &rules.actors[&c.actor].name,
            rect(710., 0., w - 1065., top),
            23.,
            Face::Title,
            TEXT,
            false,
        );
        ui.control(rect(w - 338., 15., 147., 44.), E::Cancel, "Cancel", false);
        ui.control(rect(w - 167., 15., 149., 44.), E::Apply, "Apply", true);
        let l = rect(0., top, left, h - top);
        let m = rect(left, top, w - left - right, h - top);
        let p = rect(w - right, top, right, h - top);
        ui.panel(l);
        ui.panel(m);
        ui.panel(p);
        ui.presets(l, c, &self.lib);
        let kit = Costume {
            look: c.draft.look,
            ..Costume::resolve(rules, c.draft.gear)
        };
        ui.bust(&self.lib, kit, rect(640., 5., 64., 64.));
        ui.runway(m, c, &self.lib, kit);
        ui.c.frame(m);
        let w = (p.w - 35.) / 2.;
        for (i, label) in ["Appearance", "Equipment"].into_iter().enumerate() {
            ui.control(
                rect(p.x + 14. + i as f32 * (w + 7.), p.y + 13., w, 48.),
                E::Equipment(i == 1),
                label,
                c.equipment == (i == 1),
            );
        }
        let inner = rect(p.x + 19., p.y + 72., p.w - 38., p.h - 91.);
        if c.equipment {
            ui.outfit(inner, c, &self.lib, rules);
        } else {
            ui.appearance(inner, c);
        }
        if !c.equipment && (kit.body.is_some() || kit.head.is_some()) {
            ui.c.text(
                "Gear covers some choices",
                rect(inner.x, p.bottom() - 67., inner.w - 124., 40.),
                15.,
                Face::Body,
                MUTED,
                false,
            );
        }
        ui.control(
            rect(p.right() - 134., p.bottom() - 67., 115., 40.),
            E::Reset,
            "Reset",
            false,
        );
    }
}
impl Panel<'_> {
    fn control(&mut self, r: Rect, cmd: E, name: &str, on: bool) {
        self.c.button(r, on, r.has(self.mouse));
        self.c.text(
            name,
            r.inset(3.),
            if matches!(name, "‹" | "›") {
                30.
            } else if r.w < 106. {
                16.
            } else {
                19.
            },
            Face::Body,
            if on { INK } else { TEXT },
            true,
        );
        self.hit(r, Action::Create(cmd), name);
    }
    pub(super) fn bust(&mut self, lib: &Library, kit: Costume, r: Rect) {
        let uv = self
            .c
            .poses
            .actor_uv(lib, self.c.mapping.as_ref(), HUMAN, 0, PORTRAIT, Some(kit));
        self.c.sprite(r.fit(32., 32.), uv, WHITE);
    }
    fn presets(&mut self, r: Rect, c: &Creator, lib: &Library) {
        let x = r.x + 16.;
        let w = r.w - 32.;
        self.c.text(
            "Presets",
            rect(x + 3., r.y, w, 59.),
            25.,
            Face::Title,
            TEXT,
            false,
        );
        if c.pages() > 1 {
            for (i, d) in [-1, 1].into_iter().enumerate() {
                self.control(
                    rect(x + w - 78. + 41. * i as f32, r.y + 12., 37., 34.),
                    E::Page(d),
                    if i == 0 { "‹" } else { "›" },
                    false,
                );
            }
        }
        self.c.fill(rect(x, r.y + 58., w, 1.), EDGE);
        let cw = (w - 11.) / 2.;
        let ch = (r.h - 240.) / 4.;
        for j in 0..8 {
            let i = c.page * 8 + j;
            let Some((name, look)) = c.preset(i) else {
                continue;
            };
            let cell = rect(
                x + (j % 2) as f32 * (cw + 11.),
                r.y + 70. + (j / 2) as f32 * (ch + 11.),
                cw,
                ch,
            );
            let selected = c.draft.look == look;
            self.c.fill(cell, INK);
            self.c.edge(
                cell,
                if selected { 3. } else { 1.5 },
                if selected || cell.has(self.mouse) {
                    GOLD
                } else {
                    EDGE
                },
            );
            self.bust(
                lib,
                Costume {
                    look,
                    ..Default::default()
                },
                rect(cell.x + 4., cell.y + 6., cw - 8., ch - 36.),
            );
            let label = if name.chars().count() > 14 {
                format!("{}…", name.chars().take(13).collect::<String>())
            } else {
                name.to_string()
            };
            self.c.text(
                &label,
                rect(cell.x + 4., cell.bottom() - 31., cw - 8., 27.),
                16.,
                Face::Title,
                TEXT,
                true,
            );
            self.hit(cell, Action::Create(E::Preset(i)), name);
            if i >= 8 {
                self.control(
                    rect(cell.right() - 29., cell.y + 3., 26., 25.),
                    E::Remove(i),
                    "×",
                    false,
                );
            }
        }
        let save = rect(x, r.bottom() - 122., w, 46.);
        let dice = rect(x, r.bottom() - 69., w, 46.);
        if c.can_save() {
            self.preset_button(save, E::Save, SAVE, "Save preset");
        } else {
            self.c.label("Preset library full", save, 16., MUTED);
        }
        self.preset_button(
            dice,
            E::Random,
            &[
                0x7fe, 0xfff, 0xcff, 0xcff, 0xfff, 0xf9f, 0xf9f, 0xfff, 0xff3, 0xff3, 0xfff, 0x7fe,
            ],
            "Randomize",
        );
    }
    fn preset_button(&mut self, r: Rect, cmd: E, icon: &[u16], text: &str) {
        self.c.button(r, false, r.has(self.mouse));
        self.icon(
            rect(r.cx() - 82., r.cy() - 19., 38., 38.),
            Action::Create(cmd),
            icon,
            text,
            false,
            true,
        );
        self.c
            .label(text, rect(r.cx() - 53., r.y, 140., r.h), 19., TEXT);
        self.hit(r, Action::Create(cmd), text);
    }
    fn runway(&mut self, r: Rect, c: &Creator, lib: &Library, kit: Costume) {
        let strip = (r.h * 0.2).clamp(146., 216.);
        let stage = rect(r.x, r.y, r.w, r.h - strip - 85.);
        self.c
            .sprite(stage, rect(0., direction::END as f32, 264., 210.), WHITE);
        let lamp = stage.h.min(stage.w * 0.86) / 6.;
        let lx = stage.x + stage.w * 0.20;
        let ly = stage.y + stage.h * 0.221;
        let step = lamp / 28.;
        for (x, y, w, h) in [
            (-22., -22., 5., 18.),
            (-22., -22., 24., 4.),
            (-2., -22., 4., 11.),
            (-23., -8., 7., 5.),
        ] {
            self.c
                .fill(rect(lx + x * step, ly + y * step, w * step, h * step), INK);
            self.c.fill(
                rect(
                    lx + (x + 1.) * step,
                    ly + (y + 1.) * step,
                    (w - 2.) * step,
                    (h - 2.) * step,
                ),
                rgb(0x674335),
            );
        }
        for j in 0..10 {
            self.c.fill(
                rect(
                    lx + (j as f32 - 18.) * step,
                    ly - (j as f32 + 10.) * step,
                    step * 2.,
                    step * 2.,
                ),
                rgb(0x452921),
            );
        }
        self.c.glow(lx, ly, lamp * 1.7, [1., 0.47, 0.11, 0.29]);
        self.c.ornament(
            rect(lx - lamp * 0.42, ly - lamp * 0.5, lamp * 0.84, lamp),
            rect(0., 64., 20., 24.),
            WHITE,
        );
        let clips = lib.clips(HUMAN);
        let f = clips[c.pose].at(c.seconds());
        let height = (stage.h * 0.78).min(stage.w * 1.06);
        let sprite = rect(
            stage.cx() - height / 4.,
            stage.y + stage.h * 0.89 - height,
            height / 2.,
            height,
        );
        let uv = self
            .c
            .poses
            .actor_uv(lib, self.c.mapping.as_ref(), HUMAN, f, c.view, Some(kit));
        self.c.sprite(sprite, uv, WHITE);
        for (x, d, label) in [(r.x + 23., -1, "‹"), (r.right() - 69., 1, "›")] {
            self.control(
                rect(x, stage.cy() + 12., 46., 48.),
                E::Turn(d),
                label,
                false,
            );
        }
        self.c.edge(stage, 2., INK);
        let track = rect(r.x + 19., stage.bottom() + 10., r.w - 38., 44.);
        let pause = &[0x39c; 9];
        self.icon(
            rect(track.x, track.y, 46., 44.),
            Action::Create(E::Pause),
            if c.paused { PLAY } else { pause },
            if c.paused { "Play" } else { "Pause" },
            false,
            false,
        );
        let step = (track.w - 57.) / 6.;
        for (j, clip) in clips.iter().enumerate() {
            self.control(
                rect(track.x + 59. + step * j as f32, track.y, step - 3., 44.),
                E::Pose(j),
                clip.name,
                c.pose == j,
            );
        }
        self.c.fill(rect(r.x, track.bottom() + 11., r.w, 1.), EDGE);
        let row = rect(r.x + 15., r.bottom() - strip - 7., r.w - 30., strip - 12.);
        self.c.fill(row, INK);
        for i in 0..8 {
            let cell = rect(row.x + i as f32 * row.w / 8., row.y, row.w / 8., row.h);
            let uv = self
                .c
                .poses
                .actor_uv(lib, self.c.mapping.as_ref(), HUMAN, f, i, Some(kit));
            self.c.sprite(cell.inset(7.).fit(32., 64.), uv, WHITE);
            if c.view == i || cell.has(self.mouse) {
                self.c.edge(cell.inset(1.), 2., GOLD);
            }
            self.hit(
                cell,
                Action::Create(E::View(i)),
                direction::ROWS[i as usize],
            );
        }
    }

    fn subtitle(&mut self, r: Rect, s: &str) {
        self.c.text(s, r, 23., Face::Title, TEXT, false);
        self.c.fill(rect(r.x, r.bottom(), r.w, 1.), EDGE);
    }
    fn picker(&mut self, r: Rect, value: &str, prev: E, next: E) {
        let w = r.h.min(40.);
        self.control(rect(r.x, r.y, w, r.h), prev, "‹", false);
        self.control(rect(r.right() - w, r.y, w, r.h), next, "›", false);
        let mid = rect(r.x + w + 3., r.y, r.w - 2. * w - 6., r.h);
        self.c.fill(mid, INK);
        self.c.edge(mid, 1., EDGE);
        self.c.text(
            value,
            mid.inset(2.),
            if mid.w < 131. { 15. } else { 18. },
            Face::Body,
            TEXT,
            true,
        );
        self.hit(mid, Action::Create(next), "Next");
    }
    fn dye_swatches(&mut self, r: Rect, ramps: [[u8; 4]; 7], selected: u8, cmd: fn(u8) -> E) {
        let gap = (r.w / 38.).max(4.);
        let w = ((r.w - gap * 6.) / 7.).min(r.h);
        for (i, ramp) in ramps.into_iter().enumerate() {
            let color = |ink| {
                let index = match ink {
                    b'0'..=b'9' => ink - b'0',
                    b'a'..=b'z' => 10 + ink - b'a',
                    _ => 36 + ink - b'A',
                };
                rgb(colors::NATIVE[index as usize])
            };
            let (base, shade) = (color(ramp[2]), color(ramp[1]));
            let chip_color = std::array::from_fn(|i| base[i] * 0.75 + shade[i] * 0.25);
            let chip = rect(r.x + i as f32 * (r.w - w) / 6., r.cy() - w * 0.5, w, w);
            self.c.fill(chip, INK);
            self.c.fill(chip.inset(2.), chip_color);
            self.c.fill(
                rect(chip.x + 3., chip.y + 2., w - 6., 2.),
                [1., 1., 1., 0.2],
            );
            if selected == i as u8 || chip.has(self.mouse) {
                self.c.edge(chip.inset(-2.), 2., GOLD);
            }
            self.hit(chip, Action::Create(cmd(i as u8)), "Choose color");
        }
    }
    fn appearance(&mut self, r: Rect, c: &Creator) {
        use direction::{CLOTH, HAIR, HIDE, SKINS};
        let a = c.draft.look;
        let scale = ((r.h - 60.) / 724.).min(1.23);
        let row = |y: f32, h: f32| rect(r.x, r.y + y * scale, r.w, h * scale);
        self.subtitle(row(0., 44.), "Body");
        let w = (r.w - 9.) / 2.;
        for (i, s) in ["Male", "Female"].into_iter().enumerate() {
            self.control(
                rect(r.x + i as f32 * (w + 9.), row(57., 0.).y, w, 41. * scale),
                E::Female(i == 1),
                s,
                a.female == (i == 1),
            );
        }
        for (y, s) in [
            (132., "Skin"),
            (190., "Face"),
            (315., "Style"),
            (369., "Beard"),
            (416., "Hair color"),
            (574., "Tunic"),
            (638., "Leather"),
            (698., "Cut"),
        ] {
            self.c
                .text(s, row(y - 19., 38.), 18., Face::Body, TEXT, false);
        }
        let sub = |y: f32, x: f32| {
            let a = row(y - 19., 38.);
            rect(a.x + x, a.y, a.w - x, a.h)
        };
        self.dye_swatches(sub(132., r.w * 0.236), SKINS, a.skin, E::Skin);
        let x = r.w * 0.293;
        self.picker(
            sub(190., x),
            &format!("{:02}", a.face + 1),
            E::Face(-1),
            E::Face(1),
        );
        self.c.fill(rect(r.x, row(230., 0.).y, r.w, 1.), EDGE);
        self.subtitle(row(235., 45.), "Hair");
        self.picker(
            sub(315., x),
            HAIRSTYLES[a.hair as usize],
            E::Hair(-1),
            E::Hair(1),
        );
        self.picker(
            sub(369., x),
            BEARDS[a.beard as usize],
            E::Beard(-1),
            E::Beard(1),
        );
        self.dye_swatches(row(436., 44.), HAIR, a.hair_color, E::HairColor);
        self.c.fill(rect(r.x, row(498., 0.).y, r.w, 1.), EDGE);
        self.subtitle(row(502., 44.), "Clothing dyes");
        self.dye_swatches(sub(574., r.w * 0.23), CLOTH, a.tunic, E::Tunic);
        self.dye_swatches(sub(638., r.w * 0.23), HIDE, a.leather, E::Leather);
        self.picker(sub(698., x), a.garment.label(), E::Cut(-1), E::Cut(1));
    }
    fn outfit(&mut self, r: Rect, c: &Creator, lib: &Library, rules: &Rules) {
        self.subtitle(rect(r.x, r.y, r.w, 46.), "Starting equipment");
        let step = ((r.h - 213.) / 4.).min(132.);
        for (j, &slot) in Slot::ALL.iter().enumerate() {
            let y = r.y + 57. + step * j as f32;
            let item = c.draft.gear.get(slot).and_then(|id| rules.items.get(&id));
            self.c
                .label(slot.label(), rect(r.x, y, r.w, 29.), 18., GOLD);
            let icon = rect(r.x, y + 34., 46., 46.);
            self.c.fill(icon, INK);
            if let Some(i) = item {
                self.glyph(lib, i.icon, icon.inset(2.));
            }
            self.picker(
                rect(r.x + 55., y + 34., r.w - 55., 46.),
                item.map_or("Empty", |i| i.name.as_str()),
                E::Gear(slot, -1),
                E::Gear(slot, 1),
            );
        }
        let y = r.y + 57. + 4. * step;
        self.subtitle(
            rect(r.x, y, r.w, 42.),
            &format!("Protection   {}", c.draft.gear.protection(rules)),
        );
        for (j, s) in [
            "Apply adds missing items to the bag.",
            "Unequipped items stay in the bag.",
        ]
        .iter()
        .enumerate()
        {
            self.c
                .label(s, rect(r.x, y + 51. + 25. * j as f32, r.w, 25.), 16., MUTED);
        }
    }
}
