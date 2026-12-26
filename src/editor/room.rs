//! A private two-seat development host. Each trusted loopback endpoint owns
//! one seat. The wire format carries intentions, never identities or results.
use super::*;
use crate::rpg_rules::encounter::{Player, Trigger};
use adventure::{Adventure, Cmd};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

#[derive(Deserialize, Serialize)]
struct Seat {
    map: usize,
    camera: Camera,
    player: Player,
    adventure: Adventure,
}

#[derive(Deserialize, Serialize)]
struct Room {
    current: usize,
    last: [u64; 2],
    other: Seat,
    revision: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    sequence: u64,
    action: Intent,
}

#[derive(Deserialize)]
enum Intent {
    Forward,
    Back,
    Left,
    Right,
    Interact,
    Attack,
    Use(u32),
    Cast(u32),
    CastAt(u32, Point),
    CastParty {
        spell: u32,
        caster: u32,
        recipient: u32,
        at: Point,
    },
    Order(u32),
    Buy(u32),
    Answer(bool),
    Cancel,
    Talk,
    Pick,
    Search,
    Look,
    Craft(u32),
    Revive,
    Continue,
    Wake,
}
impl Room {
    fn new(e: &mut Editor) -> Self {
        let other = Seat {
            map: e.state.map,
            camera: e.camera,
            player: e.state.project.rules.spawn().unwrap(),
            adventure: Default::default(),
        };
        e.play();
        Self {
            current: 0,
            last: [0; 2],
            other,
            revision: 0,
        }
    }
    fn switch(&mut self, e: &mut Editor, seat: usize) {
        if self.current == seat {
            return;
        }
        use std::mem::swap;
        let s = e.playing.as_mut().unwrap();
        let b = &mut self.other;
        s.doors.insert(e.state.map, std::mem::take(&mut e.opened));
        swap(&mut e.state.map, &mut b.map);
        swap(&mut e.camera, &mut b.camera);
        swap(&mut s.player, &mut b.player);
        // Map simulations stay in the room. Each visitor keeps their own
        // dialogue, quest state, threshold samples and private presentation.
        let a = &mut s.adventure;
        swap(a, &mut b.adventure);
        macro_rules! shared { ($($field:ident),*) => {$(swap(&mut a.$field,&mut b.adventure.$field);)*} }
        shared!(
            steps,
            elapsed_minutes,
            clock_elapsed,
            summon_power,
            summons,
            fields,
            goals,
            homes,
            rest,
            patrol,
            pauses,
            groups
        );
        e.opened = s.doors.remove(&e.state.map).unwrap_or_default();
        self.current = seat;
        e.clear_entry();
        e.start_events_if_new();
    }
    fn view(&self, e: &Editor, seat: usize) -> Value {
        let session = e.playing.as_ref().unwrap();
        let (map, cam, p, a) = if self.current == seat {
            (e.state.map, e.camera, &session.player, &session.adventure)
        } else {
            (
                self.other.map,
                self.other.camera,
                &self.other.player,
                &self.other.adventure,
            )
        };
        let m = &e.state.project.maps[map];
        let opened = if map == e.state.map {
            Some(&e.opened)
        } else {
            session.doors.get(&map)
        };
        let appearance = |id: &u32| {
            e.state
                .project
                .rules
                .actors
                .get(id)
                .and_then(|a| a.profile.humanoid.then_some(a.profile.appearance))
        };
        let mut nearby = Vec::new();
        let cells = m.layer(cam.level);
        for (&q, c) in cells {
            let here = cam.point();
            if q[0].abs_diff(here[0]) + q[1].abs_diff(here[1]) > 8 {
                continue;
            }
            let host = opening::anchor(cells, q);
            let b = cells[&host].binding.map(|b| b.placement);
            let actor = c
                .binding
                .and_then(|b| e.state.project.rules.behaviors.get(&b.behavior)?.speaker);
            nearby.push(json!({"at":q,"object":c.object,"wall":c.wall,"actor":actor,"appearance":actor.as_ref().and_then(appearance),
              "equipped":actor.map(|id|e.state.project.rules.actors[&id].loadout(&e.state.project.rules)),
              "heading":c.heading,"motion":c.motion.filter(|m|m.live()).map(|m|m.current().state()),
              "opening":cells[&host].facade.entrance.frame().then_some(host),
              "open":opened.is_some_and(|d|d.contains(&(cam.level,host))),
              "claimed":b.is_some_and(|id|session.fixtures.claimed.contains(&id)),
              "unlocked":b.is_some_and(|id|session.fixtures.unlocked.contains(&id))}));
        }
        let (other, position) = if self.current == seat {
            (self.other.map, self.other.camera)
        } else {
            (e.state.map, e.camera)
        };
        let companion = (other == map
            && position.level == cam.level
            && (position.x - cam.x).abs() <= 8.
            && (position.y - cam.y).abs() <= 8.)
            .then_some(position.point());
        let peer = if seat == self.current {
            &self.other.player
        } else {
            &session.player
        };
        let notice = e
            .notice
            .as_ref()
            .filter(|_| self.current == seat)
            .map(|(_, n)| n);
        let rules = &e.state.project.rules;
        let speaker = if a.question.is_some() || !a.lines.is_empty() {
            a.speaker(rules)
        } else {
            notice.and_then(|n| n.speaker)
        };
        let portrait = speaker.and_then(|id| {
            let actor = rules.actors.get(&id)?;
            let gear = adventure::live_gear(p, id).unwrap_or_else(|| actor.loadout(rules));
            Some(json!({
                "actor":id, "name":actor.name, "icon":actor.icon,
                "appearance":appearance(&id), "equipped":gear
            }))
        });
        json!({"sequence":self.last[seat],"revision":self.revision,"map":m.id,"camera":cam,"player":p,"appearance":appearance(&p.actor),"motion":a.motion.filter(|m|m.live()).map(|m|m.current().state()),
        "speaker":portrait,"line":a.lines.front().map(|page|&page.text),"question":a.question.as_ref().map(|q|&q.0),"stock":a.stock,"replies":a.replies,"nearby":nearby,"companion":companion,
        "companion_heading":companion.map(|_|position.yaw),
        "companion_appearance":companion.and_then(|_|appearance(&peer.actor)),
        "companion_actor":companion.map(|_|peer.actor),
        "companion_equipped":companion.map(|_|peer.equipped),
        "companion_motion":companion.and(if seat==self.current{self.other.adventure.motion}else{session.adventure.motion}).filter(|m|m.live()).map(|m|m.current().state()),
        "minute":session.clock.minute_at(e.now_ms()),"message":notice.map(|n|&n.text)})
    }
    fn command(&mut self, e: &mut Editor, seat: usize, input: Input) -> Result<(), String> {
        if self.last[seat].checked_add(1) != Some(input.sequence) {
            return Err("Out of order".into());
        }
        e.notice = None;
        self.switch(e, seat);
        e.clear_entry();
        let s = e.playing.as_ref().unwrap();
        use Intent::*;
        if matches!(input.action, Continue) != !s.adventure.lines.is_empty() {
            return Err("Check pending dialogue line".into());
        }
        let pending = s.adventure.question.is_some();
        if pending != matches!(input.action, Answer(_) | Buy(_) | Cancel) {
            return Err("Check pending dialogue".into());
        }
        if pending && !matches!(input.action, Cancel) {
            let req = &s.adventure.question.as_ref().unwrap().1;
            if req.binding.placement != u32::MAX
                && !e
                    .cells()
                    .get(&req.at)
                    .is_some_and(|c| [c.binding, c.tile, c.ground].contains(&Some(req.binding)))
            {
                return Err("Target moved. Cancel the dialogue".into());
            }
        }
        if s.asleep() && !pending && !matches!(input.action, Wake | Revive) {
            return Err("Wait to wake".into());
        }
        if s.player.won || (s.player.hp == 0) != matches!(input.action, Revive) {
            return Err("Unavailable".into());
        }
        match input.action {
            Forward | Back => {
                let sign = if matches!(input.action, Forward) {
                    1.
                } else {
                    -1.
                };
                let [x, z] = e.camera.forward();
                let start = e.camera;
                let map = e.state.map;
                let speed = e.wade_speed();
                for step in 1..=8 {
                    let scale = sign * step as f32 / 8. * speed;
                    e.walk_to(start.x + x * scale, start.y + z * scale);
                    if e.state.map != map
                        || e.entry.is_some()
                        || e.playing.as_ref().unwrap().modal()
                    {
                        break;
                    }
                }
            }
            Left | Right => {
                let turn = if matches!(input.action, Left) {
                    -1.
                } else {
                    1.
                };
                e.camera.yaw = (e.camera.yaw + turn * std::f32::consts::FRAC_PI_2)
                    .rem_euclid(std::f32::consts::TAU);
            }
            Interact => e.interact(),
            Attack => e.play_cmd(Cmd::Attack),
            Use(id) => e.play_cmd(Cmd::Use(id)),
            CastParty {
                spell,
                caster,
                recipient,
                at,
            } => {
                let r = &e.state.project.rules;
                r.spells.get(&spell).ok_or("Unknown spell")?;
                let aimed = e.state.project.aimed(spell);
                if aimed && !e.spell_targets(spell).contains(&at) {
                    return Err("Invalid target".into());
                }
                let s = e.playing.as_mut().unwrap();
                if [caster, recipient]
                    .iter()
                    .any(|id| *id != 0 && !s.player.companions.contains_key(id))
                {
                    return Err("Unknown member".into());
                }
                s.adventure.caster = caster;
                s.adventure.recipient = recipient;
                if aimed {
                    e.cast_at(spell, at)
                } else {
                    e.play_cmd(Cmd::Spell(spell))
                }
            }
            CastAt(id, p) => {
                if !e
                    .state
                    .project
                    .rules
                    .spells
                    .get(&id)
                    .is_some_and(|_| e.state.project.aimed(id))
                    || !e.spell_targets(id).contains(&p)
                {
                    return Err("Invalid target".into());
                }
                e.cast_at(id, p);
            }
            Order(id) => e.play_cmd(Cmd::OrderAlly(id)),
            Cast(id) => e.play_cmd(Cmd::Spell(id)),
            Craft(id) => e.play_cmd(Cmd::Craft(id)),
            Answer(v) => e.play_cmd(Cmd::Answer(v)),
            Buy(id) => e.play_cmd(Cmd::Buy(id)),
            Cancel => e.play_cmd(Cmd::Close),
            Revive => e.play_cmd(Cmd::Revive),
            Continue => e.play_cmd(Cmd::Continue),
            Wake => e.play_cmd(Cmd::Wake),
            Talk => e.play_cmd(Cmd::Event(Trigger::Talk)),
            Pick => e.play_cmd(Cmd::Event(Trigger::Pick)),
            Search => e.play_cmd(Cmd::Event(Trigger::Search)),
            Look => e.play_cmd(Cmd::Event(Trigger::Look)),
        }
        e.playing.as_mut().unwrap().adventure.panel = None;
        e.process_events();
        self.last[seat] = input.sequence;
        self.revision = self.revision.checked_add(1).ok_or("Revision exhausted")?;
        Ok(())
    }
    fn save(&self, e: &Editor) -> Result<Vec<u8>, String> {
        serde_json::to_vec(&(self, e.save_view()?)).map_err(|err| err.to_string())
    }
    fn restore(e: &mut Editor, data: &[u8]) -> Result<Self, String> {
        let (room, save): (Self, super::checkpoint::Save) =
            serde_json::from_slice(data).map_err(|err| err.to_string())?;
        if room.current >= 2
            || !save.project.maps.get(room.other.map).is_some_and(|m| {
                m.has_level(room.other.camera.level)
                    && m.layer(room.other.camera.level)
                        .contains_key(&room.other.camera.point())
            })
        {
            return Err("Invalid room".into());
        }
        e.restore_save(save)?;
        Ok(room)
    }
}
struct Host<'a> {
    editor: &'a mut Editor,
    room: Room,
    path: &'a Path,
}
impl<'a> Host<'a> {
    fn open(e: &'a mut Editor, path: &'a Path) -> Result<Self, String> {
        if e.playing.is_some() {
            return Err("Stop Play before hosting".into());
        }
        let mut room = Room::new(e);
        match std::fs::read(path) {
            Ok(data) => room = Room::restore(e, &data)?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.to_string()),
        }
        Ok(Self {
            editor: e,
            path,
            room,
        })
    }
    fn handle(&mut self, seat: usize, line: &str) -> Result<Value, String> {
        if line.trim() == "view" {
            return Ok(self.room.view(self.editor, seat));
        }
        let input: Input = serde_json::from_str(line).map_err(|_| "Invalid action")?;
        if self.room.last[seat].checked_add(1) != Some(input.sequence) {
            return Err("Out of order".into());
        }
        let backup = self.room.save(self.editor)?;
        let result = self.room.command(self.editor, seat, input).and_then(|_| {
            let data = self.room.save(self.editor)?;
            super::checkpoint::write_snapshot(self.path, &data)
        });
        if let Err(err) = result {
            self.room = Room::restore(self.editor, &backup)?;
            self.editor.notice = None;
            return Err(err);
        }
        Ok(self.room.view(self.editor, seat))
    }
    fn respond(&mut self, seat: usize, mut socket: TcpStream) -> std::io::Result<()> {
        socket.set_read_timeout(Some(Duration::from_secs(2)))?;
        socket.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut line = String::new();
        BufReader::new((&socket).take(1025)).read_line(&mut line)?;
        if !line.ends_with('\n') || line.len() > 1024 {
            return Ok(());
        }
        let result = self
            .handle(seat, &line)
            .unwrap_or_else(|err| json!({"error":err,"sequence":self.room.last[seat]}));
        writeln!(socket, "{result}")
    }
}
impl Editor {
    /// Local development only. One newline-terminated JSON action per connection.
    pub fn host_local(&mut self, path: &Path, ports: [u16; 2]) -> Result<(), String> {
        let mut listeners = Vec::new();
        for port in ports {
            let l = TcpListener::bind(("127.0.0.1", port)).map_err(|err| err.to_string())?;
            l.set_nonblocking(true).map_err(|err| err.to_string())?;
            listeners.push(l);
        }
        let mut host = Host::open(self, path)?;
        loop {
            for (seat, listener) in listeners.iter().enumerate() {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = host.respond(seat, stream);
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(err) => return Err(err.to_string()),
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn other_seat_sees_worn_items_without_private_inventory() {
        let mut e = Editor::crypt_fixture();
        let room = Room::new(&mut e);
        let player = &mut e.playing.as_mut().unwrap().player;
        player.inventory.insert(3, 1);
        e.state.project.rules.use_item(3, player).unwrap();
        let v = room.view(&e, 1);
        assert_eq!(v["companion_equipped"]["off_hand"], 3);
        let r = &e.state.project.rules;
        let hero = &r.actors[&r.player].profile;
        assert!(hero.humanoid);
        assert_eq!(v["companion_appearance"], json!(hero.appearance));
        assert_eq!(v["appearance"], json!(hero.appearance));
        assert!(v["companion_appearance"].get("inventory").is_none());
        assert!(v["companion_appearance"].get("presets").is_none());
        assert!(v["companion_equipped"].get("inventory").is_none());
        assert!(room.view(&e, 0)["companion_equipped"]["off_hand"].is_null());
    }
    #[test]
    fn only_the_customer_receives_the_merchant_portrait() {
        let mut e = Editor::new();
        e.switch_map(4);
        e.camera = Arrival {
            level: 0,
            point: [1, -1],
            facing: 0,
        }
        .camera();
        let room = Room::new(&mut e);
        e.key("f");
        for _ in 0..2 {
            let v = room.view(&e, 0);
            assert_eq!(v["speaker"]["actor"], 3);
            assert_eq!(v["speaker"]["appearance"], json!(creator::BUILTINS[7].1));
            assert!(v["speaker"].get("inventory").is_none());
            assert!(room.view(&e, 1)["speaker"].is_null());
            e.key("y");
        }
        assert!(room.view(&e, 0)["speaker"].is_null());
    }
    #[test]
    fn both_seats_see_one_door_across_the_opening() {
        let mut e = Editor::crypt_fixture();
        let room = Room::new(&mut e);
        e.camera.x = -1.;
        e.camera.y = -3.;
        e.interact();
        for seat in 0..=1 {
            let view = room.view(&e, seat);
            let span: Vec<_> = view["nearby"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|c| c["opening"] == json!([0, -4]))
                .collect();
            assert_eq!(span.len(), 3);
            assert!(span.iter().all(|c| c["open"] == true));
            assert_eq!(span.iter().filter(|c| !c["object"].is_null()).count(), 1);
        }
    }

    #[test]
    fn reconnect_and_failed_save_never_repeat_a_claim() {
        let mut e = Editor::crypt_fixture();
        e.camera = Arrival {
            level: 0,
            point: [2, -1],
            facing: 0,
        }
        .camera();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snapshot");
        let mut host = Host::open(&mut e, &path).unwrap();
        let first = r#"{"sequence":1,"action":"Interact"}"#;
        assert!(
            host.handle(0, r#"{"sequence":1,"action":"Interact","target":2}"#)
                .is_err()
        );
        host.path = dir.path();
        assert!(host.handle(0, first).is_err());
        assert_eq!(host.room.last, [0, 0]);
        assert!(
            host.editor
                .playing
                .as_ref()
                .unwrap()
                .fixtures
                .claimed
                .is_empty()
        );
        host.path = &path;
        let one = host.handle(0, first).unwrap();
        assert_eq!(one["player"]["inventory"]["1"], 1);
        let two = host.handle(1, first).unwrap();
        assert_eq!(two["player"]["inventory"], json!({}));
        assert!(
            two["nearby"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["claimed"] == true)
        );
        let mut e = Editor::crypt_fixture();
        let mut host = Host::open(&mut e, &path).unwrap();
        assert!(host.handle(0, first).is_err());
        assert!(
            host.handle(1, r#"{"sequence":3,"action":"Interact"}"#)
                .is_err()
        );
        let again = host
            .handle(0, r#"{"sequence":2,"action":"Interact"}"#)
            .unwrap();
        assert_eq!(again["player"]["inventory"]["1"], 1);
        assert_eq!(host.room.revision, 3);
    }
    #[test]
    #[ignore = "Requires loopback sockets"]
    fn two_loopback_connections_have_separate_seats() {
        let mut e = Editor::crypt_fixture();
        e.camera = Arrival {
            level: 0,
            point: [2, -1],
            facing: 0,
        }
        .camera();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("snapshot");
        let mut host = Host::open(&mut e, &path).unwrap();
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        for seat in 0..2 {
            let mut client = TcpStream::connect(l.local_addr().unwrap()).unwrap();
            writeln!(client, "{}", json!({"sequence":1,"action":"Interact"})).unwrap();
            let (conn, _) = l.accept().unwrap();
            host.respond(seat, conn).unwrap();
            let response: Value = serde_json::from_reader(client).unwrap();
            assert_eq!(response["sequence"], 1);
            assert_eq!(response["player"]["inventory"]["1"] == 1, seat == 0);
        }
    }
}
