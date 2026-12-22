use super::super::scripts;
use super::super::{
    encounter::Field,
    graph::{Command as G, GROUPS, Graph, Kind, choices, graph_area, operands, text_field},
};
use super::*;
use crate::rpg_rules::{
    behavior::{Output, OutputPort},
    encounter::{Kind as Op, Step},
};

pub(super) fn port_color(out: Output) -> Color {
    match out {
        Output::Next => rgb(0xe3d4ae),
        Output::Yes => rgb(0x9dda84),
        Output::No => rgb(0xf69278),
    }
}
pub(super) fn tone(k: Option<Kind>) -> (Color, Color) {
    match k {
        Some(Kind::Op(k)) if k.branch() => tone(Some(Kind::Check)),
        Some(Kind::Op(
            Op::Guard
            | Op::Wander
            | Op::Stay
            | Op::SetReaction
            | Op::Set
            | Op::Clear
            | Op::Xp
            | Op::Gold
            | Op::Recruit,
        )) => (rgb(0x93c884), rgb(0x30462c)),
        Some(Kind::Op(Op::Shop | Op::Teach | Op::Healer)) => tone(Some(Kind::Give)),
        Some(Kind::Op(_)) => tone(Some(Kind::Say)),
        None => (rgb(0xffc976), rgb(0x51371d)),
        Some(Kind::Check) => (rgb(0xecc46d), rgb(0x3f341e)),
        Some(Kind::Cast | Kind::Action(_)) => (rgb(0x84e4d2), rgb(0x234446)),
        Some(Kind::Give | Kind::Take) => (rgb(0x92cbee), rgb(0x24405a)),
        Some(Kind::Unlock) => tone(Some(Kind::Say)),
        Some(Kind::Drain) => (rgb(0xf3a893), rgb(0x542e2e)),
        Some(Kind::Say) => (rgb(0xd9aaeb), rgb(0x3c304a)),
    }
}

