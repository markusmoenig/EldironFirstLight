use super::scripts::{self, Action as Card, Owner, Script};
use super::*;
use crate::rpg_rules::magic::{Aim, Preset};
use crate::rpg_rules::{
    behavior::{self, Output, OutputPort},
    encounter::{Behavior, EventGraph, Id, Kind as Op, Operation, Rules, Step, Trigger},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Command {
    Open(Trigger, Id),
    Activation,
    Aim,
    Parameter(usize, i32),
    Preset(i32),
    LoadPreset,
    CopyEvent,
    PasteEvent,
    Apply,
    Preview(Option<bool>),
    Options,
    Set(Setting, i32),
    Cancel,
    Fork,
    Undo,
    Redo,
    Arrange,
    Fit,
    Zoom(i32),
    Pan,
    Node(Id),
    Port(OutputPort),
    Disconnect,
    Delete,
    Add(Kind),
    Group(i32),
    Spell,
    Operand(bool, i32),
    Speaker,
    Item,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Action(Card),
    Op(Op),
    Say,
    Check,
    Give,
    Take,
    Cast,
    Drain,
    Unlock,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Action(a) => a.label(),
            Self::Op(op) => op.label(),
            Self::Say => "Say",
            Self::Check => "Has item",
            Self::Give => "Give item",
            Self::Take => "Take item",
            Self::Cast => "Cast spell",
            Self::Drain => "Drain HP",
            Self::Unlock => "Unlock door",
        }
    }
    pub fn available(self, rules: &Rules, door: bool) -> bool {
        match self {
            Self::Unlock | Self::Op(Op::Open) => door,
            Self::Cast | Self::Op(Op::Teach) => !rules.spells.is_empty(),
            Self::Give | Self::Check | Self::Take | Self::Op(Op::Shop | Op::Missing | Op::Used) => {
                !rules.items.is_empty()
            }
            _ => true,
        }
    }
    pub fn of(step: &Step) -> Self {
        match step {
            Step::Op(op) => Self::Op(op.kind),
            Step::Say(_) => Self::Say,
            Step::HasItem { .. } => Self::Check,
            Step::GiveItem { .. } => Self::Give,
            Step::TakeItem { .. } => Self::Take,
            Step::Cast { .. } => Self::Cast,
            Step::DrainHealth { .. } => Self::Drain,
            Step::Unlock => Self::Unlock,
        }
    }
}

#[derive(Clone)]
struct Draft {
    actions: BTreeMap<Id, Card>,
    aim: Aim,
    rules: Rules,
    id: Id,
}
pub(super) struct Graph {
    pub owner: Option<Owner>,
    pub preset: usize,
    pub live: Option<Point>,
    pub placement: Id,
    pub options: bool,
    pub trace: Vec<Id>,
    draft: Draft,
    original: Id,
    pub shared: bool,
    pub trigger: Trigger,
    pub library: Option<library::Book>,
    pub scroll: f32,
    pub limit: f32,
    pub grades: Vec<(Id, String)>,
    pub maps: Vec<(Id, String)>,
    pub door: bool,
    pub focus: Id,
    pub pending: Option<OutputPort>,
    pub area: Rect,
    pub zoom: f32,
    pub offset: [f32; 2],
    pub issue: Option<&'static str>,
    undo: Vec<Draft>,
    redo: Vec<Draft>,
    pub next: Id,
}

