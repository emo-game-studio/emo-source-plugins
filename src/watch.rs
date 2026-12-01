use super::*;
use emo_source::Player;
use serde::Deserialize;
use std::collections::HashMap;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixDatagram};
use std::time::{Duration, Instant};

#[derive(Deserialize, Default)]
#[serde(default)]
struct Snapshot {
    round: i64,
    tick: i64,
    fuse_tick: i64,
    task: String,
    error: String,
    c4: Option<[f64; 3]>,
    bots: Vec<Bot>,
    applied: Option<bool>,
}
#[derive(Deserialize)]
struct Bot {
    entity: i64,
    life: i64,
    team: String,
    task: String,
    alive: bool,
    position: [f64; 3],
}
fn request(sock: &UnixDatagram, event: Value) -> Result<Snapshot> {
    sock.send(&serde_json::to_vec(&event)?)?;
    let mut buf = [0; 16384];
    let n = sock.recv(&mut buf)?;
    let s: Snapshot = serde_json::from_slice(&buf[..n])?;
    if !s.error.is_empty() {
        return Err(s.error.into());
    }
    Ok(s)
}
#[derive(Default)]
struct Bridge {
    previous: HashMap<i64, (i64, bool)>,
    seq: i64,
    tick: i64,
    round: i64,
    phase: String,
}
impl Bridge {
    fn update(&mut self, g: &mut Engine, s: Snapshot) -> Result<Vec<emo_source::Action>> {
        let reset = self.seq == 0 || s.tick < self.tick || s.round < self.round;
        let mut e = Event {
            time: s.tick as f64 * 0.015,
            map: "de_dust2".into(),
            round: s.round,
            position: s.c4.unwrap_or_default(),
            seconds: (s.fuse_tick - s.tick) as f64 * 0.015,
            players: s
                .bots
                .into_iter()
                .map(|p| Player {
                    id: p.entity,
                    life: p.life,
                    bot: true,
                    team: p.team,
                    task: p.task,
                    alive: p.alive,
                    position: p.position,
                    ..Player::default()
                })
                .collect(),
            ..Event::default()
        };
        let mut events = Vec::new();
        if reset {
            events.push(("map_start", 0));
            self.round = 0;
            self.previous.clear();
            self.phase.clear();
        }
        if s.round != self.round {
            events.push(("round_start", 0));
            self.phase.clear()
        }
        if s.task != self.phase {
            match s.task.as_str() {
                "bomb_planted" => events.push(("bomb_planted", 0)),
                "round_over" => events.push(("round_end", 0)),
                _ => {}
            }
        }
        for p in &e.players {
            if self.round != s.round || self.previous.get(&p.id) != Some(&(p.life, p.alive)) {
                events.push((
                    if p.alive {
                        "player_spawn"
                    } else {
                        "player_death"
                    },
                    p.id,
                ));
            }
        }
        events.push(("tick", 0));
        let mut actions = Vec::new();
        for (kind, id) in events {
            self.seq += 1;
            e.seq = self.seq;
            e.kind = kind.into();
            e.actor = id;
            actions.extend(g.handle(&e)?);
        }
        self.previous = e
            .players
            .iter()
            .map(|p| (p.id, (p.life, p.alive)))
            .collect();
        self.round = s.round;
        self.tick = s.tick;
        self.phase = s.task;
        Ok(actions)
    }
}
pub fn run(g: &mut Engine) -> Result<()> {
    let local = SocketAddr::from_abstract_name(format!("emo-source-{}", std::process::id()))?;
    let sock = UnixDatagram::bind_addr(&local)?;
    sock.connect_addr(&SocketAddr::from_abstract_name(b"css-arm64-bot-events")?)?;
    sock.set_read_timeout(Some(Duration::from_secs(2)))?;
    sock.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut b = Bridge::default();
    let mut output = io::stdout().lock();
    loop {
        let started = Instant::now();
        let s = request(&sock, json!({"event":"status"}))?;
        let round = s.round;
        for a in b.update(g, s)? {
            match a.kind {
                "respawn" => {
                    let ack = request(
                        &sock,
                        json!({"event":"respawn","round":round,"expected_life":a.life,"entity":a.player}),
                    )?;
                    writeln!(output, "{}", json!({"action":a,"applied":ack.applied}))?;
                }
                "observation" | "c4_hud" => writeln!(output, "{}", serde_json::to_string(&a)?)?,
                _ => {}
            }
        }
        output.flush()?;
        std::thread::sleep(Duration::from_millis(100).saturating_sub(started.elapsed()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(round: i64, tick: i64, life: i64, alive: bool) -> Snapshot {
        serde_json::from_value(json!({"round":round,"tick":tick,"task":"search","bots":[
          {"entity":2,"life":life,"alive":alive,"team":"T","task":"search","position":[0,0,0]}]}))
        .unwrap()
    }

    #[test]
    fn restarted_host_drops_stale_respawn_timer() {
        let mut g = Engine::new(Config::default()).unwrap();
        let mut b = Bridge::default();
        b.update(&mut g, snapshot(3, 200, 7, false)).unwrap();
        let actions = b.update(&mut g, snapshot(3, 605, 7, false)).unwrap();
        assert!(
            actions
                .iter()
                .any(|a| a.kind == "respawn" && a.player == 2 && a.life == 7)
        );
        let actions = b.update(&mut g, snapshot(1, 1, 1, true)).unwrap();
        assert!(!actions.iter().any(|a| a.kind == "respawn"));
    }
}