fn icon(kind: Kind) -> BrushId {
    match kind {
        Kind::Check | Kind::Unlock | Kind::Op(Op::Missing | Op::Used) => 480,
        Kind::Action(a) => a.icon(),
        Kind::Cast | Kind::Op(Op::Teach) => 503,
        Kind::Drain | Kind::Op(Op::Damage) => 353,
        Kind::Give | Kind::Take | Kind::Op(Op::Gold | Op::Shop) => 443,
        Kind::Op(Op::Wander | Op::Stay | Op::SetReaction | Op::Guard) => 729,
        Kind::Op(Op::Hours) => 296,
        Kind::Op(Op::Time) => 564,
        Kind::Op(Op::Active | Op::Complete | Op::Finish | Op::Update | Op::Start) => 686,
        Kind::Op(Op::Reaction) => 768,
        Kind::Op(Op::Chance) => 436,
        Kind::Op(Op::Attribute) => 353,
        Kind::Op(Op::Always) => 606,
        Kind::Op(Op::Property | Op::Modify) => 399,
        Kind::Op(Op::Choice) => 372,
        Kind::Op(Op::Travel | Op::Walk) => 452,
        Kind::Op(Op::Sound) => 406,
        Kind::Op(Op::Healer) => 425,
        Kind::Op(Op::Tint | Op::Reset | Op::Quake) => 761,
        Kind::Op(Op::Open | Op::Blocking) => 389,
        Kind::Op(Op::Set | Op::Clear | Op::Flag) => 289,
        _ => 307,
    }
}
fn bevel_card(c: &mut Canvas, r: Rect, color: Color) {
    bevel(c, r, r.w * 0.035, color);
}
fn dim(mut c: Color, k: f32) -> Color {
    for v in &mut c[..3] {
        *v *= k;
    }
    c
}
fn bevel(c: &mut Canvas, r: Rect, d: f32, color: Color) {
    let d = d.min(r.h / 2.).min(r.w / 2.);
    c.fill(rect(r.x, r.y + d, r.w, r.h - 2. * d), color);
    for i in 0..4 {
        let gap = [1., 0.5, 0.25, 0.125][i] * d;
        let y = i as f32 * d / 4.;
        for top in [r.y + y, r.bottom() - y - d / 4.] {
            c.fill(rect(r.x + gap, top, r.w - 2. * gap, d / 4. + 0.3), color);
        }
    }
}
fn diamond(c: &mut Canvas, r: Rect, color: Color) {
    // Horizontal runs are clipped at the edge of the graph just like cards.
    let rows = (r.h * c.scale).ceil().max(1.) as usize;
    let h = r.h / rows as f32;
    for i in 0..rows {
        let y = i as f32 * h;
        let inset = (0.5 - (y + 0.5 * h) / r.h).abs() * r.w * 0.96;
        c.fill(
            rect(r.x + inset, r.y + y, r.w - 2. * inset, h + 0.05),
            color,
        );
    }
}
fn socket(c: &mut Canvas, x: f32, y: f32, z: f32, color: Color, filled: bool) {
    let d = (5. * z).max(3.);
    let area = rect(x - d, y - d, 2. * d, 2. * d);
    bevel(c, area.inset(-1.3), d * 0.8, INK);
    bevel(c, area, d * 0.65, color);
    if !filled {
        bevel(c, area.inset(d * 0.4), d * 0.4, INK);
    }
}
pub(in crate::editor) fn wrapped(s: &str, limit: usize, max: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            if !line.is_empty() && line.chars().count() + word.chars().count() + 1 > limit {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            for ch in word.chars() {
                if line.chars().count() >= limit {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(ch);
            }
        }
        lines.push(line);
    }
    if lines.len() > max {
        lines.truncate(max);
        let last = lines.last_mut().unwrap();
        last.pop();
        last.push('…');
    }
    lines
}
fn title(kind: Kind) -> &'static str {
    match kind {
        Kind::Say => "Show dialogue",
        Kind::Op(Op::Attribute) => "Attribute check",
        _ => kind.label(),
    }
}
fn watch_title(g: &Graph) -> String {
    let v = g.event().settings.get(&0).cloned().unwrap_or_default();
    let value = if matches!(
        v.edge,
        crate::rpg_rules::encounter::Edge::Rises
            | crate::rpg_rules::encounter::Edge::Falls
            | crate::rpg_rules::encounter::Edge::Becomes
    ) {
        format!(" {}", v.threshold)
    } else {
        String::new()
    };
    let name = if !v.name.is_empty()
        && matches!(
            v.key,
            crate::rpg_rules::encounter::Key::Flag
                | crate::rpg_rules::encounter::Key::Skill
                | crate::rpg_rules::encounter::Key::Variable
                | crate::rpg_rules::encounter::Key::Stage
        ) {
        &v.name
    } else {
        v.key.label()
    };
    format!("{name} {}{value}", v.edge.label().to_lowercase())
}
fn wire(c: &mut Canvas, from: [f32; 2], to: [f32; 2], color: Color, z: f32) {
    let bend = ((to[0] - from[0]).abs() * 0.45 + (from[1] - to[1]).abs() * 0.18).clamp(36., 160.);
    let mut last = from;
    for i in 1..=32 {
        let t = i as f32 / 32.;
        let u = 1. - t;
        let a = t * t * (3. - 2. * t);
        let point = [
            from[0] + (to[0] - from[0]) * a + 3. * bend * u * t * (u - t),
            from[1] + (to[1] - from[1]) * a,
        ];
        let (x, y) = (point[0] - last[0], point[1] - last[1]);
        let width = 1.18 * z.sqrt() / x.hypot(y).max(0.001);
        let side = |p: [f32; 2], s: f32| [p[0] - s * width * y, p[1] + s * width * x];
        c.tri([side(last, -1.), side(last, 1.), side(point, 1.)], color);
        c.tri([side(last, -1.), side(point, 1.), side(point, -1.)], color);
        last = point;
    }
    c.tri(
        [
            [to[0] - 6. * z, to[1]],
            [to[0] - 16. * z, to[1] - 6. * z],
            [to[0] - 16. * z, to[1] + 6. * z],
        ],
        color,
    );
}