impl Graph {
    pub fn supports(&self, k: Kind) -> bool {
        if let Some(Owner::Use(id)) = self.owner
            && k == Kind::Action(Card::BuiltIn)
        {
            use crate::rpg_rules::encounter::ItemKind;
            return !matches!(self.rules().items[&id].kind, ItemKind::Key | ItemKind::Misc);
        }
        k.available(self.rules(), self.door)
    }
    pub fn aim(&self) -> Aim {
        self.draft.aim
    }
    pub fn cancel_message(&mut self, node: Id, message: &str) {
        self.editable();
        self.event_mut().settings.entry(node).or_default().name = message.to_owned();
    }
    pub fn action(&self, id: Id) -> Option<Card> {
        self.draft.actions.get(&id).copied()
    }
    pub fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.event()
            .nodes
            .keys()
            .chain(self.draft.actions.keys())
            .copied()
    }
    pub fn outputs(&self, id: Id) -> &'static [Output] {
        if self.action(id) == Some(Card::Cancel) {
            &[]
        } else {
            self.event().outputs(id)
        }
    }
    pub fn label(&self) -> &'static str {
        self.owner.map_or(self.trigger.label(), Owner::label)
    }
    pub fn kind(&self, id: Id) -> Option<Kind> {
        self.action(id)
            .map(Kind::Action)
            .or_else(|| self.event().nodes.get(&id).map(Kind::of))
    }
    fn script(&self) -> Script {
        Script {
            aim: self.aim(),
            event: self.event().clone(),
            actions: self.draft.actions.clone(),
        }
    }
    fn replace_script(&mut self, s: Script) {
        self.draft.actions = s.actions;
        self.draft.aim = s.aim;
        *self.event_mut() = s.event;
        let last = self.ids().max().unwrap_or(0);
        self.next = last.saturating_add(1);
        self.focus = 0;
        self.pending = None;
        self.scroll = 0.;
        if !self.event().positions.contains_key(&0)
            || self
                .ids()
                .any(|id| !self.event().positions.contains_key(&id))
        {
            self.arrange();
        }
        self.fit()
    }
    pub fn presets() -> impl Iterator<Item = Preset> {
        Preset::ALL.iter().copied()
    }
    pub fn selected_preset(&self) -> Preset {
        Self::presets().nth(self.preset).unwrap()
    }
    pub fn rules(&self) -> &Rules {
        &self.draft.rules
    }
    pub fn id(&self) -> Id {
        self.draft.id
    }
    pub fn forked(&self) -> bool {
        self.id() != self.original
    }
    pub fn behavior(&self) -> &Behavior {
        &self.rules().behaviors[&self.id()]
    }
    pub fn event(&self) -> &EventGraph {
        &self.behavior().events[&self.trigger]
    }
    fn event_mut(&mut self) -> &mut EventGraph {
        self.draft
            .rules
            .behaviors
            .get_mut(&self.draft.id)
            .unwrap()
            .events
            .get_mut(&self.trigger)
            .unwrap()
    }
    pub fn editable(&mut self) -> &mut Rules {
        if self.undo.len() >= 64 {
            self.undo.remove(0);
        }
        self.undo.push(self.draft.clone());
        self.redo.clear();
        self.issue = None;
        self.trace.clear();
        &mut self.draft.rules
    }
    pub fn undo(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(d) = from.pop() {
            to.push(std::mem::replace(&mut self.draft, d));
            let last = self.ids().max().unwrap_or(0);
            self.next = self.next.max(last.saturating_add(1));
        }
        self.focus = 0;
        self.pending = None;
        self.issue = None;
        self.trace.clear();
    }
    pub(super) fn new(
        rules: Rules,
        id: Id,
        trigger: Trigger,
        door: bool,
        area: Rect,
        maps: Vec<(Id, String)>,
    ) -> Self {
        let mut g = Self {
            live: None,
            placement: 1,
            options: false,
            trace: vec![],
            draft: Draft {
                rules,
                id,
                actions: Default::default(),
                aim: Aim::Immediate,
            },
            owner: None,
            preset: 0,
            library: None,
            original: id,
            shared: true,
            trigger,
            scroll: 0.,
            limit: 0.,
            maps,
            door,
            focus: 0,
            pending: None,
            area,
            zoom: 1.,
            offset: [0., 0.],
            issue: None,
            undo: vec![],
            redo: vec![],
            grades: vec![],
            next: 1,
        };
        g.next = g
            .event()
            .nodes
            .keys()
            .next_back()
            .copied()
            .unwrap_or(0)
            .saturating_add(1);
        if !g.event().positions.contains_key(&0)
            || g.event()
                .nodes
                .keys()
                .any(|id| !g.event().positions.contains_key(id))
        {
            g.arrange();
        }
        g.fit();
        g
    }

    pub fn zoom_at(&mut self, mouse: [f32; 2], factor: f32) {
        if !self.area.has(mouse) || !factor.is_finite() || factor <= 0. {
            return;
        }
        let zoom = (self.zoom * factor).clamp(0.35, 2.);
        for (i, center) in [self.area.cx(), self.area.cy()].into_iter().enumerate() {
            let d = mouse[i] - center;
            self.offset[i] = d - (d - self.offset[i]) * zoom / self.zoom;
        }
        self.zoom = zoom;
    }

    pub fn fit(&mut self) {
        let mut lo = [f32::MAX; 2];
        let mut hi = [f32::MIN; 2];
        for p in self.event().positions.values() {
            for i in 0..2 {
                lo[i] = lo[i].min(p[i] as f32);
                hi[i] = hi[i].max(p[i] as f32);
            }
        }
        self.zoom = ((self.area.w - 68.) / (hi[0] - lo[0] + 202.))
            .min((self.area.h - 60.) / (hi[1] - lo[1] + 118.))
            .clamp(0.35, 1.2);
        self.offset = std::array::from_fn(|i| -(hi[i] + lo[i]) * 0.5 * self.zoom);
    }

    fn arrange(&mut self) {
        let event = self.event();
        let mut positions = BTreeMap::<Id, [i32; 2]>::new();
        let mut queue = std::collections::VecDeque::from([(0, 0)]);
        let mut columns = BTreeMap::<i32, Vec<Id>>::new();
        let mut seen = BTreeSet::new();
        while let Some((id, x)) = queue.pop_front() {
            if !seen.insert(id) {
                continue;
            }
            columns.entry(x).or_default().push(id);
            for &output in event.outputs(id) {
                if let Some(w) = behavior::wire(&event.wires, OutputPort { node: id, output }) {
                    queue.push_back((w.to, x + 1));
                }
            }
        }
        for id in self.ids().filter(|id| !seen.contains(id)) {
            columns.entry(0).or_default().push(id);
        }
        for (x, ids) in columns {
            for (n, &id) in ids.iter().enumerate() {
                let mut y = (2 * n as i32 - ids.len() as i32 + 1) * 90;
                // Continue a branch along its own row when it has a single successor.
                if ids.len() == 1
                    && let Some(parent) = event
                        .wires
                        .iter()
                        .find(|w| w.to == id && w.from.output == behavior::Output::Next)
                    && let Some(p) = positions.get(&parent.from.node)
                {
                    y = p[1];
                }
                positions.insert(id, [x * 266, y]);
            }
        }
        self.event_mut().positions = positions;
    }
    pub fn card(&self, id: Id) -> Rect {
        let [x, y] = self.event().positions[&id];
        let z = self.zoom;
        let (w, h) = if self.event().outputs(id).len() == 2 {
            (202., 112.)
        } else if id == 0 {
            (176., 74.)
        } else if matches!(self.event().nodes.get(&id), Some(Step::Say(_))) {
            (202., 96.)
        } else {
            (190., 80.)
        };
        rect(
            self.area.cx() + self.offset[0] + (x as f32 - w * 0.5) * z,
            self.area.cy() + self.offset[1] + (y as f32 - h * 0.5) * z,
            w * z,
            h * z,
        )
    }
    pub fn port(&self, p: OutputPort) -> [f32; 2] {
        let r = self.card(p.node);
        match p.output {
            Output::Next => [r.right(), r.cy()],
            Output::Yes => [r.x + r.w * 0.82, r.y + r.h * 0.31],
            Output::No => [r.x + r.w * 0.82, r.y + r.h * 0.69],
        }
    }
    pub fn move_card(&mut self, id: Id, start: [i32; 2], delta: [f32; 2]) {
        let z = self.zoom;
        let pos = std::array::from_fn(|i| {
            (start[i] as f32 + delta[i] / z)
                .round()
                .clamp(-100000., 100000.) as i32
        });
        if self.event().positions[&id] == start && pos != start {
            self.editable();
        }
        self.event_mut().positions.insert(id, pos);
    }

    fn link(&mut self, from: OutputPort, to: Id) {
        self.pending = None;
        if to == 0 || to == from.node {
            self.issue = Some("Choose a different step as the destination");
            return;
        }
        self.editable();
        behavior::connect(&mut self.event_mut().wires, from, to);
        self.focus = to;
    }

    fn add(&mut self, kind: Kind) {
        let item = self.rules().items.keys().next().copied();
        if let Some(owner) = self.owner {
            if !scripts::choices(owner, self.aim()).contains(&kind) || !self.supports(kind) {
                return;
            }
        } else if matches!(kind, Kind::Action(_)) {
            return;
        }
        let step = match kind {
            Kind::Action(_) => None,

            Kind::Op(op) => {
                let Some(s) = self.operation(op) else {
                    self.issue = Some("Add an item or spell to the library first");
                    return;
                };
                Some(s)
            }
            Kind::Say => Some(Step::Say("Hello.".into())),
            Kind::Cast => {
                let Some(&spell) = self.rules().spells.keys().next() else {
                    return;
                };
                Some(Step::Cast { spell })
            }
            Kind::Give | Kind::Take | Kind::Check => {
                let Some(item) = item else {
                    self.issue = Some("This project has no items");
                    return;
                };
                Some(if kind == Kind::Give {
                    Step::GiveItem { item, count: 1 }
                } else if kind == Kind::Take {
                    Step::TakeItem { item }
                } else {
                    Step::HasItem { item }
                })
            }
            Kind::Drain => Some(Step::DrainHealth { amount: 1 }),
            Kind::Unlock => Some(Step::Unlock),
        };
        let id = self.next;
        let Some(next) = id.checked_add(1) else {
            self.issue = Some("No free step IDs");
            return;
        };
        self.next = next;
        self.editable();
        let from = self.pending.take().or_else(|| {
            let port = OutputPort {
                node: self.focus,
                output: Output::Next,
            };
            (self.outputs(self.focus) == [Output::Next]
                && behavior::wire(&self.event().wires, port).is_none())
            .then_some(port)
        });
        let origin = from.map_or(self.focus, |p| p.node);
        let [x, y] = self.event().positions[&origin];
        let mut pos = [x.saturating_add(266), y];
        if let Kind::Action(a) = kind {
            self.draft.actions.insert(id, a);
        }
        let event = self.event_mut();
        while pos[1] < 100000
            && event
                .positions
                .values()
                .any(|p| p[0].abs_diff(pos[0]) < 200 && p[1].abs_diff(pos[1]) < 118)
        {
            pos[1] = pos[1].saturating_add(150);
        }
        if let Some(step) = step {
            event.nodes.insert(id, step);
        }
        event.positions.insert(id, pos);
        if let Some(port) = from {
            let previous = behavior::wire(&event.wires, port);
            behavior::connect(&mut event.wires, port, id);
            if let Some(old) = previous
                && kind != Kind::Action(Card::Cancel)
                && event.outputs(id) == [Output::Next]
            {
                behavior::connect(
                    &mut event.wires,
                    OutputPort {
                        node: id,
                        output: Output::Next,
                    },
                    old.to,
                );
            }
        }
        self.focus = id;
        self.fit();
    }
    fn delete(&mut self) {
        let id = self.focus;
        if id == 0 {
            return;
        }
        self.editable();
        let e = self.event_mut();
        let next = behavior::wire(
            &e.wires,
            OutputPort {
                node: id,
                output: Output::Next,
            },
        );
        if let Some(next) = next {
            for w in &mut e.wires {
                if w.to == id && next.to != w.from.node {
                    w.to = next.to;
                }
            }
        }
        e.wires.retain(|w| w.from.node != id && w.to != id);
        e.nodes.remove(&id);
        e.positions.remove(&id);
        e.settings.remove(&id);
        self.draft.actions.remove(&id);
        self.focus = 0;
        self.pending = None;
    }

    fn fork(&mut self) {
        if self.owner.is_some() || self.forked() {
            return;
        }
        let Some(id) = self
            .rules()
            .behaviors
            .keys()
            .next_back()
            .unwrap()
            .checked_add(1)
        else {
            return;
        };
        self.editable();
        let mut copy = self.behavior().clone();
        copy.owner = None;
        self.draft.rules.behaviors.insert(id, copy);
        self.draft.id = id;
    }
    fn cycle_speaker(&mut self) {
        self.editable();
        let mut options = vec![None];
        options.extend(
            self.rules()
                .actors
                .keys()
                .copied()
                .filter(|&i| i != self.rules().player)
                .map(Some),
        );
        let index = options
            .iter()
            .position(|&o| o == self.behavior().speaker)
            .unwrap_or(0);
        self.draft
            .rules
            .behaviors
            .get_mut(&self.draft.id)
            .unwrap()
            .speaker = options[(index + 1) % options.len()];
    }
}

