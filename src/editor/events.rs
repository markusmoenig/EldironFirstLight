use super::*;
use crate::rpg_rules::{
    behavior::{Output, OutputPort, Wire},
    encounter::{Behavior, Binding, EventGraph, Id, Step, Trigger},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Command {
    Layer(Layer),
    Picker,
    Add(Trigger),
    Expand(Trigger),
    Remove(Trigger),
    Append(Trigger, OutputPort),
    Group(i32),
    Insert(graph::Kind),
    Delete(Trigger, Id),
    Adjust(Trigger, Id, bool, i32),
    Scroll(i32),
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub(super) enum Layer {
    #[default]
    Object,
    Tile,
    Ground,
}
#[derive(Default)]
pub(super) struct Events {
    pub layer: Layer,
    pub expanded: Option<Trigger>,
    pub reveal: bool,
    pub picker: bool,
    pub append: Option<(Trigger, OutputPort)>,
    pub group: usize,
    pub area: Rect,
    pub scroll: f32,
    pub limit: f32,
}

impl Events {
    pub fn reset(&mut self) {
        *self = Self {
            layer: self.layer,
            expanded: Some(Trigger::Interact),
            ..Self::default()
        };
    }
    pub fn scroll(&mut self, dy: f32) {
        self.scroll = (self.scroll - dy).clamp(0., self.limit);
    }
}

impl Editor {
    pub(super) fn definition_events(&self) -> bool {
        self.book
            .is_some_and(|book| book.section == library::Section::Events && self.selected.is_none())
    }

    pub(super) fn event_target(&self) -> Option<(Id, bool)> {
        if self.definition_events() {
            let owner = self.book?.owner()?;
            return self
                .state
                .project
                .rules
                .behaviors
                .iter()
                .find_map(|(&id, b)| (b.owner.as_ref() == Some(&owner)).then_some((id, false)));
        }
        let cell = self.cells().get(&self.selected?)?;
        let b = match self.events.layer {
            Layer::Object => cell.binding,
            Layer::Tile => cell.tile,
            Layer::Ground => cell.ground,
        }?;
        Some((
            b.behavior,
            self.events.layer == Layer::Object && cell.object.is_some_and(|i| self.lib.is_door(i)),
        ))
    }

    // Allocate a binding only on the first actual edit. Opening the inspector is read-only.
    fn new_behavior(&mut self) -> Option<(Id, bool)> {
        let rules = &self.state.project.rules;
        let id = rules
            .behaviors
            .keys()
            .next_back()
            .copied()
            .unwrap_or(0)
            .checked_add(1)?;
        let mut b = Behavior {
            owner: None,
            prompt: "Use".into(),
            speaker: None,
            events: BTreeMap::new(),
        };
        if self.definition_events() {
            let book = self.book?;
            b.owner = Some(book.owner()?);
            if book.tab == library::Tab::Actors {
                b.speaker = Some(book.id);
            }
            b.prompt = book.tab.entry(rules, book.id).0.to_owned();
        } else {
            let p = self.selected?;
            let cell = self.cells().get(&p)?;
            let layer = self.events.layer;
            let brush = if layer == Layer::Object {
                cell.object?
            } else {
                cell.floor
            };
            if cell.gate.is_some() {
                return None;
            }
            b.prompt = self.lib.brush(brush).name.clone();
            if self.lib.is_door(brush) {
                b.prompt = "Open door".into();
            }
            let placement = self.state.project.next_placement;
            self.state.project.next_placement = placement.checked_add(1)?;
            *self.cells_mut().get_mut(&p)?.binding_mut(layer) = Some(Binding {
                placement,
                behavior: id,
            });
        }

        self.state.project.rules.behaviors.insert(id, b);
        self.event_target()
    }

    pub(super) fn event_command(&mut self, cmd: Command) {
        use self::Command::*;
        use graph::Command as G;
        if self.playing.is_some() || self.graph.is_some() {
            return;
        }
        let target = self.event_target();
        match cmd {
            Layer(layer) => {
                self.events.reset();
                self.events.layer = layer;
                self.art_panel = false;
            }
            Scroll(amount) => self.events.scroll(amount as f32),
            Picker => {
                self.events.picker = self.events.append.take().is_none() && !self.events.picker;
                self.events.reveal = !self.events.picker;
                self.events.scroll = 0.;
            }
            Add(mut t) => {
                if t == Trigger::Change
                    && let Some((id, _)) = target
                {
                    let events = &self.state.project.rules.behaviors[&id].events;
                    if events.contains_key(&t) {
                        t = (1..)
                            .map(Trigger::Watch)
                            .find(|k| !events.contains_key(k))
                            .unwrap();
                    }
                }
                self.begin();
                if let Some((id, door)) = target.or_else(|| self.new_behavior()) {
                    let behavior = self.state.project.rules.behaviors.get_mut(&id).unwrap();
                    let graph = behavior.events.entry(t).or_insert_with(|| {
                        if door && t == Trigger::Interact {
                            EventGraph {
                                nodes: BTreeMap::from([(1, Step::Unlock)]),
                                wires: vec![Wire {
                                    from: OutputPort {
                                        node: 0,
                                        output: Output::Next,
                                    },
                                    to: 1,
                                }],
                                ..Default::default()
                            }
                        } else {
                            EventGraph::default()
                        }
                    });
                    if t.watch() {
                        graph.settings.entry(0).or_default().key =
                            crate::rpg_rules::encounter::Key::Health;
                    }
                }
                self.commit();
                self.events.reset();
                self.events.expanded = Some(t);
                self.events.reveal = true;
            }
            Expand(t) => {
                let expanded = self.events.expanded != Some(t);
                self.events.reset();
                self.events.expanded = expanded.then_some(t);
                self.events.reveal = true;
            }
            Remove(t) => {
                let Some((id, door)) = target else { return };
                let mut behavior = self.state.project.rules.behaviors[&id].clone();
                behavior.events.remove(&t);
                if !encounter::accepts(&behavior, door) {
                    self.message("Keep an open or unlock step on a door");
                    return;
                }
                self.begin();
                self.state.project.rules.behaviors.insert(id, behavior);
                self.events.reset();
                self.events.expanded = None;
                if self.events.layer != self::Layer::Object
                    && self.state.project.rules.behaviors[&id].events.is_empty()
                    && let Some(p) = self.selected
                {
                    let layer = self.events.layer;
                    *self.cells_mut().get_mut(&p).unwrap().binding_mut(layer) = None;
                }
                self.commit();
            }
            Append(t, port) => {
                self.events.append = Some((t, port));
                self.events.group = 0;
                self.events.scroll = 0.;
            }
            Group(d) => {
                self.events.group =
                    (self.events.group as i32 + d).rem_euclid(graph::GROUPS.len() as i32) as usize;
                self.events.scroll = 0.;
            }
            Insert(kind) => {
                let Some((t, port)) = self.events.append.take() else {
                    return;
                };
                self.graph_command(G::Open(t, port.node));
                if let Some(g) = &mut self.graph {
                    g.pending = Some(port);
                }
                self.graph_command(G::Add(kind));
                // Branches need both paths before they can be committed.
                if let Some(g) = &mut self.graph
                    && g.event().outputs(g.focus).len() == 2
                {
                    g.issue = Some("Connect Yes and No, then Apply");
                } else {
                    self.graph_command(G::Apply);
                }
                self.events.reveal = true;
            }
            Adjust(t, node, second, delta) => {
                let Some((id, _)) = target else { return };
                let project = &self.state.project;
                let Some(step) = project.rules.behaviors[&id]
                    .events
                    .get(&t)
                    .and_then(|g| g.nodes.get(&node))
                else {
                    return;
                };
                let next = graph::adjusted_step(
                    step,
                    &project.rules,
                    project.maps.iter().map(|m| m.id),
                    second,
                    delta,
                );
                self.begin();
                self.state
                    .project
                    .rules
                    .behaviors
                    .get_mut(&id)
                    .unwrap()
                    .events
                    .get_mut(&t)
                    .unwrap()
                    .nodes
                    .insert(node, next);
                self.commit();
            }
            Delete(t, node) => {
                self.graph_command(G::Open(t, node));
                self.graph_command(G::Delete);
                self.graph_command(G::Apply);
            }
        }
    }
}
