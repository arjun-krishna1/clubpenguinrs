//! Room presence and relaying. Pure logic over channels, so it is unit-tested
//! without sockets. The hub never trusts the client beyond what `net::Up::parse`
//! already validated, and it never sees coins or ownership at all.
use crate::net::{Down, Up};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError};
use std::sync::Arc;
use std::time::Instant;

/// Lines queued for one connection before it is considered stuck and kicked.
pub const QUEUE: usize = 512;

pub struct Player {
    tx: SyncSender<String>,
    /// Set when the outgoing queue overflowed; the connection thread then closes.
    pub kicked: Arc<AtomicBool>,
    joined: bool,
    name: String,
    color: u8,
    hat: u8,
    room: u8,
    /// Where the penguin is heading (newcomers see it there).
    x: i32,
    y: i32,
}

#[derive(Default)]
pub struct Hub {
    players: HashMap<u32, Player>,
    next_id: u32,
}

impl Hub {
    pub fn len(&self) -> usize { self.players.len() }

    fn online(&self) -> u32 { self.players.values().filter(|p| p.joined).count() as u32 }

    /// Registers a fresh connection and greets it with its id.
    pub fn connect(&mut self, tx: SyncSender<String>) -> (u32, Arc<AtomicBool>) {
        self.next_id = self.next_id.wrapping_add(1).max(1);
        while self.players.contains_key(&self.next_id) { self.next_id = self.next_id.wrapping_add(1).max(1); }
        let id = self.next_id;
        let kicked = Arc::new(AtomicBool::new(false));
        let p = Player { tx, kicked: kicked.clone(), joined: false, name: String::new(), color: 0, hat: 0, room: 0, x: 0, y: 0 };
        self.players.insert(id, p);
        self.to(id, &Down::Welcome(id));
        (id, kicked)
    }

    pub fn disconnect(&mut self, id: u32) {
        let Some(p) = self.players.remove(&id) else { return };
        if p.joined {
            self.room_cast(p.room, id, &Down::Gone(id));
            self.cast_online();
        }
    }

    pub fn name(&self, id: u32) -> Option<&str> { self.players.get(&id).filter(|p| p.joined).map(|p| p.name.as_str()) }

    fn to(&self, id: u32, m: &Down) {
        if let Some(p) = self.players.get(&id) { push(p, m.to_line()); }
    }

    /// Sends to everyone in `room` except `skip`.
    fn room_cast(&self, room: u8, skip: u32, m: &Down) {
        let line = m.to_line();
        for (&pid, p) in &self.players {
            if pid != skip && p.joined && p.room == room { push(p, line.clone()); }
        }
    }

    fn cast_online(&self) {
        let line = Down::Online(self.online()).to_line();
        for p in self.players.values().filter(|p| p.joined) { push(p, line.clone()); }
    }

    fn here(&self, id: u32) -> Option<Down> {
        let p = self.players.get(&id)?;
        Some(Down::Here { id, name: p.name.clone(), color: p.color, hat: p.hat, x: p.x, y: p.y })
    }

    /// Puts `id` into its current room: snapshot to them, arrival to the others.
    fn arrive(&self, id: u32) {
        let Some(p) = self.players.get(&id) else { return };
        let room = p.room;
        self.to(id, &Down::Enter(room));
        for (&oid, o) in &self.players {
            if oid != id && o.joined && o.room == room {
                if let Some(h) = self.here(oid) { push(p, h.to_line()); }
            }
        }
        if let Some(h) = self.here(id) { self.room_cast(room, id, &h); }
    }

    /// Applies one already-validated client message.
    pub fn handle(&mut self, id: u32, m: Up) {
        let Some(p) = self.players.get_mut(&id) else { return };
        if !p.joined {
            if let Up::Join { name, color, hat, room, x, y } = m {
                *p = Player { tx: p.tx.clone(), kicked: p.kicked.clone(), joined: true, name, color, hat, room, x, y };
                self.cast_online();
                self.arrive(id);
            }
            return;
        }
        let room = p.room;
        match m {
            Up::Join { .. } | Up::Ping => {}
            Up::Move(x, y) => {
                (p.x, p.y) = (x, y);
                self.room_cast(room, id, &Down::Move(id, x, y));
            }
            Up::Chat(s) => self.room_cast(room, id, &Down::Chat(id, s)),
            Up::Emote(e) => self.room_cast(room, id, &Down::Emote(id, e)),
            Up::Anim(a) => self.room_cast(room, id, &Down::Anim(id, a)),
            Up::Snow(x, y) => self.room_cast(room, id, &Down::Snow(id, x, y)),
            Up::Look(c, h) => {
                (p.color, p.hat) = (c, h);
                self.room_cast(room, id, &Down::Look(id, c, h));
            }
            Up::Room(r, x, y) => {
                (p.room, p.x, p.y) = (r, x, y);
                self.room_cast(room, id, &Down::Gone(id));
                self.arrive(id);
            }
        }
    }
}