impl Editor {
    pub(super) fn graph_command(&mut self, cmd: Command) {
        use self::Command::*;
        if cmd == Activation {
            let Some(book) = self.book else { return };
            let Some(owner) = Owner::from_book(book) else {
                return;
            };
            let project = &self.state.project;
            let mut rules = project.rules.clone();
            let script = project.script(owner);
            // The graph editor routes native text and property controls through a
            // temporary event. Only the typed script is written to the project.
            rules.behaviors.insert(
                0,
                Behavior {
                    owner: None,
                    prompt: book.tab.entry(&project.rules, book.id).0.to_owned(),
                    speaker: None,
                    events: BTreeMap::from([(Trigger::Interact, EventGraph::default())]),
                },
            );
            let mut graph = Graph::new(
                rules,
                0,
                Trigger::Interact,
                false,
                graph_area(self.canvas.screen),
                vec![],
            );
            graph.owner = Some(owner);
            graph.library = self.book.take();
            graph.replace_script(script);
            self.clear_keys();
            self.graph = Some(graph);
            return;
        }
        if let Open(trigger, focus) = cmd {
            let Some((id, door)) = self.event_target() else {
                return;
            };
            let rules = &self.state.project.rules;
            if !rules.behaviors[&id].events.contains_key(&trigger) {
                return;
            }
            let mut graph = Graph::new(
                rules.clone(),
                id,
                trigger,
                door,
                graph_area(self.canvas.screen),
                self.state
                    .project
                    .maps
                    .iter()
                    .map(|m| (m.id, m.name.clone()))
                    .collect(),
            );
            if let Some(c) = self.selected.and_then(|p| self.cells().get(&p))
                && let Some(b) = [c.binding, c.ground, c.tile]
                    .into_iter()
                    .flatten()
                    .find(|b| b.behavior == id)
            {
                graph.placement = b.placement;
            }
            graph.shared = graph.behavior().owner.is_some()
                || self
                    .state
                    .project
                    .maps
                    .iter()
                    .flat_map(Map::layers)
                    .flat_map(|(_, cells)| cells.values())
                    .flat_map(|c| [c.binding, c.tile, c.ground])
                    .flatten()
                    .filter(|b| b.behavior == id)
                    .nth(1)
                    .is_some();
            let fx = &self.state.project.styles.get(self.preview).colors.fx;
            graph.grades = fx
                .ids()
                .filter(|&id| id != 0)
                .map(|id| (id, fx.get(id).unwrap().name.clone()))
                .collect();
            if graph.event().nodes.contains_key(&focus) {
                graph.focus = focus;
            }
            if self.definition_events() {
                graph.library = self.book.take();
            }
            self.clear_keys();
            self.notice = None;
            graph.options = focus == 0 && trigger.watch();
            self.graph = Some(graph);
            return;
        }
        let Some(g) = self.graph.as_mut() else { return };
        if matches!(cmd, Node(_) | Add(_) | Delete | Undo | Redo | Port(_)) {
            g.options = false;
            g.trace.clear();
        }
        match cmd {
            Open(..) | Activation => (),
            Aim if matches!(g.owner, Some(Owner::Cast(_))) => {
                g.editable();
                g.draft.aim = g.aim().next();
                g.scroll = 0.;
            }
            Aim => (),
            Preset(d) => {
                g.preset =
                    (g.preset as i32 + d).rem_euclid(Graph::presets().count() as i32) as usize
            }
            LoadPreset => {
                let Some(Owner::Cast(id)) = g.owner else {
                    return;
                };
                let p = g.selected_preset();
                let mut s = Script::preset(p.effect(), g.rules());
                if p == crate::rpg_rules::magic::Preset::Ascend {
                    s = Script::one(crate::rpg_rules::magic::Aim::Immediate, Card::Ascend);
                }
                if p == crate::rpg_rules::magic::Preset::Descend {
                    s = Script::one(crate::rpg_rules::magic::Aim::Immediate, Card::Descend);
                }
                let spell = g.editable().spells.get_mut(&id).unwrap();
                spell.mana = p.mana();
                spell.level = p.level();
                spell.range = p.effect().range().unwrap_or(6);
                g.replace_script(s);
            }
            Parameter(i, d) => {
                let Some(mut a) = g.action(g.focus) else {
                    return;
                };
                if let Some((_, n, lo, hi)) = a.settings().get_mut(i) {
                    **n = n.saturating_add_signed(d).clamp(*lo, *hi);
                }
                g.editable();
                g.draft.actions.insert(g.focus, a);
            }
            CopyEvent if g.owner.is_some() => {
                self.script_clip = Some(g.script());
                g.issue = Some("Activation copied.");
            }
            PasteEvent if g.owner.is_some() => {
                let Some(s) = self.script_clip.as_ref() else {
                    g.issue = Some("Copy an On Use or On Cast graph first.");
                    return;
                };
                if let Err(reason) = s.validate(g.owner.unwrap(), g.rules()) {
                    g.issue = Some(reason);
                    return;
                }
                g.editable();
                g.replace_script(s.clone());
            }
            CopyEvent => {
                self.graph_clip = Some((g.trigger, g.event().clone()));
                g.issue = Some("Event copied. Open another graph and choose Paste.");
            }
            PasteEvent => {
                let Some((source, graph)) = &self.graph_clip else {
                    g.issue = Some("Copy an event first.");
                    return;
                };
                if graph.nodes.values().any(|step| {
                    !Kind::of(step).allowed(g.trigger)
                        || !Kind::of(step).available(g.rules(), g.door)
                        || matches!(step,Step::Op(op) if !op.valid(g.rules()))
                        || step
                            .item_id()
                            .is_some_and(|id| !g.rules().items.contains_key(&id))
                        || matches!(step,Step::Cast{spell} if !g.rules().spells.contains_key(spell))
                }) {
                    g.issue = Some("This graph needs a different target or library entry.");
                    return;
                }
                let mut graph = graph.clone();
                if !(source.watch() && g.trigger.watch()) {
                    graph.settings.remove(&0);
                    if let Some(root) = g.event().settings.get(&0) {
                        graph.settings.insert(0, root.clone());
                    }
                }
                g.editable();
                *g.event_mut() = graph;
                g.focus = 0;
                g.options = false;
                g.pending = None;
                g.next = g.next.max(
                    g.event()
                        .nodes
                        .keys()
                        .next_back()
                        .copied()
                        .unwrap_or(0)
                        .saturating_add(1),
                );
                g.fit();
            }
            Preview(force) => {
                g.issue = None;
                let live = self.playing.as_ref();
                let minute = live.map_or(self.state.project.clock.minute, |s| {
                    s.clock.minute_at(self.start.elapsed().as_millis() as u64) as u16
                });
                g.preview(force, minute, live);
            }
            Options => g.options = !g.options,
            Set(k, d) => g.configure(k, d, None),
            Cancel => {
                if g.library.is_some() {
                    self.book = g.library;
                }
                self.graph = None;
                self.drag = None;
                self.rule_text = None;
                self.clear_keys();
            }
            Apply if g.owner.is_some() => {
                let owner = g.owner.unwrap();
                let script = g.script();
                if let Err(reason) = script.validate(owner, g.rules()) {
                    g.issue = Some(reason);
                    return;
                }
                let book = g.library.unwrap();
                let spell = g.rules().spells.get(&book.id).cloned();
                self.begin();
                if let Owner::Cast(id) = owner {
                    self.state.project.rules.spells.insert(id, spell.unwrap());
                }
                self.state
                    .project
                    .scripts
                    .map(owner)
                    .insert(book.id, script);
                self.book = Some(book);
                self.graph = None;
                self.drag = None;
                self.rule_text = None;
                self.commit();
                self.clear_keys();
            }
            Apply => {
                if let Err(reason) = g.event().validate() {
                    g.issue = Some(reason);
                    return;
                }
                if !encounter::accepts(g.behavior(), g.door) {
                    g.issue = Some("Only door graphs need Open door or Unlock door");
                    return;
                }
                if !g.rules().valid() {
                    g.issue = Some("Check item and actor references");
                    return;
                }
                let id = g.id();
                let g = self.graph.take().unwrap();
                if g.library.is_some() {
                    self.book = g.library;
                }
                if let Some(p) = g.live {
                    self.state.project.rules = g.draft.rules;
                    if let Some(b) = self
                        .cells_mut()
                        .get_mut(&p)
                        .and_then(|c| c.binding.as_mut())
                    {
                        b.behavior = id;
                    }
                    self.poll_changes(true);
                    self.message("Applied for this play session");
                    self.clear_keys();
                    return;
                }
                self.begin();
                self.state.project.rules = g.draft.rules;
                let layer = self.events.layer;
                if g.library.is_none()
                    && let Some(p) = self.selected
                    && let Some(b) = self
                        .cells_mut()
                        .get_mut(&p)
                        .and_then(|c| c.binding_mut(layer).as_mut())
                {
                    b.behavior = id;
                }
                self.commit();
                self.clear_keys();
            }
            Fork => g.fork(),
            Undo | Redo => g.undo(cmd == Redo),
            Fit => g.fit(),
            Arrange => {
                g.editable();
                g.arrange();
                g.fit();
            }
            Delete => g.delete(),
            Add(kind) => g.add(kind),
            Disconnect => {
                if let Some(p) = g.pending.take() {
                    g.editable();
                    behavior::disconnect(&mut g.event_mut().wires, p);
                }
            }
            Pan => {
                g.pending = None;
                self.drag = Some(Drag::GraphPan);
            }
            Node(id) => {
                if let Some(port) = g.pending.take() {
                    g.link(port, id);
                } else {
                    g.focus = id;
                    self.drag = Some(Drag::GraphNode(id, self.mouse, g.event().positions[&id]));
                }
            }
            Port(port) => {
                g.focus = port.node;
                g.pending = if g.pending == Some(port) {
                    None
                } else {
                    Some(port)
                };
                if g.pending.is_some() {
                    self.drag = Some(Drag::GraphWire(port));
                }
            }
            Group(d) => g.scroll = (g.scroll + d as f32 * 270.).clamp(0., g.limit),
            Zoom(d) => g.zoom_at([g.area.cx(), g.area.cy()], 1.2_f32.powi(d)),
            Operand(second, d) => g.operand(second, d),
            Spell | Item => g.operand(false, 1),
            Speaker => g.cycle_speaker(),
        }
    }
    pub(super) fn graph_release(&mut self, port: OutputPort) {
        if let Some(g) = &mut self.graph
            && let Some(id) = g
                .event()
                .nodes
                .keys()
                .copied()
                .find(|&id| g.card(id).inset(-10.).has(self.mouse))
            && id != port.node
            && g.area.has(self.mouse)
        {
            g.link(port, id);
        }
    }
}
pub(super) fn graph_area(r: Rect) -> Rect {
    rect(208., 122., r.w - 478., r.h - 234.)
}
pub const GROUPS: [&str; 5] = ["Basics", "Tests", "Quests", "Actors", "World"];
pub fn choices(group: usize) -> Vec<Kind> {
    use Op::*;
    let actions = |ops: &[Op]| ops.iter().copied().map(Kind::Op).collect();
    match group {
        0 => vec![
            Kind::Check,
            Kind::Say,
            Kind::Give,
            Kind::Take,
            Kind::Cast,
            Kind::Drain,
            Kind::Unlock,
            Kind::Op(Choice),
        ],
        1 => actions(&[
            Always, Missing, Used, Chance, Hours, Time, Reaction, Attribute, Property,
        ]),
        2 => actions(&[
            Flag, Set, Clear, Active, Complete, Start, Update, Finish, Modify,
        ]),
        3 => actions(&[
            Guard,
            Wander,
            Stay,
            SetReaction,
            Shop,
            Healer,
            Teach,
            Recruit,
            CastMenu,
            Xp,
            Gold,
        ]),
        4 => actions(&[
            Open, Blocking, Hide, Damage, Travel, Walk, Win, Quake, Sound, Tint, Reset,
        ]),
        _ => vec![],
    }
}
pub fn text_field(kind: Op) -> bool {
    use Op::*;
    matches!(
        kind,
        Choice
            | Flag
            | Set
            | Clear
            | Active
            | Complete
            | Start
            | Update
            | Finish
            | Property
            | Modify
    )
}
pub fn operands<'a>(
    op: &Operation,
    rules: &Rules,
    mut maps: impl Iterator<Item = (Id, &'a str)>,
) -> Vec<(&'static str, String)> {
    use Op::*;
    let n = op.value as usize;
    match op.kind {
        Chance => vec![("Percent", n.to_string())],
        Hours => vec![
            ("From hour", n.to_string()),
            ("Until", op.extra.to_string()),
        ],
        Time => vec![("Time", ["Day", "Dusk", "Night"][n].into())],
        Reaction | SetReaction => vec![(
            "Mood",
            crate::rpg_rules::encounter::Reaction::ALL[n].label().into(),
        )],
        Attribute => vec![
            ("At least", n.to_string()),
            ("Stat", ["STR", "DEX", "INT"][op.extra as usize].into()),
        ],
        Property => vec![("At least", op.value.to_string())],
        Modify => vec![("Add", op.value.to_string())],
        Damage => vec![("HP", n.to_string())],
        Update => vec![("Stage", n.to_string())],
        Xp | Gold => vec![("Amount", n.to_string())],
        Healer => vec![("Fee", n.to_string())],
        Shop | Missing | Used => vec![("Item", rules.items[&(op.value as Id)].name.clone())],
        Teach => vec![("Spell", rules.spells[&(op.value as Id)].name.clone())],
        Travel => vec![(
            "Map",
            maps.find(|m| m.0 == op.value as Id)
                .map(|m| m.1.to_owned())
                .unwrap_or_default(),
        )],
        Walk => vec![
            ("Tile X", op.value.to_string()),
            ("Tile Z", op.extra.to_string()),
        ],
        Blocking => vec![("State", ["Passable", "Blocked", "Tile default"][n].into())],
        Sound => vec![("Cue", ["Bell", "Chime", "Rumble"][n].into())],
        Tint => vec![("Tint", ["Fire", "Ice", "Poison", "Dusk"][n].into())],
        _ => vec![],
    }
}
impl Graph {
    fn operation(&self, kind: Op) -> Option<Step> {
        use Op::*;
        let value = match kind {
            Shop | Missing | Used => *self.rules().items.keys().next()? as i32,
            Teach => *self.rules().spells.keys().next()? as i32,
            Travel => self.maps.first()?.0 as i32,
            Chance => 50,
            Hours => 6,
            Attribute => 10,
            Xp | Gold => 5,
            Time | Reaction | SetReaction | Sound | Tint => 0,
            _ => 1,
        };
        let key = match kind {
            Choice => "Will you help?",
            Flag | Set | Clear => "Met",
            Active | Complete | Start | Update | Finish => "Lost key",
            Modify | Property => "Trust",
            _ => "",
        };
        Some(Step::Op(Operation {
            kind,
            key: key.into(),
            value,
            extra: if kind == Hours { 18 } else { 0 },
        }))
    }
    fn operand(&mut self, second: bool, d: i32) {
        let id = self.focus;
        let Some(step) = self.event().nodes.get(&id) else {
            return;
        };
        let next = adjusted_step(step, self.rules(), self.maps.iter().map(|m| m.0), second, d);
        self.editable();
        self.event_mut().nodes.insert(id, next);
    }
}