impl Panel<'_> {
    fn graph_button(&mut self, r: Rect, cmd: G, title: &str, on: bool) {
        self.button(r, Action::Graph(cmd), title, on)
    }
    pub(super) fn graph_field(
        &mut self,
        r: Rect,
        field: Field,
        value: &str,
        editing: &Option<(Field, String)>,
    ) {
        let active = editing.as_ref().filter(|(f, _)| *f == field);
        let text = active.map_or_else(|| value.to_owned(), |(_, s)| format!("{s}▏"));
        self.c.fill(r, INK);
        self.c.edge(
            r,
            1.,
            if active.is_some() || r.has(self.mouse) {
                GOLD
            } else {
                EDGE
            },
        );
        let lines = wrapped(&text, (r.w / 8.4).max(1.) as usize, usize::MAX);
        let clip = self.c.clip;
        self.c.clip = r;
        for (i, part) in lines.iter().enumerate() {
            self.c.label(
                part,
                rect(
                    r.x + 6.,
                    r.cy() - (lines.len() as f32) * 11. + i as f32 * 22.,
                    r.w - 12.,
                    22.,
                ),
                16.,
                TEXT,
            );
        }
        self.c.clip = clip;
        self.hit(r, Action::Rule(field, 0), value);
    }

    fn graph_cards(&mut self, g: &Graph, lib: &Library) {
        let z = g.zoom;
        self.c.clip = g.area;
        for w in &g.event().wires {
            let r = g.card(w.to);
            wire(
                self.c,
                g.port(w.from),
                [r.x, r.cy()],
                if g.trace.windows(2).any(|a| a == [w.from.node, w.to]) {
                    GOLD
                } else {
                    port_color(Output::Next)
                },
                z,
            );
        }
        if let Some(port) = g.pending
            && g.area.has(self.mouse)
        {
            wire(self.c, g.port(port), self.mouse, GOLD, z);
        }
        for id in std::iter::once(0).chain(g.ids()) {
            let card = g.card(id);
            let clipped = card.intersect(g.area);
            if clipped.w <= 0. || clipped.h <= 0. {
                continue;
            }
            let step = g.event().nodes.get(&id);
            let kind = g.kind(id);
            let (color, fill) = tone(kind);
            let active = id == g.focus || g.trace.contains(&id);
            let label = kind.map_or(g.label(), title);
            let summary = match step {
                None if g.action(id) == Some(scripts::Action::Cancel) => g
                    .event()
                    .settings
                    .get(&id)
                    .map_or_else(String::new, |s| s.name.clone()),
                None if g.action(id).is_some() => g.action(id).unwrap().summary(),
                None if g.trigger.watch() => watch_title(g),
                None if g.trigger == crate::rpg_rules::encounter::Trigger::Interact => {
                    g.behavior().prompt.clone()
                }
                None => g.library.map_or_else(
                    || g.behavior().prompt.clone(),
                    |b| b.tab.entry(g.rules(), b.id).0.to_owned(),
                ),
                Some(Step::Say(s)) => s.clone(),
                Some(Step::Cast { spell }) => g.rules().spells[spell].name.clone(),
                Some(Step::HasItem { item } | Step::TakeItem { item }) => {
                    g.rules().items[item].name.clone()
                }
                Some(Step::GiveItem { item, count }) => {
                    format!("{} × {count}", g.rules().items[item])
                }
                Some(Step::DrainHealth { amount }) => format!("−{amount} HP"),
                Some(Step::Unlock) => "This door".into(),
                Some(Step::Op(op)) => {
                    if op.kind == Op::Attribute {
                        format!("{} {}+", ["STR", "DEX", "INT"][op.extra as usize], op.value)
                    } else if op.kind == Op::Chance {
                        format!("{}%", op.value)
                    } else if matches!(op.kind, Op::Modify | Op::Property) {
                        let config = g.event().settings.get(&id).cloned().unwrap_or_default();
                        let key = if matches!(
                            config.key,
                            crate::rpg_rules::encounter::Key::Variable
                                | crate::rpg_rules::encounter::Key::Flag
                                | crate::rpg_rules::encounter::Key::Skill
                        ) {
                            &op.key
                        } else {
                            config.key.label()
                        };
                        let verb = if op.kind == Op::Modify {
                            config.mutation.label()
                        } else {
                            config.compare.label()
                        };
                        format!("{key} {} {}", verb.to_lowercase(), op.value)
                    } else if text_field(op.kind) {
                        op.key.clone()
                    } else {
                        operands(
                            op,
                            g.rules(),
                            g.maps.iter().map(|(id, name)| (*id, name.as_str())),
                        )
                        .into_iter()
                        .map(|(_, v)| v)
                        .collect::<Vec<_>>()
                        .join(" · ")
                    }
                }
            };
            let branch = g.outputs(id).len() == 2;
            let shape = if branch { diamond } else { bevel_card };
            let mut shadow = card;
            shadow.y += 4. * z;
            shape(self.c, shadow.inset(-1.), rgb(0x080a0d));
            if active || clipped.has(self.mouse) {
                shape(
                    self.c,
                    card.inset(-5. * z),
                    if id == g.focus {
                        rgb(0xffedb9)
                    } else if active {
                        GOLD
                    } else {
                        dim(color, 0.72)
                    },
                );
                shape(self.c, card.inset(-2. * z), INK);
            }
            shape(self.c, card, color);
            shape(
                self.c,
                card.inset(if branch { 2.4 * z } else { 1.65 * z }),
                if branch { fill } else { rgb(0x191c22) },
            );
            let stepicon = match step {
                Some(
                    Step::HasItem { item } | Step::GiveItem { item, .. } | Step::TakeItem { item },
                ) => Some(g.rules().items[item].icon),
                Some(Step::Cast { spell }) => Some(g.rules().spells[spell].icon),
                _ => kind.map(icon),
            };
            let mark = if branch {
                rect(card.cx() - 11. * z, card.y + 14. * z, 22. * z, 22. * z)
            } else {
                let body = card.inset(1.7 * z);
                let clip = self.c.clip;
                self.c.clip = clip.intersect(rect(body.x, body.y, body.w, 32. * z));
                bevel_card(self.c, body, dim(fill, 1.16));
                self.c.gradient(
                    rect(body.x, body.y + 5. * z, body.w, 27. * z),
                    [0.; 4],
                    [0., 0., 0., 0.27],
                );
                self.c.clip = clip;
                rect(card.x + 9. * z, card.y + 5. * z, 23. * z, 23. * z)
            };
            if let Some(icon) = stepicon {
                self.spell_glyph(
                    lib,
                    match step {
                        Some(Step::Cast { spell }) => *spell,
                        _ => 0,
                    },
                    icon,
                    mark,
                );
            } else {
                self.c
                    .ornament(mark.fit(19., 24.), rect(0., 64., 19., 24.), WHITE);
            }
            if branch {
                let label = format!("{label}?");
                self.c.text(
                    &label,
                    rect(
                        card.x + 23. * z,
                        card.cy() - 16. * z,
                        card.w - 46. * z,
                        24. * z,
                    ),
                    17. * z,
                    Face::Title,
                    TEXT,
                    true,
                );
                // The diamond narrows towards the bottom. Use the wide
                // middle for two lines and keep the full question in Properties.
                for (i, line) in wrapped(&summary, 16, 2).iter().enumerate() {
                    let width = [142., 108.][i] * z;
                    self.c.label(
                        line,
                        rect(
                            card.cx() - width / 2.,
                            card.cy() + (4. + i as f32 * 16.) * z,
                            width,
                            17. * z,
                        ),
                        14. * z,
                        TEXT,
                    );
                }
            } else {
                self.c.text(
                    label,
                    rect(card.x + 37. * z, card.y + 1. * z, card.w - 44. * z, 32. * z),
                    17. * z,
                    Face::Title,
                    TEXT,
                    false,
                );
                let lines = wrapped(
                    &summary,
                    24,
                    if matches!(step, Some(Step::Say(_))) {
                        3
                    } else {
                        2
                    },
                );
                for (i, line) in lines.iter().enumerate() {
                    self.c.text(
                        line,
                        rect(
                            card.x + 12. * z,
                            card.y + (37. + 17. * i as f32) * z,
                            card.w - 24. * z,
                            18. * z,
                        ),
                        15. * z,
                        Face::Body,
                        TEXT,
                        false,
                    );
                }
            }
            self.hit(clipped, Action::Graph(G::Node(id)), label);
            if id != 0 {
                let input = rect(card.x - 6. * z, card.cy() - 6. * z, 12. * z, 12. * z);
                socket(
                    self.c,
                    card.x,
                    card.cy(),
                    z,
                    port_color(Output::Next),
                    false,
                );
                self.hit(
                    input.inset(-9.).intersect(g.area),
                    Action::Graph(G::Node(id)),
                    "Input",
                );
            }
            for &output in g.outputs(id) {
                let port = OutputPort { node: id, output };
                let [x, y] = g.port(port);
                let tint = port_color(output);
                let r = rect(x - 7. * z, y - 7. * z, 14. * z, 14. * z);
                if branch {
                    let badge = rect(
                        x + 10. * z,
                        if output == Output::Yes {
                            y - 29. * z
                        } else {
                            y + 8. * z
                        },
                        37. * z,
                        20. * z,
                    );
                    bevel(self.c, badge, 3. * z, tint);
                    bevel(self.c, badge.inset(z), 2. * z, INK);
                    self.c.label(output.label(), badge, 13. * z, tint);
                    self.hit(badge, Action::Graph(G::Port(port)), output.label());
                }
                let hot = g.pending == Some(port) || r.inset(-5.).has(self.mouse);
                socket(
                    self.c,
                    x,
                    y,
                    if hot { z * 1.4 } else { z },
                    if hot { GOLD } else { tint },
                    true,
                );
                self.hit(
                    r.inset(-9.).intersect(g.area),
                    Action::Graph(G::Port(port)),
                    output.label(),
                );
            }
        }
        self.c.clip = self.c.screen;
    }

    fn graph_details(&mut self, lib: &Library, g: &Graph, editing: &Option<(Field, String)>) {
        let area = self.c.screen;
        let x = area.w - 252.;
        let row = |y, h| rect(x, y, 234., h);
        self.c.text(
            "Properties",
            rect(x, 85., 147., 36.),
            21.,
            Face::Title,
            TEXT,
            false,
        );
        let id = g.focus;
        let step = g.event().nodes.get(&id);
        let kind = g.kind(id);
        let (tint, base) = tone(kind);
        self.c.gradient(row(125., 36.), base, dim(base, 0.46));
        self.c.fill(rect(x, 125., 2., 36.), tint);
        if let Some(k) = kind {
            self.glyph(lib, icon(k), rect(x + 7., 130., 25., 25.));
        } else {
            self.c
                .ornament(rect(x + 8., 129., 21., 27.), rect(0., 64., 19., 24.), WHITE);
        }
        self.c.text(
            kind.map_or(g.label(), title),
            rect(x + 39., 125., 190., 36.),
            18.,
            Face::Title,
            TEXT,
            false,
        );
        match step {
            None if g.action(id) == Some(scripts::Action::Travel) => {
                let location = g.event().settings.get(&id).map_or(0, |s| s.location);
                let fallback = if matches!(g.owner, Some(scripts::Owner::Cast(_))) {
                    "Spell destination"
                } else {
                    "Map entrance"
                };
                let dest = g
                    .rules()
                    .catalogs
                    .locations
                    .get(&location)
                    .map_or(fallback, |v| v.name.as_str());
                self.c.label("Destination", row(172., 28.), 16., MUTED);
                self.graph_button(
                    row(210., 40.),
                    G::Set(super::super::graph::Setting::Location, 1),
                    dest,
                    false,
                );
            }
            None if g.action(id) == Some(scripts::Action::Cancel) => {
                self.c.label("Reason", row(177., 28.), 16., MUTED);
                let message = g.event().settings.get(&id).map_or("", |s| s.name.as_str());
                self.graph_field(row(213., 42.), Field::CancelMessage(id), message, editing);
            }
            None if g.action(id).is_some() => {
                let mut a = g.action(id).unwrap();
                let settings = a.settings();
                if settings.is_empty() {
                    self.c.label("No parameters", row(179., 32.), 16., MUTED);
                }
                for (i, (name, n, _, _)) in settings.into_iter().enumerate() {
                    let y = 178. + i as f32 * 56.;
                    self.c
                        .text(name, rect(x, y, 80., 38.), 15., Face::Body, TEXT, false);
                    self.graph_button(rect(x + 82., y, 34., 38.), G::Parameter(i, -1), "−", false);
                    self.graph_field(
                        rect(x + 120., y, 74., 38.),
                        Field::Parameter(i, *n as i32),
                        &n.to_string(),
                        editing,
                    );
                    self.graph_button(rect(x + 198., y, 36., 38.), G::Parameter(i, 1), "+", false);
                }
            }
            None if matches!(g.owner, Some(scripts::Owner::Cast(_))) => {
                self.graph_button(
                    row(174., 37.),
                    G::Aim,
                    &format!("Target  ·  {}", g.aim().label()),
                    true,
                );
                self.c.label("Spell preset", row(227., 28.), 16., GOLD);
                for (dx, d, label) in [(0., -1, "‹"), (197., 1, "›")] {
                    self.graph_button(rect(x + dx, 259., 37., 36.), G::Preset(d), label, false);
                }
                self.c.label(
                    g.selected_preset().name(),
                    rect(x + 38., 259., 158., 36.),
                    15.,
                    TEXT,
                );
                self.graph_button(row(301., 37.), G::LoadPreset, "Replace with preset", false);
                self.c
                    .label("Replaces nodes, cost,", row(342., 24.), 14., MUTED);
                self.c
                    .label("level and range on Apply.", row(364., 24.), 14., MUTED);
            }
            None if g.owner.is_some()
                || g.trigger != crate::rpg_rules::encounter::Trigger::Interact =>
            {
                self.c
                    .label("Connect the first step", row(176., 42.), 16., MUTED);
            }
            None => {
                self.c
                    .text("Prompt", row(173., 24.), 16., Face::Body, MUTED, false);
                self.graph_field(
                    row(201., 42.),
                    Field::Prompt(g.id()),
                    &g.behavior().prompt,
                    editing,
                );
                self.c
                    .text("Speaker", row(255., 26.), 16., Face::Body, MUTED, false);
                let name = g
                    .behavior()
                    .speaker
                    .map_or("None", |a| g.rules().actors[&a].name.as_str());
                self.graph_button(row(285., 42.), G::Speaker, name, false);
            }
            Some(Step::Say(line)) => {
                self.c
                    .text("Dialogue", row(168., 25.), 16., Face::Body, MUTED, false);
                self.graph_field(
                    row(198., 100.),
                    Field::Dialogue(g.id(), g.trigger, id),
                    line,
                    editing,
                )
            }
            Some(Step::Cast { spell }) => {
                let spell = &g.rules().spells[spell];
                self.graph_button(row(180., 41.), G::Spell, &spell.name, false);
                self.c.label(
                    &format!("On Cast  ·  {} MP", spell.mana),
                    row(226., 40.),
                    16.,
                    MUTED,
                );
            }
            Some(Step::Op(op)) => {
                let mut y = 175.;
                if text_field(op.kind) {
                    self.graph_field(
                        row(y, 76.),
                        Field::Operand(g.id(), g.trigger, id),
                        &op.key,
                        editing,
                    );
                    y += 84.;
                }
                for (i, (name, value)) in operands(
                    op,
                    g.rules(),
                    g.maps.iter().map(|(id, name)| (*id, name.as_str())),
                )
                .into_iter()
                .enumerate()
                {
                    self.c.label(name, row(y, 24.), 15., MUTED);
                    self.graph_button(
                        rect(x, y + 25., 36., 38.),
                        G::Operand(i == 1, -1),
                        "−",
                        false,
                    );
                    self.graph_button(
                        rect(x + 198., y + 25., 36., 38.),
                        G::Operand(i == 1, 1),
                        "+",
                        false,
                    );
                    let target = rect(x + 37., y + 25., 160., 38.);
                    if !matches!(
                        op.kind,
                        Op::Missing | Op::Used | Op::Shop | Op::Teach | Op::Travel
                    ) && let Ok(n) = value.parse::<i32>()
                    {
                        self.graph_field(target, Field::GraphAmount(i == 1, n), &value, editing)
                    } else {
                        self.c.label(&value, target, 16., TEXT)
                    }
                    y += 75.;
                }
            }
            Some(Step::Unlock) => self.c.label(
                "Unlocks this door for everyone.",
                row(174., 40.),
                16.,
                MUTED,
            ),
            Some(s) => {
                if let Step::GiveItem { item, .. }
                | Step::HasItem { item }
                | Step::TakeItem { item } = s
                {
                    self.graph_button(row(180., 41.), G::Item, &g.rules().items[item].name, false);
                }
                let num = match s {
                    Step::GiveItem { count, .. } => {
                        Some((Field::Quantity(g.id(), g.trigger, id), *count, "Quantity"))
                    }
                    Step::DrainHealth { amount } => Some((
                        Field::Drain(g.id(), g.trigger, id),
                        *amount,
                        "Health points",
                    )),
                    _ => None,
                };
                if let Some((f, value, label)) = num {
                    self.c.label(label, row(234., 30.), 16., MUTED);
                    self.c.label(&value.to_string(), row(266., 40.), 19., TEXT);
                    self.button(rect(x, 266., 44., 40.), Action::Rule(f, -1), "−", false);
                    self.button(
                        rect(x + 190., 266., 44., 40.),
                        Action::Rule(f, 1),
                        "+",
                        false,
                    );
                }
            }
        }
        if id != 0 {
            self.graph_button(rect(x + 152., 84., 82., 34.), G::Delete, "Delete", false);
        }
        if g.pending.is_some() {
            self.graph_button(row(411., 42.), G::Disconnect, "Disconnect output", false);
        }
        self.graph_button(rect(x, 514., 112., 36.), G::CopyEvent, "Copy", false);
        self.graph_button(
            rect(x + 121., 514., 112., 36.),
            G::PasteEvent,
            "Paste",
            false,
        );
        self.c.fill(row(508., 1.), EDGE);

        self.c
            .label(&g.behavior().prompt, row(551., 38.), 17., TEXT);
        if !g.forked() && g.library.is_none() {
            self.graph_button(
                row(area.h - 74., 42.),
                G::Fork,
                "Copy for this placement",
                false,
            );
        }
        self.c.label(
            if g.live.is_some() {
                "Applies only during Play"
            } else if g.forked() {
                "Editing a separate copy"
            } else if !g.shared {
                "Only this placement uses this event"
            } else {
                "Edits affect all uses of this event"
            },
            row(590., 36.),
            15.,
            MUTED,
        );
    }
}