fn push(p: &Player, line: String) {
    if let Err(TrySendError::Full(_)) = p.tx.try_send(line) {
        p.kicked.store(true, Ordering::Relaxed);
    }
}

/// Token bucket: `rate` tokens per second, holding at most `burst`.
pub struct Bucket { tokens: f32, rate: f32, burst: f32, last: Instant }

impl Bucket {
    pub fn new(rate: f32, burst: f32, now: Instant) -> Self { Bucket { tokens: burst, rate, burst, last: now } }
    pub fn take(&mut self, now: Instant) -> bool {
        let dt = now.saturating_duration_since(self.last).as_secs_f32();
        self.last = now;
        self.tokens = (self.tokens + dt * self.rate).min(self.burst);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{sync_channel, Receiver};
    use std::time::Duration;

    fn drain(rx: &Receiver<String>) -> Vec<String> { rx.try_iter().collect() }

    fn join(hub: &mut Hub, name: &str, room: u8) -> (u32, Receiver<String>) {
        let (tx, rx) = sync_channel(QUEUE);
        let (id, _) = hub.connect(tx);
        hub.handle(id, Up::Join { name: name.into(), color: 1, hat: 2, room, x: 100, y: 400 });
        (id, rx)
    }

    #[test]
    fn join_snapshot_and_relay() {
        let mut hub = Hub::default();
        let (a, ra) = join(&mut hub, "Ann", 0);
        assert_eq!(drain(&ra), vec![format!("W|{a}"), "O|1".into(), "I|0".into()]);
        let (b, rb) = join(&mut hub, "Bo", 0);
        assert_eq!(drain(&rb), vec![format!("W|{b}"), "O|2".into(), "I|0".into(), format!("N|{a}|Ann|1|2|100|400")]);
        assert_eq!(drain(&ra), vec!["O|2".to_string(), format!("N|{b}|Bo|1|2|100|400")]);

        hub.handle(b, Up::Chat("hi".into()));
        hub.handle(b, Up::Move(5, 6));
        assert_eq!(drain(&ra), vec![format!("C|{b}|hi"), format!("M|{b}|5|6")]);
        assert!(drain(&rb).is_empty(), "no echo to the sender");

        // a third penguin in another room hears nothing from room 0
        let (_c, rc) = join(&mut hub, "Cy", 2);
        drain(&ra);
        drain(&rb);
        drain(&rc);
        hub.handle(a, Up::Emote(1));
        assert!(drain(&rc).is_empty());
        assert_eq!(drain(&rb), vec![format!("E|{a}|1")]);
    }

    #[test]
    fn room_change_and_leave() {
        let mut hub = Hub::default();
        let (a, ra) = join(&mut hub, "Ann", 0);
        let (b, rb) = join(&mut hub, "Bo", 1);
        drain(&ra);
        drain(&rb);
        hub.handle(a, Up::Room(1, 300, 450));
        assert_eq!(drain(&ra), vec!["I|1".to_string(), format!("N|{b}|Bo|1|2|100|400")]);
        assert_eq!(drain(&rb), vec![format!("N|{a}|Ann|1|2|300|450")]);
        hub.disconnect(a);
        assert_eq!(drain(&rb), vec![format!("X|{a}"), "O|1".into()]);
        assert_eq!(hub.len(), 1);
    }

    #[test]
    fn messages_before_join_are_ignored() {
        let mut hub = Hub::default();
        let (a, ra) = join(&mut hub, "Ann", 0);
        let (tx, rx) = sync_channel(QUEUE);
        let (b, _) = hub.connect(tx);
        drain(&ra);
        hub.handle(b, Up::Chat("sneaky".into()));
        assert!(drain(&ra).is_empty());
        assert_eq!(drain(&rx), vec![format!("W|{b}")]);
        hub.handle(a, Up::Join { name: "Again".into(), color: 0, hat: 0, room: 3, x: 0, y: 0 });
        assert_eq!(hub.name(a), Some("Ann"), "a second join is ignored");
    }

    #[test]
    fn stuck_client_is_kicked() {
        let mut hub = Hub::default();
        let (tx, _rx) = sync_channel(2);
        let (a, kicked) = hub.connect(tx);
        hub.handle(a, Up::Join { name: "Slow".into(), color: 0, hat: 0, room: 0, x: 0, y: 0 });
        assert!(kicked.load(Ordering::Relaxed));
    }

    #[test]
    fn bucket_limits() {
        let t0 = Instant::now();
        let mut b = Bucket::new(1.0, 3.0, t0);
        assert!(b.take(t0) && b.take(t0) && b.take(t0));
        assert!(!b.take(t0));
        assert!(b.take(t0 + Duration::from_millis(1100)));
        assert!(!b.take(t0 + Duration::from_millis(1200)));
    }
}