// Keep the sidebar steppers and the graph inspector on the same ranges and choices.
pub(super) fn adjusted_step(
    step: &Step,
    rules: &Rules,
    maps: impl Iterator<Item = Id>,
    second: bool,
    d: i32,
) -> Step {
    use Op::*;
    let mut step = step.clone();
    match &mut step {
        Step::HasItem { item } | Step::TakeItem { item } | Step::GiveItem { item, .. } => {
            *item = library::next(&rules.items.keys().copied().collect::<Vec<_>>(), *item, d);
        }
        Step::Cast { spell } => {
            *spell = library::next(&rules.spells.keys().copied().collect::<Vec<_>>(), *spell, d)
        }
        Step::Op(op) => {
            let n = if second { &mut op.extra } else { &mut op.value };
            let add = |v: i32, max: i32| (v + d).rem_euclid(max);
            let cycle = |ids: Vec<Id>| library::next(&ids, *n as Id, d) as i32;
            *n = match op.kind {
                Shop | Missing | Used => cycle(rules.items.keys().copied().collect()),
                Teach => cycle(rules.spells.keys().copied().collect()),
                Travel => cycle(maps.collect()),
                Hours => add(*n, 24),
                Time | Reaction | SetReaction | Sound => add(*n, 3),
                Tint => add(*n, 4),
                Blocking => add(*n, 3),
                Chance => (*n + d).clamp(0, 100),
                Attribute if second => add(*n, 3),
                Property | Modify | Walk => n.saturating_add(d).clamp(-100000, 100000),
                _ => n.saturating_add(d).clamp(0, 99999),
            };
        }
        _ => {}
    }
    step
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Setting {
    Scope,
    Key,
    Edge,
    Threshold,
    Compare,
    Mutation,
    Name,
    Item,
    Radius,
    Min,
    Max,
    Yes,
    No,
    Objective,
    Location,
    Duration,
    Strength,
    Fade,
    Cue,
    Grade,
    Area,
    Full,
    Driven,
    Cure,
    Revive,
}
impl Graph {
    pub fn configure(&mut self, key: Setting, d: i32, text: Option<&str>) {
        use Setting::*;
        let id = self.focus;
        let mut s = self.event().settings.get(&id).cloned().unwrap_or_default();
        let adjust = |v: u32, max: u32| {
            text.and_then(|v| v.parse().ok())
                .unwrap_or_else(|| v.saturating_add_signed(d))
                .min(max)
        };
        let cycle = |ids: Vec<u32>, v| library::next(&ids, v, d);
        match key {
            Scope => s.scope.shift(d),
            Key => s.key.shift(d),
            Edge => s.edge.shift(d),
            Compare => s.compare.shift(d),
            Mutation => s.mutation.shift(d),
            Name => s.name = text.unwrap_or_default().into(),
            Yes => s.replies[0] = text.unwrap_or_default().into(),
            No => s.replies[1] = text.unwrap_or_default().into(),
            Objective => s.objective = text.unwrap_or_default().into(),
            Threshold => {
                s.threshold = text
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| s.threshold.saturating_add(d))
            }
            Item => {
                s.item = cycle(
                    std::iter::once(0)
                        .chain(self.rules().items.keys().copied())
                        .collect(),
                    s.item,
                )
            }
            Location => {
                s.location = cycle(
                    std::iter::once(0)
                        .chain(self.rules().catalogs.locations.keys().copied())
                        .collect(),
                    s.location,
                )
            }
            Cue => {
                s.cue = cycle(
                    std::iter::once(0)
                        .chain(self.rules().catalogs.sounds.keys().copied())
                        .collect(),
                    s.cue,
                )
            }
            Min => {
                s.pause[0] = adjust(s.pause[0], 999);
                s.pause[1] = s.pause[1].max(s.pause[0]);
            }
            Max => s.pause[1] = adjust(s.pause[1], 999).max(s.pause[0]),
            Radius => s.radius = adjust(s.radius, 999),
            Duration => s.duration = adjust(s.duration, 9999),
            Strength => s.strength = adjust(s.strength, 100),
            Fade => s.fade = adjust(s.fade, 999),
            Grade => {
                let id = cycle(
                    std::iter::once(0)
                        .chain(self.grades.iter().map(|x| x.0))
                        .collect(),
                    s.grade.unwrap_or(0),
                );
                s.grade = (id != 0).then_some(id);
            }
            Area => s.area.shift(d),
            Full => s.full = adjust(s.full, 99999),
            Driven => s.driver.shift(d),
            Cure => s.fees[0] = adjust(s.fees[0], 9999),
            Revive => s.fees[1] = adjust(s.fees[1], 9999),
        }
        let write = matches!(self.event().nodes.get(&id),Some(Step::Op(op)) if op.kind==Op::Modify);
        if matches!(key, Key | Scope) {
            while !s.supported(write) {
                s.key.shift(if d < 0 { -1 } else { 1 });
            }
            if !matches!(
                s.key,
                crate::rpg_rules::encounter::Key::Count
                    | crate::rpg_rules::encounter::Key::Equipped
            ) {
                s.item = 0;
            }
        }
        self.editable();
        self.event_mut().settings.insert(id, s);
    }
    fn preview(&mut self, force: Option<bool>, minute: u16, live: Option<&Session>) {
        let mut path = vec![0];
        let mut node = 0;
        let mut out = Output::Next;
        let Some(p) = self.rules().spawn() else {
            return;
        };
        let mut world = live.map(|s| (*s.fixtures).clone()).unwrap_or_default();
        let ctx = crate::rpg_rules::encounter::Context {
            minute,
            door: self.door,
            ..Default::default()
        };
        let mut state = live.map_or(p, |s| s.player.clone());
        while let Some(w) = behavior::wire(&self.event().wires, OutputPort { node, output: out }) {
            node = w.to;
            if path.contains(&node) {
                self.issue = Some("Loop in preview");
                break;
            }
            path.push(node);
            let branch = self.event().outputs(node).len() == 2;
            if let Some(v) = force.filter(|_| branch) {
                out = Output::branch(v);
                continue;
            }
            if let Some(a) = self.action(node) {
                if a == Card::Cancel {
                    self.issue = Some("Cancelled. No cost or effects.");
                    break;
                }
                out = Output::Next;
                continue;
            }
            match self.rules().preview_step(
                crate::rpg_rules::encounter::Binding {
                    behavior: self.id(),
                    placement: self.placement,
                },
                self.trigger,
                node,
                &ctx,
                &mut state,
                &mut world,
            ) {
                Ok(result) => out = result,
                Err(_) => {
                    self.issue =
                        Some("Preview stopped here. Check costs, targets or player choices.");
                    break;
                }
            }
        }
        self.trace = path;
    }
}
impl Kind {
    pub fn allowed(self, trigger: Trigger) -> bool {
        trigger != Trigger::Routine
            || matches!(
                self,
                Self::Check
                    | Self::Op(Op::Stay | Op::Wander | Op::Walk | Op::Guard | Op::SetReaction)
            )
            || matches!(self,Self::Op(k) if k.branch() && k!=Op::Choice)
    }
}
impl Graph {
    pub fn drop_card(&mut self, id: Id, pos: [f32; 2]) {
        let card = self.card(id);
        let start = self.event().positions[&id];
        let z = self.zoom;
        let at = [
            start[0] + ((pos[0] - card.cx()) / z) as i32,
            start[1] + ((pos[1] - card.cy()) / z) as i32,
        ];
        self.event_mut().positions.insert(id, at);
    }
}
