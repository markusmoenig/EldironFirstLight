//! World effects and action dispatch. Every command is resolved against the
//! current map and reachable target here. Only the rules engine grants rewards.
use super::party::distance;
use super::*;
use crate::rpg_rules::{actor, encounter::*, spell::CastError};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd {
    Aim(Id),
    Choose(Point),
    Cycle(i32),
    Confirm,
    OrderAlly(Id),
    Caster,
    Recipient,
    Continue,
    Wake,
    InspectAt(Point, Trigger),
    Live,
    Inspect(Trigger),
    ScriptPage(i32),
    #[cfg(feature = "desktop")]
    Checkpoint(bool),
    Bag,
    Drop(Id),
    Craft(Id),
    Favorite(Id),
    Stat(usize),
    Crafting,
    Spells,
    Journal,
    Close,
    Page(i32),
    Buy(Id),
    Answer(bool),
    Use(Id),
    Spell(Id),
    Attack,
    Event(Trigger),
    Revive,
}
pub const LINES: usize = 8;

/// Capture the actor at dispatch time. The player may face a different
/// placement by the time a page is drawn or restored from a checkpoint.
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Dialogue {
    pub speaker: Option<Id>,
    pub text: String,
}

pub(super) fn live_gear(player: &Player, id: Id) -> Option<Loadout> {
    if id == player.actor {
        Some(player.equipped)
    } else {
        player.companions.get(&id).map(|a| a.equipped)
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Request {
    pub at: Point,
    pub binding: Binding,
    pub trigger: Trigger,
    pub ctx: Context,
}
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Adventure {
    #[serde(skip)]
    pub scripts: usize,
    #[serde(skip)]
    pub(super) motion: Option<direction::Motion>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) headings: BTreeMap<Id, u8>,
    #[serde(skip)]
    pub(super) companion_motion: BTreeMap<Id, direction::Motion>,
    #[serde(skip)]
    pub aim: Option<(Id, Point)>,
    #[serde(skip)]
    pub bolt: Option<(Point, Id, Instant)>,
    #[serde(skip)]
    pub caster: Id,
    #[serde(skip)]
    pub recipient: Id,
    pub minute: Option<u16>,
    pub seated: bool,
    pub fields: Vec<super::magic::Field>,
    #[serde(default)]
    pub summon_power: BTreeMap<Id, u32>,
    pub summons: BTreeMap<Id, u32>,
    #[serde(skip)]
    pub panel: Option<Cmd>,
    #[serde(skip)]
    pub page: usize,
    #[serde(default)]
    pub(super) lines: VecDeque<Dialogue>,
    pub stock: Vec<Id>,
    pub question: Option<(String, Request)>,
    #[serde(skip)]
    pub quake: Option<Instant>,
    #[serde(skip)]
    pub audio: Option<rodio::MixerDeviceSink>,
    #[serde(default)]
    pub elapsed_minutes: u32,
    #[serde(skip)]
    pub clock_elapsed: u32,
    pub steps: u32,
    pub goals: BTreeMap<Id, Point>,
    pub(super) queue: VecDeque<Request>,
    #[serde(skip)]
    pub samples: BTreeMap<(Id, Trigger), i32>,
    pub fired: BTreeSet<(Id, Trigger)>,
    pub replies: Option<[String; 2]>,
    pub homes: BTreeMap<Id, Point>,
    pub patrol: BTreeMap<Id, (Point, u32)>,
    pub rest: BTreeMap<Id, u32>,
    pub pauses: BTreeMap<Id, [u32; 2]>,
    #[serde(default)]
    pub visuals: Vec<super::colors::ActiveGrade>,
    #[serde(skip)]
    pub shake: Option<Settings>,

    pub groups: BTreeSet<(u32, Level)>,
    started: BTreeSet<(u32, Level)>,
    #[serde(skip)]
    pub(super) rolling: bool,
    seed: u32,
}
impl Adventure {
    pub(super) fn speaker(&self, rules: &Rules) -> Option<Id> {
        if let Some(page) = self.lines.front() {
            return page.speaker;
        }
        let (_, request) = self.question.as_ref()?;
        rules.behaviors.get(&request.binding.behavior)?.speaker
    }

    fn sound(&mut self, cue: u8) {
        let (hz, ms) = [(660, 180), (988, 310), (72, 480)][cue as usize];
        self.tone(hz, ms);
    }
    pub(super) fn tone(&mut self, hz: u32, ms: u32) {
        self.play_sound(&Sound {
            hz,
            ms,
            ..Default::default()
        })
    }
    pub(super) fn play_sound(&mut self, s: &Sound) {
        let (hz, ms) = (s.hz, s.ms);
        if self.audio.is_none() {
            self.audio = rodio::DeviceSinkBuilder::open_default_sink().ok();
        }
        if let Some(sink) = &self.audio {
            let hz = hz.clamp(40, 5000) as f32;
            let end = if s.end_hz == 0 {
                hz
            } else {
                s.end_hz.clamp(40, 5000) as f32
            };
            let n = ms.clamp(20, 5000) * 48;
            let mut phase = 0f32;
            let mut noise = 1u32;
            let samples = (0..n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    phase = (phase + (hz + (end - hz) * t) / 48000.).fract();
                    let v = match s.wave {
                        Wave::Sine => (phase * std::f32::consts::TAU).sin(),
                        Wave::Saw => phase * 2. - 1.,
                        Wave::Triangle => 1. - 4. * (phase - 0.5).abs(),
                        Wave::Pulse => {
                            if phase < 0.35 {
                                1.
                            } else {
                                -1.
                            }
                        }
                        Wave::Noise => {
                            noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
                            noise as f32 / 2147483648. - 1.
                        }
                    };
                    v * 0.10 * (i as f32 / 144.).min(1.) * (1. - t)
                })
                .collect::<Vec<f32>>();
            sink.mixer().add(rodio::buffer::SamplesBuffer::new(
                1.try_into().unwrap(),
                48000.try_into().unwrap(),
                samples,
            ));
        }
    }
    pub(super) fn roll(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed >> 8
    }
}
impl Session {
    pub fn asleep(&self) -> bool {
        self.player.conditions.contains_key(&Condition::Sleep)
    }
    pub fn modal(&self) -> bool {
        self.adventure.aim.is_some()
            || !self.adventure.lines.is_empty()
            || self.asleep()
            || self.adventure.panel.is_some()
            || self.adventure.question.is_some()
            || self.player.hp == 0
            || self.player.won
    }
}
fn error_message(e: Error, r: &Rules) -> String {
    match e {
        Error::MissingItem(i) => return format!("You need {}", r.items[&i]),
        Error::Full => "Already at full health or mana",
        Error::Cost(CastError::Mana) => "Not enough MP",
        Error::Cost(CastError::Level) => "Level too low",
        Error::Cost(CastError::Reagents) => "Missing reagents",
        Error::Quest => "Quest is not active",
        Error::UnknownSpell => "Spell not learned",
        Error::Gold => "Not enough gold",
        Error::Target => "Face a suitable target",
        Error::Declined => "Offer declined",
        _ => "Could not complete this interaction",
    }
    .into()
}

