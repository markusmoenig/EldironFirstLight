use super::super::encounter::Field;
use super::super::graph::{Command as G, Graph, Setting as S};
use super::*;
use crate::rpg_rules::encounter::{Key, Kind as K, Step, Trigger};
impl Panel<'_> {
    pub(super) fn options(&mut self, g: &Graph, editing: &Option<(Field, String)>) {
        let x = self.c.screen.w - 252.;
        self.button(
            rect(x, 90., 234., 39.),
            Action::Graph(G::Options),
            "‹ Step inspector",
            false,
        );
        let s = g
            .event()
            .settings
            .get(&g.focus)
            .cloned()
            .unwrap_or_default();
        let op = match g.event().nodes.get(&g.focus) {
            Some(Step::Op(op)) => Some(op.kind),
            _ => None,
        };
        let mut y = 140.;
        let watch = g.trigger.watch() && g.focus == 0;
        let mut rows: Vec<(S, &str, String)> = Vec::new();
        use crate::rpg_rules::encounter::{Driver, FxArea};
        if watch
            || matches!(op, Some(K::Modify | K::Property))
            || (op == Some(K::Tint) && matches!(s.driver, Driver::Low | Driver::Live))
        {
            rows.push((S::Scope, "Target", s.scope.label().into()));
            rows.push((S::Key, "Property", s.key.label().into()));
            if matches!(s.key, Key::Count | Key::Equipped) {
                rows.push((
                    S::Item,
                    "Item",
                    g.rules()
                        .items
                        .get(&s.item)
                        .map_or("Choose", |i| &i.name)
                        .into(),
                ));
            }
            if (watch || op == Some(K::Tint))
                && matches!(s.key, Key::Variable | Key::Flag | Key::Stage | Key::Skill)
            {
                rows.push((S::Name, "Name", s.name.clone()));
            }
            if watch {
                rows.push((S::Edge, "Watch", s.edge.label().into()));
                rows.push((S::Threshold, "Value", s.threshold.to_string()));
            }
            if op == Some(K::Property) {
                rows.push((S::Compare, "Compare", s.compare.label().into()));
            }
            if op == Some(K::Modify) {
                rows.push((S::Mutation, "Operation", s.mutation.label().into()));
            }
        }
        if matches!(op, Some(K::Tint | K::Reset)) {
            rows.push((S::Area, "Apply to", s.area.label().into()));
            if op == Some(K::Reset) {
                rows.push((
                    S::Grade,
                    "Clear",
                    g.grades
                        .iter()
                        .find(|v| Some(v.0) == s.grade)
                        .map_or("All effects", |v| &v.1)
                        .into(),
                ));
            }
        }
        if matches!(op, Some(K::Travel | K::Walk | K::Wander))
            || (matches!(op, Some(K::Tint | K::Reset)) && s.area == FxArea::Location)
        {
            rows.push((
                S::Location,
                "Named destination",
                g.rules()
                    .catalogs
                    .locations
                    .get(&s.location)
                    .map_or("Default", |l| &l.name)
                    .into(),
            ));
        }
        match op {
            Some(K::Wander) => rows.extend([
                (S::Radius, "Radius (0 = free)", s.radius.to_string()),
                (S::Min, "Min pause", s.pause[0].to_string()),
                (S::Max, "Max pause", s.pause[1].to_string()),
            ]),
            Some(K::Choice) => rows.extend([
                (S::Yes, "Yes reply", s.replies[0].clone()),
                (S::No, "No reply", s.replies[1].clone()),
            ]),
            Some(K::Start | K::Update | K::Finish) => {
                rows.push((S::Objective, "Journal entry", s.objective.clone()))
            }
            Some(K::Healer) => rows.extend([
                (S::Cure, "Cure fee", s.fees[0].to_string()),
                (S::Revive, "Revival fee", s.fees[1].to_string()),
            ]),
            Some(K::Sound) => rows.push((
                S::Cue,
                "Project sound",
                g.rules()
                    .catalogs
                    .sounds
                    .get(&s.cue)
                    .map_or("Built in", |c| &c.name)
                    .into(),
            )),
            Some(K::Tint | K::Quake) => {
                if op == Some(K::Quake) {
                    rows.push((
                        S::Cue,
                        "Rumble",
                        g.rules()
                            .catalogs
                            .sounds
                            .get(&s.cue)
                            .map_or("Built in", |c| &c.name)
                            .into(),
                    ));
                }
                rows.push((
                    S::Duration,
                    if op == Some(K::Quake) {
                        "Duration (seconds)"
                    } else {
                        "Duration (steps)"
                    },
                    s.duration.to_string(),
                ));
                rows.push((
                    S::Strength,
                    "Strength % (0 = default)",
                    s.strength.to_string(),
                ));
                if op == Some(K::Tint) {
                    rows.push((S::Driven, "Property driver", s.driver.label().into()));
                    rows.push((
                        S::Grade,
                        "Style FX",
                        g.grades
                            .iter()
                            .find(|v| Some(v.0) == s.grade)
                            .map_or("Use tint", |v| &v.1)
                            .into(),
                    ));
                    if s.driver != Driver::Constant {
                        rows.push((S::Full, "Full strength at (0 = 100)", s.full.to_string()));
                    }
                    rows.push((S::Fade, "Fade steps", s.fade.to_string()));
                }
            }
            _ => (),
        }
        let stride = ((self.c.screen.h - 146.) / rows.len().max(1) as f32).min(63.);
        let height = (stride - 22.).clamp(22., 35.);
        for (key, label, value) in rows {
            let top = y;
            self.c
                .text(label, rect(x, y, 233., 22.), 15., Face::Body, MUTED, false);
            y += stride - height - 2.;
            if matches!(key, S::Yes | S::No | S::Objective | S::Name) {
                self.graph_field(
                    rect(x, y, 234., height),
                    Field::Setting(key),
                    &value,
                    editing,
                );
            } else {
                for (left, d, title) in [(x, -1, "‹"), (x + 198., 1, "›")] {
                    self.button(
                        rect(left, y, 36., height),
                        Action::Graph(G::Set(key, d)),
                        title,
                        false,
                    );
                }
                let mid = rect(x + 39., y, 156., height);
                if matches!(
                    key,
                    S::Full
                        | S::Threshold
                        | S::Strength
                        | S::Min
                        | S::Max
                        | S::Radius
                        | S::Duration
                        | S::Cure
                        | S::Revive
                        | S::Fade
                ) {
                    self.graph_field(mid, Field::Setting(key), &value, editing);
                } else {
                    self.c.label(&value, mid, 16., TEXT);
                }
            }
            y = top + stride;
        }
    }
}
pub(super) fn configurable(g: &Graph) -> bool {
    (g.focus == 0 && g.trigger.watch())
        || matches!(g.event().nodes.get(&g.focus), Some(Step::Op(op)) if matches!(op.kind,K::Choice|K::Wander|K::Walk|K::Travel|K::Modify|K::Property|K::Start|K::Update|K::Finish|K::Healer|K::Sound|K::Reset|K::Tint|K::Quake))
}
pub(super) fn help(g: &Graph) -> &'static str {
    match g.event().nodes.get(&g.focus) {
        None if g.trigger == Trigger::Routine => {
            "Evaluated on each step. Connect a time check to movement or reaction cards."
        }
        None if g.trigger.watch() => {
            "Use Settings to choose what changes and when this event runs."
        }
        Some(Step::Op(op)) => match op.kind {
            K::Choice => "Set the two reply texts in Settings. Each answer follows its own wire.",
            K::Property | K::Modify => {
                "Choose a property and operation in Settings. The name identifies a variable or flag."
            }
            K::Wander => {
                "Choose a named area or radius and the shortest and longest pauses in Settings."
            }
            K::Walk | K::Travel => {
                "Use Settings to choose a named destination instead of the default."
            }
            K::Start | K::Update | K::Finish => {
                "Write the journal entry in Settings. Use the same quest name on every card."
            }
            K::Tint => {
                "Choose a style effect and its target. A change driver samples the event. A property driver follows the live value."
            }
            K::Reset => "Clear one effect or every effect on the chosen target.",
            K::Recruit => {
                "Offers to join the player. Set orders in the Journal and choose a caster in Spells."
            }
            K::Sound => "Choose a built-in cue or select a project sound under Settings.",
            K::Quake => "Choose a rumble sound, strength and duration in Settings.",
            K::Shop => {
                "Adds an item to this merchant's offer. The project item supplies the price."
            }
            K::Healer => {
                "Restore HP and MP for the listed fee. Set cure and revival fees under Settings."
            }
            _ if op.kind.branch() => {
                "A passing check takes the green Yes wire. Test both paths before applying."
            }
            _ => {
                "Choose an output to insert the next step. Run traces a path without changing the world."
            }
        },
        Some(Step::Say(_)) if g.trigger.watch() => {
            "Include {previous}, {current} or {amount} to show what changed."
        }
        Some(Step::Say(_)) => {
            "Show a line of dialogue, a description or a clue. If this event has a speaker, their name appears with the text."
        }
        Some(Step::Unlock) => "Open this door and leave it unlocked for everyone.",
        Some(Step::TakeItem { .. }) => {
            "Remove one item. If the player has none, the event stops without spending anything."
        }
        Some(Step::DrainHealth { .. }) => {
            "Reduce the player's health, leaving at least one hit point."
        }
        Some(Step::GiveItem { .. }) => {
            "Awards the item once for this placement. Select the item and quantity on the right."
        }
        Some(Step::Cast { .. }) => {
            "Spends the player's mana and reagents if the spell and target are valid."
        }
        Some(Step::HasItem { .. }) => {
            "Yes requires the selected item in the player's bag. The check keeps the item."
        }
        _ => {
            "Drag cards or add steps from the left. Run tests the path. Scroll to pan and pinch to zoom."
        }
    }
}
