use super::super::{
    encounter::Field,
    events::{Command as E, Events},
    graph::{self, Command as G, Kind},
};
use super::*;
use crate::rpg_rules::{
    behavior::{self, Output, OutputPort},
    encounter::{EventGraph, Id, Step, Trigger},
};

struct Rows {
    area: Rect,
    y: f32,
}
impl Rows {
    fn next(&mut self, depth: usize, h: f32) -> Rect {
        let indent = depth.min(4) as f32 * 10.;
        let r = rect(self.area.x + indent, self.y, self.area.w - indent, h);
        self.y += h + 4.;
        r
    }
}

impl Panel<'_> {
    fn event_button(&mut self, r: Rect, action: Action, text: &str, color: Color) {
        if r.intersect(self.c.clip).h <= 0. {
            return;
        }
        self.c.button(r, false, r.has(self.mouse));
        self.c.text(text, r.inset(3.), 15., Face::Body, color, true);
        self.hit(r, action, text);
    }

    pub(super) fn events(
        &mut self,
        area: Rect,
        state: &mut Events,
        project: &Project,
        target: Option<(Id, bool)>,
        editing: &Option<(Field, String)>,
    ) {
        let rules = &project.rules;
        let b = target.map(|(id, _)| &rules.behaviors[&id]);
        let picker = state.picker || state.append.is_some();
        let title = if state.append.is_some() {
            "Steps"
        } else {
            "Events"
        };
        self.c.text(
            title,
            rect(area.x, area.y, area.w - 80., 31.),
            18.,
            Face::Title,
            GOLD,
            false,
        );
        {
            self.event_button(
                rect(area.right() - 78., area.y, 78., 31.),
                Action::Event(E::Picker),
                if picker { "Cancel" } else { "+ Event" },
                TEXT,
            );
        }
        let mut list = rect(area.x, area.y + 37., area.w, area.h - 37.);
        if state.append.is_some() {
            self.button(
                rect(list.x, list.y, 33., 30.),
                Action::Event(E::Group(-1)),
                "‹",
                false,
            );
            self.button(
                rect(list.right() - 33., list.y, 33., 30.),
                Action::Event(E::Group(1)),
                "›",
                false,
            );
            self.c.label(
                graph::GROUPS[state.group],
                rect(list.x + 34., list.y, list.w - 68., 30.),
                16.,
                GOLD,
            );
            list.y += 35.;
            list.h -= 35.;
        }
        let clip = self.c.clip;
        self.c.clip = list.intersect(clip);
        state.area = list;
        if std::mem::take(&mut state.reveal)
            && let Some(t) = state.expanded
            && let Some(b) = b
        {
            let top = b.events.range(..t).count() as f32 * 37.;
            state.scroll = if top + 200. > list.h { top } else { 0. };
        }
        let mut rows = Rows {
            area: list,
            y: list.y - state.scroll,
        };
        if state.picker {
            for &t in Trigger::ALL {
                if state.layer != super::super::events::Layer::Object
                    && !matches!(
                        t,
                        Trigger::Enter | Trigger::Turn | Trigger::Change | Trigger::Start
                    )
                {
                    continue;
                }
                if t == Trigger::Change || b.is_none_or(|b| !b.events.contains_key(&t)) {
                    self.event_button(rows.next(0, 31.), Action::Event(E::Add(t)), t.label(), TEXT);
                }
            }
        } else if state.append.is_some() {
            for kind in graph::choices(state.group) {
                if kind.allowed(state.append.unwrap().0)
                    && kind.available(rules, target.is_some_and(|(_, door)| door))
                {
                    self.event_button(
                        rows.next(0, 31.),
                        Action::Event(E::Insert(kind)),
                        kind.label(),
                        super::graph::tone(Some(kind)).0,
                    );
                }
            }
        } else if let Some((id, _)) = target
            && let Some(behavior) = b
            && !behavior.events.is_empty()
        {
            for (&t, graph) in &behavior.events {
                let expanded = state.expanded == Some(t);
                let r = rows.next(0, 33.);
                let row = rect(r.x, r.y, r.w - 61., r.h);
                self.c.button(row, false, row.has(self.mouse));
                let title = if let crate::rpg_rules::encounter::Trigger::Watch(n) = t {
                    format!("On Change {}", n.saturating_add(1))
                } else {
                    t.label().into()
                };
                self.c.text(
                    &title,
                    rect(r.x + 22., r.y, row.w - 24., r.h),
                    15.,
                    Face::Body,
                    if expanded { GOLD } else { TEXT },
                    false,
                );
                let x = r.x + 11.;
                let y = r.cy();
                let arrow = if expanded {
                    [[x - 5., y - 3.], [x + 5., y - 3.], [x, y + 3.]]
                } else {
                    [[x - 3., y - 5.], [x + 3., y], [x - 3., y + 5.]]
                };
                self.c.tri(arrow, GOLD);
                self.hit(row, Action::Event(E::Expand(t)), t.label());
                self.event_button(
                    rect(r.right() - 57., r.y, 57., r.h),
                    Action::Graph(G::Open(t, 0)),
                    "Graph",
                    TEXT,
                );
                if !expanded {
                    continue;
                }
                let start = rows.y;
                if t == Trigger::Interact {
                    let r = rows.next(1, 29.);
                    self.c.text(
                        "Prompt",
                        rect(r.x, r.y, 58., r.h),
                        14.,
                        Face::Body,
                        MUTED,
                        false,
                    );
                    self.inline_event(
                        rect(r.x + 58., r.y, r.w - 58., r.h),
                        Field::Prompt(id),
                        &behavior.prompt,
                        editing,
                    );
                }
                if t.watch() {
                    let config = graph.settings.get(&0).cloned().unwrap_or_default();
                    self.event_button(
                        rows.next(1, 31.),
                        Action::Graph(G::Open(t, 0)),
                        &format!("{} · {}", config.key.label(), config.edge.label()),
                        GOLD,
                    );
                }
                self.event_steps(&mut rows, (id, t), graph, project, editing);
                self.event_button(
                    rows.next(1, 28.),
                    Action::Event(E::Remove(t)),
                    "Remove event",
                    MUTED,
                );
                self.c
                    .fill(rect(r.x + 3., start, 1., rows.y - start - 4.), EDGE);
                rows.y += 4.;
            }
        } else {
            self.c.label("No events yet", rows.next(0, 32.), 15., MUTED);
        }
        state.limit = (rows.y + state.scroll - list.bottom()).max(0.);
        state.scroll = state.scroll.min(state.limit);
        self.c.clip = clip;
        if state.limit > 0. {
            let h = (list.h * list.h / (list.h + state.limit)).max(18.);
            self.c.fill(
                rect(
                    list.right() + 3.,
                    list.y + state.scroll / state.limit * (list.h - h),
                    2.,
                    h,
                ),
                GOLD,
            );
            for (i, (delta, label)) in [(106, UP), (-106, DOWN)].into_iter().enumerate() {
                self.icon(
                    rect(area.right() - 146. + i as f32 * 33., area.y, 30., 31.),
                    Action::Event(E::Scroll(delta)),
                    label,
                    "Scroll events",
                    false,
                    false,
                );
            }
        }
    }
    pub(super) fn inline_event(
        &mut self,
        r: Rect,
        f: Field,
        s: &str,
        editing: &Option<(Field, String)>,
    ) {
        let edit = editing.as_ref().filter(|(field, _)| *field == f);
        let value = edit.map_or_else(|| s.to_owned(), |(_, v)| format!("{v}▏"));
        self.c.fill(r, INK);
        self.c.edge(
            r,
            1.,
            if edit.is_some() || r.has(self.mouse) {
                GOLD
            } else {
                EDGE
            },
        );
        let clip = self.c.clip;
        self.c.clip = clip.intersect(r.inset(3.));
        self.c
            .text(&value, r.inset(4.), 14., Face::Body, TEXT, false);
        self.c.clip = clip;
        self.hit(r, Action::Rule(f, 0), s);
    }

    fn event_steps(
        &mut self,
        rows: &mut Rows,
        (id, t): (Id, Trigger),
        graph: &EventGraph,
        project: &Project,
        editing: &Option<(Field, String)>,
    ) {
        let rules = &project.rules;
        let mut visited = BTreeSet::new();
        let mut stack = vec![(
            OutputPort {
                node: 0,
                output: Output::Next,
            },
            1,
        )];
        while let Some((port, depth)) = stack.pop() {
            if port.output != Output::Next {
                let r = rows.next(depth, 19.);
                self.c.text(
                    port.output.label(),
                    r,
                    14.,
                    Face::Body,
                    super::graph::port_color(port.output),
                    false,
                );
            }
            let Some(link) = behavior::wire(&graph.wires, port) else {
                self.event_button(
                    rows.next(depth, 29.),
                    Action::Event(E::Append(t, port)),
                    "+ Add step",
                    TEXT,
                );
                continue;
            };
            let node = link.to;
            let step = &graph.nodes[&node];
            let kind = Kind::of(step);
            let open = Action::Graph(G::Open(t, node));
            if !visited.insert(node) {
                self.event_button(
                    rows.next(depth, 29.),
                    open,
                    &format!("→ {}", kind.label()),
                    MUTED,
                );
                continue;
            }
            let r = rows.next(depth, 30.);
            let outputs = graph.outputs(node);
            let remove = outputs.len() <= 1
                && (depth == 1
                    || behavior::wire(
                        &graph.wires,
                        OutputPort {
                            node,
                            output: Output::Next,
                        },
                    )
                    .is_some());
            let w = if remove { r.w - 32. } else { r.w };
            self.event_button(
                rect(r.x, r.y, w, r.h),
                open,
                kind.label(),
                super::graph::tone(Some(kind)).0,
            );
            if remove {
                self.event_button(
                    rect(r.right() - 29., r.y, 29., r.h),
                    Action::Event(E::Delete(t, node)),
                    "×",
                    MUTED,
                );
            }
            let text = match step {
                Step::Say(v) => Some((Field::Dialogue(id, t, node), v)),
                Step::Op(op) if graph::text_field(op.kind) => {
                    Some((Field::Operand(id, t, node), &op.key))
                }
                _ => None,
            };
            if let Some((field, value)) = text {
                self.inline_event(rows.next(depth + 1, 29.), field, value, editing);
            }
            let values = match step {
                Step::Op(op) => graph::operands(
                    op,
                    rules,
                    project.maps.iter().map(|m| (m.id, m.name.as_str())),
                ),
                Step::Cast { spell } => vec![("Spell", rules.spells[spell].name.clone())],
                _ => step
                    .item_id()
                    .map(|item| vec![("Item", rules.items[&item].name.clone())])
                    .unwrap_or_default(),
            };
            for (index, (label, value)) in values.into_iter().enumerate() {
                let r = rows.next(depth + 1, 29.);
                let adjust = |delta| Action::Event(E::Adjust(t, node, index == 1, delta));
                self.event_button(rect(r.x, r.y, 28., r.h), adjust(-1), "‹", TEXT);
                self.event_button(rect(r.right() - 28., r.y, 28., r.h), adjust(1), "›", TEXT);
                let content = match label {
                    "Item" | "Spell" | "Map" | "Mood" | "Stat" | "Time" | "State" | "Cue"
                    | "Tint" => value,
                    _ => format!("{label} {value}"),
                };
                self.c
                    .label(&content, rect(r.x + 29., r.y, r.w - 58., r.h), 14., TEXT);
            }
            let amount = match step {
                Step::GiveItem { count, .. } => {
                    Some((Field::Quantity(id, t, node), format!("Quantity {count}")))
                }
                Step::DrainHealth { amount } => {
                    Some((Field::Drain(id, t, node), format!("{amount} HP")))
                }
                _ => None,
            };
            if let Some((field, value)) = amount {
                let r = rows.next(depth + 1, 29.);
                self.event_button(rect(r.x, r.y, 28., r.h), Action::Rule(field, -1), "−", TEXT);
                self.event_button(
                    rect(r.right() - 28., r.y, 28., r.h),
                    Action::Rule(field, 1),
                    "+",
                    TEXT,
                );
                self.c
                    .label(&value, rect(r.x + 29., r.y, r.w - 58., r.h), 14., TEXT);
            }
            for &output in outputs.iter().rev() {
                stack.push((
                    OutputPort { node, output },
                    depth + usize::from(outputs.len() > 1),
                ));
            }
        }
    }
}