impl Editor {
    pub(super) fn play_key(&mut self, key: &str) -> bool {
        use Cmd::*;
        let Some(s) = self.playing.as_ref() else {
            return false;
        };
        #[cfg(feature = "desktop")]
        if key == "u" && s.adventure.question.is_none() {
            self.play_cmd(Checkpoint(false));
            return true;
        }
        let cmd = if s.adventure.aim.is_some() {
            match key {
                "Escape" => Close,
                "Left" | "a" => Cycle(-1),
                "Right" | "d" | "Tab" => Cycle(1),
                "Enter" | "f" => Confirm,
                _ => return true,
            }
        } else if !s.adventure.lines.is_empty() {
            if !matches!(key, "Enter" | "Escape" | " ") {
                return true;
            }
            Continue
        } else if s.adventure.question.is_some() {
            match key {
                "y" => Answer(true),
                "n" => Answer(false),
                "Escape" => Close,
                _ => return true,
            }
        } else if s.player.hp == 0 || s.player.won {
            if key == "Escape" {
                return false;
            }
            if key == "Enter" && !s.player.won {
                Revive
            } else {
                return true;
            }
        } else if s.asleep() {
            if key == "Escape" {
                return false;
            }
            if key == "Enter" { Wake } else { return true }
        } else if s.adventure.panel.is_some() {
            match key {
                "Escape" | "i" => Close,
                "Left" => Page(-1),
                "Right" => Page(1),
                _ => return true,
            }
        } else {
            match key {
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" => {
                    let Some(&id) = s.player.favorites.get(key.parse::<usize>().unwrap() - 1)
                    else {
                        return false;
                    };
                    Spell(id)
                }
                #[cfg(feature = "desktop")]
                "k" => Checkpoint(true),
                "c" => Crafting,
                "i" => Bag,
                "b" => Spells,
                "v" => Journal,

                "x" => Attack,
                "t" => Event(Trigger::Talk),
                "g" => Event(Trigger::Pick),
                "z" => Event(Trigger::Search),
                "o" => Event(Trigger::Look),
                _ => return false,
            }
        };
        self.play_cmd(cmd);
        true
    }

    pub(super) fn play_cmd(&mut self, cmd: Cmd) {
        use Cmd::*;
        let Some(s) = self.playing.as_mut() else {
            return;
        };
        match cmd {
            Aim(id) => {
                let Some(spell) = self.state.project.rules.spells.get(&id) else {
                    return;
                };
                if !super::magic::aimed(spell.effect) {
                    self.play_cmd(Spell(id));
                    return;
                }
                if let Some(p) = self.spell_targets(id).first().copied() {
                    let a = &mut self.playing.as_mut().unwrap().adventure;
                    a.panel = None;
                    a.aim = Some((id, p));
                } else {
                    let a = &mut self.playing.as_mut().unwrap().adventure;
                    a.panel = None;
                    a.caster = 0;
                    a.recipient = 0;
                    self.message("No visible target in range");
                }
            }
            Confirm => {
                if let Some((id, p)) = s.adventure.aim.take() {
                    self.cast_at(id, p);
                }
            }
            Choose(p) => {
                if let Some((_, q)) = s.adventure.aim.as_mut() {
                    *q = p;
                }
            }
            Cycle(d) => {
                if let Some((id, p)) = s.adventure.aim {
                    let points = self.spell_targets(id);
                    if !points.is_empty() {
                        self.playing.as_mut().unwrap().adventure.aim =
                            Some((id, library::next(&points, p, d)));
                    }
                }
            }
            OrderAlly(id) => {
                if let Some(c) = s.player.companions.get_mut(&id) {
                    c.order = library::next(Order::ALL, c.order, 1);
                }
            }
            Caster | Recipient => {
                let mut roster = vec![0];
                roster.extend(
                    s.player
                        .companions
                        .iter()
                        .filter(|(_, c)| cmd == Recipient || c.hp > 0)
                        .map(|(&id, _)| id),
                );
                let v = if cmd == Caster {
                    &mut s.adventure.caster
                } else {
                    &mut s.adventure.recipient
                };
                *v = library::next(&roster, *v, 1);
                s.adventure.page = 0;
            }
            Continue => {
                s.adventure.lines.pop_front();
                if s.adventure.lines.is_empty() {
                    self.process_events();
                }
            }
            #[cfg(feature = "desktop")]
            Checkpoint(save) => {
                s.adventure.panel = None;
                match self.checkpoint(save) {
                    Ok(()) => self.message(if save {
                        "Checkpoint saved"
                    } else {
                        "Checkpoint restored"
                    }),
                    Err(e) => self.message(e),
                }
            }
            ScriptPage(d) => {
                s.adventure.scripts = s.adventure.scripts.saturating_add_signed(d as isize)
            }
            Inspect(trigger) | InspectAt(_, trigger) => {
                let p = match cmd {
                    InspectAt(p, _) => p,
                    _ => {
                        let Some((p, _)) = self.target() else { return };
                        p
                    }
                };
                self.playing.as_mut().unwrap().adventure.panel = None;
                let old = (self.selected, self.events.layer);
                self.selected = Some(p);
                self.events.layer = events::Layer::Object;
                self.graph_command(graph::Command::Open(trigger, 0));
                if let Some(g) = self.graph.as_mut() {
                    g.live = Some(p);
                }
                (self.selected, self.events.layer) = old;
            }
            Wake => {
                if let Some(v) = s.player.conditions.get_mut(&Condition::Sleep) {
                    *v = v.saturating_sub(1);
                    if *v == 0 {
                        s.player.conditions.remove(&Condition::Sleep);
                    }
                    self.process_events();
                }
            }
            Close => {
                s.adventure.aim = None;
                s.adventure.caster = 0;
                s.adventure.recipient = 0;
                s.adventure.panel = None;
                s.adventure.question = None;
                s.adventure.stock.clear();
                self.process_events();
            }
            Buy(id) => {
                if s.adventure.stock.contains(&id)
                    && let Some((_, mut req)) = s.adventure.question.take()
                {
                    req.ctx.purchase = Some(id);
                    s.adventure.stock.clear();
                    s.adventure.queue.push_front(req);
                    self.process_events();
                }
            }
            Answer(yes) if !s.adventure.stock.is_empty() => {
                if !yes {
                    self.play_cmd(Close)
                } else if s.adventure.stock.len() == 1 {
                    let item = s.adventure.stock[0];
                    self.play_cmd(Buy(item))
                }
            }
            Answer(yes) => {
                if let Some((_, mut req)) = s.adventure.question.take() {
                    req.ctx.answers.push(yes);
                    s.adventure.queue.push_front(req);
                    self.process_events();
                }
            }
            Revive => {
                s.player.hp = actor::max_hp(s.player.xp);
                self.camera = self.map().start_camera();
                self.relocate();
                self.broadcast(Trigger::Resurrection);
            }
            Drop(id) => self.drop_item(id),
            Stat(i) => {
                if i < 3 && s.player.points() > 0 {
                    s.player.bonus[i] += 1;
                    self.process_events();
                }
            }
            Favorite(id) => {
                let fav = &mut s.player.favorites;
                if let Some(i) = fav.iter().position(|&v| v == id) {
                    fav.remove(i);
                } else if fav.len() < 8 && s.player.spells.contains(&id) {
                    fav.push(id);
                }
            }
            Craft(id) => {
                let station = self.station();
                let local = self.local_recipe();
                let rules = &self.state.project.rules;
                let s = self.playing.as_mut().unwrap();
                match s.player.craft_here(rules, id, station, local) {
                    Err(Error::Target) => {
                        self.message(format!("Face a {}", rules.items[&id].goods.station.label()))
                    }
                    Ok(()) => {
                        s.adventure.panel = None;
                        self.message(format!("Made {}", rules.items[&id]));
                        self.process_events();
                    }
                    Err(e) => self.message(error_message(e, rules)),
                }
            }
            Live | Bag | Spells | Journal | Crafting => {
                if cmd != Spells {
                    s.adventure.caster = 0;
                    s.adventure.recipient = 0;
                }
                s.adventure.panel = Some(cmd);
                s.adventure.page = 0;
            }
            Page(d) => s.adventure.page = s.adventure.page.saturating_add_signed(d as isize),
            Use(id) => {
                s.adventure.panel = None;
                self.use_item(id);
            }
            Spell(id) => {
                s.adventure.panel = None;
                self.cast_spell(id);
            }
            Attack => self.attack(),
            Event(t) => {
                if t == Trigger::Search
                    && let Some(p) = self.interaction_ahead()
                    && self.fixture_action(p, false, true)
                {
                    return;
                }
                if let Some((p, b)) = self.target() {
                    if self.state.project.rules.behaviors[&b.behavior]
                        .events
                        .contains_key(&t)
                    {
                        self.event_at(p, b, t, None);
                    } else if t == Trigger::Talk || t == Trigger::Pick {
                        self.run_behavior(p, b)
                    } else {
                        self.message(
                            self.lib
                                .brush(self.cells()[&p].object.unwrap())
                                .name
                                .clone(),
                        );
                    }
                } else {
                    self.message("Nothing in reach");
                }
            }
        }
        self.clear_keys();
    }
    pub(super) fn target(&self) -> Option<(Point, Binding)> {
        let p = self.interaction_ahead()?;
        Some((p, self.cells()[&p].binding?))
    }
    pub(super) fn run_behavior(&mut self, p: Point, b: Binding) {
        let Some(s) = &self.playing else { return };
        if s.fixtures.unlocked.contains(&b.placement) {
            self.toggle_door(p);
            return;
        }
        if s.fixtures.claimed.contains(&b.placement) {
            self.message("Already empty");
            return;
        }
        if !self.state.project.rules.behaviors[&b.behavior]
            .events
            .contains_key(&Trigger::Interact)
        {
            if self.cells()[&p]
                .object
                .is_some_and(|id| self.lib.is_door(id))
            {
                self.toggle_door(p);
            }
            return;
        }
        self.event_at(p, b, Trigger::Interact, None)
    }
    fn event_at(&mut self, at: Point, binding: Binding, trigger: Trigger, used: Option<Id>) {
        self.enqueue(at, binding, trigger, used);
        self.process_events();
    }
    pub(super) fn enqueue(
        &mut self,
        at: Point,
        binding: Binding,
        trigger: Trigger,
        used: Option<Id>,
    ) {
        let event = &self.state.project.rules.behaviors[&binding.behavior];
        if !event.events.contains_key(&trigger) {
            return;
        }
        let door = self
            .cells()
            .get(&at)
            .and_then(|c| c.object)
            .is_some_and(|b| self.lib.is_door(b));
        let now = self.now_ms();
        let Some(s) = self.playing.as_mut() else {
            return;
        };
        let ctx = Context {
            minute: s.clock.minute_at(now) as u16,
            seed: s.adventure.roll(),
            used,
            door,
            ..Default::default()
        };
        s.adventure.queue.push_back(Request {
            at,
            binding,
            trigger,
            ctx,
        })
    }
    pub(super) fn broadcast(&mut self, t: Trigger) {
        let list = self.local_bindings();
        for (p, b) in list {
            self.enqueue(p, b, t, None)
        }
        self.process_events();
    }
    #[cfg(feature = "desktop")]
    pub(super) fn start_events_if_new(&mut self) {
        let id = (self.map().id, self.camera.level);
        if !self
            .playing
            .as_ref()
            .unwrap()
            .adventure
            .started
            .contains(&id)
        {
            self.start_events();
        }
    }
    pub(super) fn start_events(&mut self) {
        let id = (self.map().id, self.camera.level);
        if let Some(s) = &mut self.playing {
            s.player.weather = self
                .state
                .project
                .rules
                .catalogs
                .weather
                .get(&id.0)
                .copied()
                .unwrap_or_default();
            s.adventure.fired.clear();
            s.adventure.queue.clear();
            if s.adventure.started.insert(id) {
                if s.adventure.groups.insert(id) {
                    self.spawn_groups();
                }
                self.poll_changes(true);
                self.broadcast(Trigger::Start)
            }
        }
    }
    pub(super) fn process_events(&mut self) {
        let Some(s) = &mut self.playing else { return };
        if !s.adventure.lines.is_empty() || s.adventure.rolling || s.adventure.question.is_some() {
            return;
        }
        s.adventure.rolling = true;
        self.poll_changes(false);
        // Bound cascading actions (map transfers and property changes).
        for _ in 0..256 {
            let s = self.playing.as_mut().unwrap();
            let Some(req) = s.adventure.queue.pop_front() else {
                break;
            };
            let b = req.binding;
            let rules = &self.state.project.rules;
            let old = s.player.clone();
            let before_world = s.fixtures.clone();
            let old_hp = s.fixtures.hp.get(&b.placement).copied();
            let result = rules.execute(b, req.trigger, &req.ctx, &mut s.fixtures, &mut s.player);
            let mut report = match result {
                Ok(r) => r,
                Err(err) => {
                    self.message(error_message(err, rules));
                    continue;
                }
            };
            if report.effects.iter().any(|effect| match effect {
                Effect::Magic(id) => !self.valid_spell_target(*id, req.at),
                Effect::Destination(id) => !self.valid_destination(*id),
                _ => false,
            }) {
                let s = self.playing.as_mut().unwrap();
                s.player = old;
                s.fixtures = before_world;
                self.message("Invalid spell destination");
                continue;
            }
            let s = self.playing.as_mut().unwrap();
            if let Some(q) = report.question.take() {
                self.notice = None;
                s.adventure.replies = report.replies;
                s.adventure.stock = report.stock;
                s.adventure.page = 0;
                s.adventure.question = Some((q, req));
                break;
            }

            let died = s.player.hp == 0 && old.hp != 0;
            let defeated = s.fixtures.hp.get(&b.placement) == Some(&0) && old_hp != Some(0);
            if defeated {
                self.react_at(req.at, true);
                self.enqueue(req.at, b, Trigger::Defeated, None)
            }
            if died {
                self.broadcast(Trigger::Death)
            }
            self.poll_changes(false);
            if req.trigger == Trigger::Interact
                && self.cells().get(&req.at).is_some_and(|c| {
                    c.binding == Some(b)
                        && matches!(c.fixture.kind, setup::Type::Chest | setup::Type::Door)
                })
                && (self
                    .playing
                    .as_ref()
                    .unwrap()
                    .fixtures
                    .claimed
                    .contains(&b.placement)
                    || report.effects.contains(&Effect::Open))
            {
                self.toggle_fixture(req.at);
            }
            let joined = self
                .playing
                .as_ref()
                .unwrap()
                .player
                .party
                .difference(&old.party)
                .next()
                .copied();
            self.apply_report(req.at, Some(b), report);
            if let Some(id) = joined
                && let Some(c) = self
                    .playing
                    .as_mut()
                    .unwrap()
                    .player
                    .companions
                    .get_mut(&id)
            {
                c.position = Some((
                    self.state.project.maps[self.state.map].id,
                    self.camera.level,
                    req.at,
                ));
            }
            if !self.playing.as_ref().unwrap().adventure.lines.is_empty()
                || self.playing.as_ref().unwrap().player.won
            {
                break;
            }
        }
        let s = self.playing.as_mut().unwrap();
        s.adventure.rolling = false;
        if s.adventure.lines.is_empty() && s.adventure.question.is_none() {
            s.adventure.fired.clear();
            s.adventure.queue.clear()
        }
    }
    pub(super) fn apply_report(&mut self, p: Point, b: Option<Binding>, report: Report) {
        let rules = &self.state.project.rules;
        let speaker = b.and_then(|b| rules.behaviors.get(&b.behavior)?.speaker);
        // RPGCore prefixes Say output for text clients. The portrait header
        // draws this name separately. Never infer an actor from user text.
        let prefix = speaker
            .and_then(|id| rules.actors.get(&id))
            .map(|a| format!("{} — ", a.name));
        let body = |text: String| match prefix.as_ref().and_then(|s| text.strip_prefix(s)) {
            Some(line) => line.to_owned(),
            None => text,
        };
        // A one-line toast would be hidden underneath the end screen.
        if report.lines.len() > 1
            || report
                .lines
                .iter()
                .any(|line| line.contains('\n') || line.chars().count() > 68)
            || (!report.lines.is_empty()
                && self
                    .playing
                    .as_ref()
                    .is_some_and(|s| s.player.won || s.player.hp == 0))
        {
            self.notice = None;
            let lines = &mut self.playing.as_mut().unwrap().adventure.lines;
            for text in report.lines {
                let wrapped = ui::dialogue_lines(
                    &body(text),
                    if speaker.is_some() { 50 } else { 54 },
                    usize::MAX,
                );
                lines.extend(wrapped.chunks(7).map(|page| Dialogue {
                    speaker,
                    text: page.join("\n"),
                }));
            }
        } else if !report.message.is_empty() {
            // Later operations can replace a Say with a receipt or other
            // system message. Keep those messages separate from speech.
            if report.lines.last() == Some(&report.message) {
                self.notice = Some((
                    Instant::now(),
                    Dialogue {
                        speaker,
                        text: body(report.message),
                    },
                ));
            } else {
                self.message(report.message)
            }
        }
        let fixtures = &self.playing.as_ref().unwrap().fixtures;
        if let Some(b) = b
            && fixtures.hidden.contains(&b.placement)
        {
            // A spell may remove a defeated target before resolving its hit.
            let dead = fixtures.hp.get(&b.placement) == Some(&0);
            let fallen = self
                .state
                .project
                .rules
                .behaviors
                .get(&b.behavior)
                .and_then(|e| e.speaker)
                .and_then(|a| self.lib.costume(&self.state.project.rules, a, None));
            if let Some(cell) = self.cells_mut().get_mut(&p)
                && cell.binding == Some(b)
            {
                if dead && let Some(id) = cell.object.filter(|&id| direction::rigged(id)) {
                    let mut motion = direction::Motion::new(id, direction::Act::Fall);
                    motion.fallen = fallen;
                    cell.motion = Some(motion);
                }
                cell.object = None;
                cell.binding = None;
                cell.light = None;
            }
        }
        let source = self.state.map;
        for effect in report.effects {
            if source != self.state.map {
                break;
            }
            match effect {
                Effect::Move(kind, config) => {
                    if let Some(b) = b {
                        self.start_routine(p, b, &config, kind);
                    }
                }
                Effect::Destination(id) => {
                    if let Some((map, arrival)) = self.arrival_in(id) {
                        self.travel(Gate {
                            map,
                            arrival: Some(arrival),
                            walk_in: false,
                        });
                    }
                }
                Effect::Tone(id) => {
                    if let Some(sound) = self.state.project.rules.catalogs.sounds.get(&id) {
                        self.playing.as_mut().unwrap().adventure.play_sound(sound);
                    }
                }
                Effect::Visual(config, tint) => {
                    if let Some(b) = b {
                        let map = self.map().id;
                        let a = &mut self.playing.as_mut().unwrap().adventure;
                        let layer = super::colors::ActiveGrade {
                            config,
                            tint,
                            b,
                            map,
                            level: self.camera.level,
                            point: p,
                            start: a.steps,
                        };
                        a.visuals.retain(|v| {
                            !v.matches(&layer.config, b, map, self.camera.level, p)
                                || v.config.grade != layer.config.grade
                                || (v.config.grade.is_none() && v.tint != tint)
                        });
                        if a.visuals.len() >= crate::rpg_color::fx::MAX_STACK {
                            a.visuals.remove(0);
                        }
                        a.visuals.push(layer);
                    }
                }
                Effect::ClearVisual(config) => {
                    let map = self.map().id;
                    if let Some(b) = b {
                        self.playing
                            .as_mut()
                            .unwrap()
                            .adventure
                            .visuals
                            .retain(|v| !v.matches(&config, b, map, self.camera.level, p));
                    }
                }
                Effect::Shake(config) => {
                    let a = &mut self.playing.as_mut().unwrap().adventure;
                    if let Some(sound) = self.state.project.rules.catalogs.sounds.get(&config.cue) {
                        a.play_sound(sound)
                    } else {
                        a.sound(2)
                    }
                    a.shake = Some(config);
                    a.quake = Some(Instant::now());
                }
                Effect::Magic(id) => self.magic_effect(id, p),
                Effect::CastMenu => self.play_cmd(Cmd::Spells),
                Effect::Open => {
                    if let Some(c) = self.cells_mut().get_mut(&p) {
                        c.fixture.sealed = false;
                    }
                    self.opened.insert((self.camera.level, p));
                }
                Effect::Recall => {
                    self.camera = self.map().start_camera();
                    self.relocate();
                }
                Effect::Travel(map) => self.travel(Gate {
                    map,
                    arrival: None,
                    walk_in: false,
                }),
                Effect::Walk(goal) => {
                    if let Some(b) = b {
                        self.playing
                            .as_mut()
                            .unwrap()
                            .adventure
                            .goals
                            .insert(b.placement, goal);
                    }
                }
                Effect::Sound(cue) => self.playing.as_mut().unwrap().adventure.sound(cue),
                Effect::Quake => {
                    self.playing.as_mut().unwrap().adventure.sound(2);
                    self.playing.as_mut().unwrap().adventure.quake = Some(Instant::now())
                }
            }
        }
    }
    fn use_item(&mut self, id: Id) {
        if let Some((p, b)) = self.target()
            && self.state.project.rules.behaviors[&b.behavior]
                .events
                .contains_key(&Trigger::UseItem)
            && self
                .playing
                .as_ref()
                .unwrap()
                .player
                .inventory
                .contains_key(&id)
        {
            self.event_at(p, b, Trigger::UseItem, Some(id));
            return;
        }
        let s = self.playing.as_mut().unwrap();
        let rules = &self.state.project.rules;
        match rules.use_item(id, &mut s.player) {
            Ok(text) => {
                self.message(text);
                self.process_events()
            }
            Err(err) => self.message(error_message(err, rules)),
        }
    }
    pub(super) fn cast(&mut self) {
        if let Some(&id) = self.playing.as_ref().and_then(|s| s.player.spells.first()) {
            self.cast_spell(id)
        }
    }
    fn cast_spell(&mut self, id: Id) {
        let range = self
            .state
            .project
            .rules
            .spells
            .get(&id)
            .map_or(2, |s| if s.range == 0 { 2 } else { s.range });
        let p = if self.state.project.rules.spells.get(&id).is_some_and(|s| {
            matches!(
                s.effect,
                Magic::Vanish
                    | Magic::Summon
                    | Magic::Mirror
                    | Magic::Fire
                    | Magic::Energy
                    | Magic::Venom
                    | Magic::Slumber
                    | Magic::Barrier
                    | Magic::Dispel
            )
        }) {
            self.front()
        } else {
            self.ray_target(range).unwrap_or(self.camera.point())
        };
        let p = if self
            .state
            .project
            .rules
            .spells
            .get(&id)
            .is_some_and(|s| s.effect == Magic::Blink)
        {
            self.landing(range).unwrap_or(self.camera.point())
        } else {
            p
        };
        self.cast_at(id, p);
    }
    pub(super) fn cast_at(&mut self, id: Id, p: Point) {
        let a = &mut self.playing.as_mut().unwrap().adventure;
        let (caster, recipient) = (a.caster, a.recipient);
        a.caster = 0;
        a.recipient = 0;
        let Some(spell) = self.state.project.rules.spells.get(&id) else {
            return;
        };
        if !self.cells().contains_key(&p)
            || (super::magic::aimed(spell.effect) && !self.in_spell_range(spell, p))
        {
            self.message("No target");
            return;
        }
        let cell = self.cells().get(&p).copied().unwrap_or_default();
        let door = cell.object.is_some_and(|b| self.lib.is_door(b));
        if !self.valid_spell_target(id, p) {
            self.message("No valid target in reach");
            return;
        }
        let s = self.playing.as_mut().unwrap();
        let rules = &self.state.project.rules;

        match rules.cast_as(
            id,
            caster,
            recipient,
            &mut s.player,
            &mut s.fixtures,
            cell.binding,
            door,
        ) {
            Ok(report) => {
                if caster == 0 {
                    s.adventure.motion = Some(direction::Motion::new(
                        rules.actors[&s.player.actor].icon,
                        direction::Act::Cast,
                    ));
                }
                if caster != 0
                    && let Some(actor) = rules.actors.get(&caster)
                {
                    s.adventure.companion_motion.insert(
                        caster,
                        direction::Motion::new(actor.icon, direction::Act::Cast),
                    );
                }
                let strike = matches!(rules.spells[&id].effect, Magic::Strike | Magic::Drain);
                if strike {
                    s.adventure.bolt = Some((p, id, Instant::now()));
                }
                let revival = recipient == 0 && rules.spells[&id].effect == Magic::Revive;
                self.apply_report(p, cell.binding, report);
                if revival {
                    self.broadcast(Trigger::Resurrection);
                }
                if strike && let Some(b) = cell.binding {
                    self.after_attack(p, b)
                }
                self.process_events()
            }
            Err(err) => self.message(error_message(err, rules)),
        }
    }
    fn attack(&mut self) {
        let range = self
            .playing
            .as_ref()
            .and_then(|s| s.player.equipped.weapon)
            .and_then(|i| self.state.project.rules.items.get(&i))
            .map_or(2, |i| {
                if i.goods.reach != 0 {
                    i.goods.reach
                } else if i.kind == ItemKind::Ranged {
                    6
                } else {
                    2
                }
            });
        let Some((p, b)) = self
            .ray_target(range)
            .and_then(|p| Some((p, self.cells()[&p].binding?)))
        else {
            self.message("No target in reach");
            return;
        };
        let rules = &self.state.project.rules;
        let e = &rules.behaviors[&b.behavior];
        if e.speaker.is_none() && e.events.contains_key(&Trigger::Attack) {
            self.event_at(p, b, Trigger::Attack, None);
            return;
        }
        let s = self.playing.as_mut().unwrap();
        let roll = s.adventure.roll() % 100;
        let prior_hp = s.fixtures.hp.get(&b.placement).copied();
        match rules.strike(b, &mut s.fixtures, &mut s.player, None, roll) {
            Ok(text) => {
                s.adventure.motion = Some(direction::Motion::new(
                    rules.actors[&s.player.actor].icon,
                    direction::Act::Attack,
                ));
                let hit = s.fixtures.hp.get(&b.placement).copied() != prior_hp;
                self.message(text);
                self.resolve_attack(p, b, hit);
            }
            Err(err) => self.message(error_message(err, rules)),
        }
    }
    pub(super) fn after_attack(&mut self, p: Point, b: Binding) {
        self.resolve_attack(p, b, true)
    }
    fn resolve_attack(&mut self, p: Point, b: Binding, hit: bool) {
        let dead = self.playing.as_ref().unwrap().fixtures.hp.get(&b.placement) == Some(&0);
        if hit {
            self.react_at(p, dead);
        }
        self.enqueue(p, b, Trigger::Attack, None);
        if dead {
            let s = self.playing.as_mut().unwrap();
            s.adventure.summon_power.remove(&b.placement);
            s.adventure.summons.remove(&b.placement);
            self.enqueue(p, b, Trigger::Defeated, None);
            self.apply_report(p, Some(b), Report::default())
        } else {
            self.retaliate(p, b)
        }
        self.process_events();
    }
    fn retaliate(&mut self, at: Point, b: Binding) {
        if self
            .playing
            .as_ref()
            .unwrap()
            .fixtures
            .conditions
            .get(&b.placement)
            .is_some_and(|v| {
                v.contains_key(&Condition::Sleep)
                    || v.contains_key(&Condition::Charm)
                    || v.contains_key(&Condition::Fear)
            })
        {
            return;
        }
        let here = self.camera.point();
        let Some(actor_id) = self.state.project.rules.behaviors[&b.behavior].speaker else {
            return;
        };
        if self.cells().get(&at).is_some_and(|c| c.binding == Some(b)) {
            let c = self.cells_mut().get_mut(&at).unwrap();
            if let Some(id) = c.object {
                c.heading = direction::towards(at, here);
                let mut m = direction::Motion::new(id, direction::Act::Attack);
                if c.motion
                    .is_some_and(|old| old.action == direction::Act::Hurt && old.live())
                {
                    m = m.after(c.motion.unwrap(), 195);
                }
                c.motion = Some(m);
            }
        }
        let rules = &self.state.project.rules;
        let a = &rules.actors[&actor_id];
        let s = self.playing.as_mut().unwrap();
        let p = &mut s.player;
        let weapon = a.loadout(rules).weapon.and_then(|i| rules.items.get(&i));
        if let Some(n) = actor::physical_damage(
            a.attributes[0],
            a.attributes[1],
            p.stats(&rules.actors[&p.actor])[1],
            weapon.is_none_or(|i| i.kind != ItemKind::Ranged),
            weapon.map_or(2, |i| i.power),
            p.equipped.protection(rules),
            s.adventure.roll() % 100,
        ) {
            let n = if s
                .fixtures
                .conditions
                .get(&b.placement)
                .is_some_and(|m| m.contains_key(&Condition::Rat))
            {
                1
            } else {
                n
            };
            if let Some((&id, guard)) = p.companions.iter_mut().find(|(_, c)| {
                c.hp > 0
                    && c.order == Order::Guard
                    && c.position.is_some_and(|(m, l, q)| {
                        m == self.state.project.maps[self.state.map].id
                            && l == self.camera.level
                            && distance(q, self.camera.point()) <= 2
                    })
            }) {
                let armor = guard.equipped.protection(rules);
                guard.hp = guard.hp.saturating_sub(n.saturating_sub(armor).max(1));
                let act = if guard.hp == 0 {
                    direction::Act::Fall
                } else {
                    direction::Act::Hurt
                };
                s.adventure
                    .companion_motion
                    .insert(id, direction::Motion::new(rules.actors[&id].icon, act));
                if guard.hp == 0 {
                    s.adventure.caster = 0;
                    self.message(format!("{} fell", rules.actors[&id].name));
                }
                return;
            }
            p.damage(n);
            let action = if p.hp == 0 {
                direction::Act::Fall
            } else {
                direction::Act::Hurt
            };
            let mut motion = direction::Motion::new(rules.actors[&p.actor].icon, action);
            if s.adventure.motion.is_some_and(|m| {
                m.live() && matches!(m.action, direction::Act::Attack | direction::Act::Cast)
            }) {
                motion = motion.after(s.adventure.motion.unwrap(), 480);
            }
            s.adventure.motion = Some(motion);
            if p.hp == 0 {
                self.broadcast(Trigger::Death)
            } else {
                self.process_events();
            }
        }
    }
    pub(super) fn world_step(&mut self) {
        let Some(s) = self.playing.as_mut() else {
            return;
        };
        if s.modal() {
            return;
        }
        s.adventure.seated = false;
        s.player.tick_items();
        s.adventure.steps = s.adventure.steps.wrapping_add(1);
        let step = s.adventure.steps;
        self.tick_items();
        self.tick_magic();
        if !self.playing.as_ref().unwrap().modal() {
            self.advance_companions();
        }
        if self.playing.as_ref().unwrap().modal() {
            return;
        }
        let before = self.state.map;
        self.start_events();
        if self.state.map != before || self.playing.as_ref().unwrap().modal() {
            return;
        }
        let here = self.camera.point();
        let map = self.state.map;
        self.fixture_action(here, true, false);
        if self.playing.as_ref().unwrap().modal() || map != self.state.map {
            return;
        }
        let cell = self.cells()[&here];
        for b in [cell.tile, cell.binding, cell.ground].into_iter().flatten() {
            self.enqueue(here, b, Trigger::Enter, None);
        }
        for (p, b) in self.local_bindings() {
            self.enqueue(p, b, Trigger::Turn, None);
            self.enqueue(p, b, Trigger::Routine, None);
        }
        self.process_events();
        if map != self.state.map || self.playing.as_ref().unwrap().modal() {
            return;
        }
        let actors = self
            .cells()
            .iter()
            .filter_map(|(&p, c)| {
                let b = c.binding?;
                let a = self.state.project.rules.behaviors[&b.behavior].speaker?;
                Some((p, b, a))
            })
            .collect::<Vec<_>>();
        for (p, b, a) in actors {
            let state = &mut self.playing.as_mut().unwrap().adventure;
            if let Some(rest) = state.rest.get_mut(&b.placement)
                && *rest > 0
                && !state.goals.contains_key(&b.placement)
            {
                *rest -= 1;
                continue;
            }
            let s = self.playing.as_ref().unwrap();
            let id = b.placement;
            let flags = s.fixtures.conditions.get(&id);
            let has = |condition| flags.is_some_and(|m| m.contains_key(&condition));
            if s.player.conditions.contains_key(&Condition::Frozen)
                || has(Condition::Sleep)
                || (step % 2 == 0 && s.player.conditions.contains_key(&Condition::Haste))
            {
                continue;
            }
            let confused = has(Condition::Confused);
            if has(Condition::Charm) && self.ally_attack(p, id, 3, 3) {
                continue;
            }
            if confused && step % 2 == 0 && self.ally_attack(p, id, 1, 2) {
                continue;
            }
            let s = self.playing.as_ref().unwrap();
            let actor = &self.state.project.rules.actors[&a];
            let flags = s.fixtures.conditions.get(&id);
            let has = |condition| flags.is_some_and(|m| m.contains_key(&condition));
            let mood = if has(Condition::Charm)
                || has(Condition::Fear)
                || has(Condition::Confused)
                || s.player.conditions.contains_key(&Condition::Invisible)
            {
                Reaction::Friendly
            } else {
                s.fixtures
                    .reactions
                    .get(&id)
                    .copied()
                    .unwrap_or(actor.reaction)
            };
            let routine = s
                .fixtures
                .routines
                .get(&id)
                .copied()
                .unwrap_or(actor.routine);
            let distance = p[0].abs_diff(here[0]) + p[1].abs_diff(here[1]);
            if mood == Reaction::Hostile && distance <= 1 {
                self.retaliate(p, b);
                if self.state.map != map || self.playing.as_ref().unwrap().modal() {
                    break;
                }
                continue;
            }
            let goal = s.adventure.goals.get(&id).copied();
            let mut directions = [[1, 0], [0, 1], [-1, 0], [0, -1]];
            directions.rotate_left((step.wrapping_add(id) % 4) as usize);
            let target = goal.or_else(|| {
                (routine == Routine::Guard && mood == Reaction::Hostile && distance <= 6)
                    .then_some(here)
            });
            let next = if has(Condition::Fear) || has(Condition::Confused) {
                directions
                    .into_iter()
                    .map(|[x, y]| [p[0] + x, p[1] + y])
                    .filter(|q| self.npc_can_step(p, *q, here))
                    .max_by_key(|q| {
                        if has(Condition::Fear) {
                            here[0].abs_diff(q[0]) + here[1].abs_diff(q[1])
                        } else {
                            0
                        }
                    })
            } else if let Some(t) = target {
                self.next_step(p, t, here)
            } else if routine == Routine::Wander && !self.within_patrol(b, p) {
                self.next_step(p, s.adventure.patrol[&id].0, here)
            } else if routine == Routine::Wander {
                directions
                    .into_iter()
                    .map(|[x, y]| [p[0] + x, p[1] + y])
                    .find(|q| self.npc_can_step(p, *q, here) && self.within_patrol(b, *q))
            } else {
                None
            };
            if let Some(q) = next {
                let from = self.cells_mut().get_mut(&p).unwrap();
                let moved = (from.object.take(), from.binding.take(), from.light.take());
                from.motion = None;
                from.heading = 4;
                let to = self.cells_mut().get_mut(&q).unwrap();
                (to.object, to.binding, to.light) = moved;
                to.heading = direction::towards(p, q);
                to.motion = to
                    .object
                    .map(|id| direction::Motion::new(id, direction::Act::Walk));
                let state = &mut self.playing.as_mut().unwrap().adventure;
                if let Some([lo, hi]) = state.pauses.get(&id).copied() {
                    let wait = lo + state.roll() % hi.saturating_sub(lo).saturating_add(1);
                    state.rest.insert(id, wait);
                }
                if goal == Some(q) {
                    self.playing.as_mut().unwrap().adventure.goals.remove(&id);
                }
            }
        }
    }
}