impl Editor {
    pub(super) fn draw_graph(&mut self) {
        let g = self.graph.as_mut().unwrap();
        let r = self.canvas.screen;
        g.area = graph_area(r);
        self.hits.clear();
        self.plan = Plan::default();
        self.palette = Rect::default();
        let mut ui = Panel {
            c: &mut self.canvas,
            hits: &mut self.hits,
            mouse: self.mouse,
        };
        ui.c.fill(r, rgb(0x10141a));
        ui.hit(g.area, Action::Graph(G::Pan), "Pan graph");
        ui.c.clip = g.area;
        let spacing = if g.zoom < 0.65 { 28. } else { 14. } * g.zoom;
        for (a, d) in [(true, g.area.w), (false, g.area.h)] {
            let offset = if a {
                g.offset[0] + g.area.w * 0.5
            } else {
                g.offset[1] + g.area.h * 0.5
            };
            let mut pos = offset.rem_euclid(spacing * 5.) - spacing * 5.;
            let mut index = 0;
            while pos < d {
                let line = if a {
                    rect(g.area.x + pos, g.area.y, 1., g.area.h)
                } else {
                    rect(g.area.x, g.area.y + pos, g.area.w, 1.)
                };
                ui.c.fill(
                    line,
                    if index % 5 == 0 {
                        rgb(0x262b31)
                    } else {
                        rgb(0x191f26)
                    },
                );
                index += 1;
                pos += spacing;
            }
        }
        ui.graph_cards(g, &self.lib);
        for region in [
            rect(0., 72., 208., r.h - 72.),
            rect(r.w - 270., 72., 270., r.h - 72.),
            rect(0., 0., r.w, 72.),
        ] {
            ui.panel(region);
            ui.c.frame(region);
        }
        ui.c.ornament(rect(19., 14., 34., 43.), rect(0., 64., 19., 24.), WHITE);
        ui.c.text(
            if g.live.is_some() {
                "Live scripting"
            } else {
                "Scripting"
            },
            rect(61., 10., 157., 50.),
            25.,
            Face::Title,
            TEXT,
            false,
        );
        let subject = if let Some(b) = g.library {
            b.tab.entry(g.rules(), b.id).0
        } else if let Some(id) = g.behavior().speaker {
            &g.rules().actors[&id].name
        } else {
            &g.behavior().prompt
        };
        ui.c.text(
            subject,
            rect(225., 10., r.w - 840., 50.),
            19.,
            Face::Body,
            GOLD,
            false,
        );
        for (i, (cmd, text)) in [
            (G::Undo, "Undo"),
            (G::Redo, "Redo"),
            (G::Arrange, "Arrange"),
        ]
        .into_iter()
        .enumerate()
        {
            ui.graph_button(
                rect(r.w - 590. + i as f32 * 108., 14., 100., 42.),
                cmd,
                text,
                false,
            );
        }
        ui.graph_button(rect(r.w - 248., 14., 106., 42.), G::Cancel, "Cancel", false);
        ui.graph_button(rect(r.w - 132., 14., 114., 42.), G::Apply, "Apply", true);
        ui.c.text(
            "Node library",
            rect(15., 82., 182., 38.),
            21.,
            Face::Title,
            TEXT,
            false,
        );
        let list = rect(10., 125., 188., r.h - 178.);
        ui.c.clip = list;
        let mut y = list.y - g.scroll;
        let all = if let Some(owner) = g.owner {
            scripts::choices(owner, g.aim())
                .into_iter()
                .filter(|k| g.supports(*k))
                .collect()
        } else {
            (0..GROUPS.len())
                .flat_map(choices)
                .filter(|k| k.available(g.rules(), g.door) && k.allowed(g.trigger))
                .collect::<Vec<_>>()
        };
        for (condition, name, tint) in [
            (true, "Conditions", rgb(0xe7c66d)),
            (false, "Actions", rgb(0xd8a7f5)),
        ] {
            let mut kinds = all
                .iter()
                .copied()
                .filter(|kind| {
                    let branch = match kind {
                        Kind::Check => true,
                        Kind::Op(op) => op.branch(),
                        _ => false,
                    };
                    branch == condition
                })
                .peekable();
            if kinds.peek().is_none() {
                continue;
            }
            ui.c.text(name, rect(29., y, 161., 30.), 17., Face::Body, tint, false);
            ui.c.jewel(17., y + 15., 10.);
            y += 31.;
            for kind in kinds {
                let b = rect(list.x, y, list.w, 28.);
                y += 30.;
                if b.bottom() < list.y || b.y >= list.bottom() {
                    continue;
                }
                ui.c.fill(
                    b,
                    if b.has(ui.mouse) {
                        rgb(0x36434d)
                    } else {
                        rgb(0x171d24)
                    },
                );
                ui.c.fill(rect(b.x, b.y, 2.5, b.h), tone(Some(kind)).0);
                ui.glyph(&self.lib, icon(kind), rect(b.x + 8., b.y + 3., 22., 22.));
                ui.c.text(
                    title(kind),
                    rect(b.x + 35., b.y, 148., b.h),
                    16.,
                    Face::Body,
                    TEXT,
                    false,
                );
                ui.hit(b, Action::Graph(G::Add(kind)), title(kind));
            }
        }
        ui.c.clip = r;
        g.limit = (y + g.scroll - list.bottom()).max(0.);
        g.scroll = g.scroll.min(g.limit);
        if g.limit > 0. {
            let h = list.h * list.h / (g.limit + list.h);
            ui.c.fill(
                rect(
                    list.right() + 3.,
                    list.y + (list.h - h) * g.scroll / g.limit,
                    2.,
                    h,
                ),
                GOLD,
            );
        }
        for (i, d) in [-1, 1].into_iter().enumerate() {
            ui.icon(
                rect(12. + 94. * i as f32, r.h - 46., 89., 36.),
                Action::Graph(G::Group(d)),
                if d < 0 { UP } else { DOWN },
                "Scroll node library",
                false,
                false,
            );
        }
        let x = g.area.x;
        let right = g.area.right();
        let bar = rect(x, 72., g.area.w, g.area.y - 72.);
        ui.panel(bar);
        let event = if g.trigger.watch() {
            watch_title(g)
        } else {
            g.label().to_owned()
        };
        ui.c.text(
            &event,
            rect(x + 14., bar.y, bar.w - 210., bar.h),
            18.,
            Face::Body,
            TEXT,
            false,
        );
        for (cmd, label, dx, w) in [
            (G::Zoom(-1), "−", 176., 43.),
            (G::Zoom(1), "+", 129., 43.),
            (G::Fit, "Fit", 82., 72.),
        ] {
            ui.graph_button(rect(right - dx, bar.y + 7., w, 36.), cmd, label, false);
        }
        let help = rect(x, g.area.bottom(), g.area.w, r.h - g.area.bottom());
        ui.panel(help);
        let selected = g.kind(g.focus);
        ui.c.text(
            selected.map_or(g.label(), title),
            rect(x + 16., help.y + 9., help.w - 340., 38.),
            20.,
            Face::Title,
            TEXT,
            false,
        );
        for (i, (name, force)) in [
            ("Run", None),
            ("Test Yes", Some(true)),
            ("Test No", Some(false)),
        ]
        .into_iter()
        .enumerate()
        {
            ui.graph_button(
                rect(right - 307. + i as f32 * 99., help.y + 9., 94., 37.),
                G::Preview(force),
                name,
                false,
            );
        }
        if g.options {
            ui.options(g, &self.rule_text);
        } else {
            ui.graph_details(&self.lib, g, &self.rule_text);
            if super::options::configurable(g) {
                ui.graph_button(
                    rect(r.w - 252., 465., 234., 36.),
                    G::Options,
                    "Settings",
                    false,
                );
            }
        }

        let hint = if g.pending.is_some() {
            "Choose the next card, add a step, or disconnect this output."
        } else if g.owner.is_some() && g.focus == 0 {
            "Choose a target and connect an action. A successful path pays once. Cancel discards the whole path."
        } else if let Some(a) = g.action(g.focus) {
            match a {
                scripts::Action::Cancel => {
                    "Stop here. Restore all earlier changes, including any built-in cost."
                }
                scripts::Action::BuiltIn => {
                    "Run the normal item action and its cost once. Connect more steps to continue."
                }
                scripts::Action::Travel => {
                    "Choose the destination under the spell’s settings. Entrance returns to the map start."
                }
                _ => {
                    "Click a value to type it. Connect the output to run another action on the same target."
                }
            }
        } else {
            super::options::help(g)
        };
        for (i, line) in wrapped(g.issue.unwrap_or(hint), (help.w / 8.5) as usize, 2)
            .iter()
            .enumerate()
        {
            ui.c.text(
                line,
                rect(x + 16., help.y + 51. + i as f32 * 22., help.w - 32., 23.),
                16.,
                Face::Body,
                if g.issue.is_some() { GOLD } else { TEXT },
                false,
            );
        }
        ui.c.frame(bar);
        ui.c.frame(help);
    }
}
