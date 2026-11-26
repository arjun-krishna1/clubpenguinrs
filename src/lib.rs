//! Waddle Cove — a tiny penguin hangout written in Rust, compiled to WebAssembly.
//! The JS host only forwards input and exposes canvas drawing calls (see gfx.rs).
mod gfx;
mod minigames;
mod net;
mod penguin;
mod rooms;

use core::cell::RefCell;
use gfx::*;
use minigames::{Input, Look, Minigame};
use penguin::{draw_body, draw_emote, Anim, Penguin, COLORS, HATS};
use rooms::Act;

pub const W: f32 = 960.0;
pub const H: f32 = 600.0;
const BAR_Y: f32 = 544.0;

/// Small xorshift PRNG (no std rand in a dependency-free wasm build).
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Rng(seed | 1) }
    pub fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 24) as u32
    }
    /// Uniform in [0, 1).
    pub fn f(&mut self) -> f32 { (self.next_u32() & 0xff_ffff) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn pick(&mut self, n: usize) -> usize { (self.next_u32() as usize) % n.max(1) }
}

enum Mode { Title, World, Game(Box<dyn Minigame>) }

#[derive(PartialEq)]
enum Overlay { None, Wardrobe, Map }

struct Ball { x0: f32, y0: f32, x1: f32, y1: f32, t: f32 }

const BTNS: [(&str, f32, f32); 7] = [
    ("Wave", 12.0, 84.0), ("Dance", 104.0, 84.0), ("Snowball", 196.0, 112.0), ("", 316.0, 46.0),
    ("", 370.0, 46.0), ("Wardrobe", 722.0, 118.0), ("Map", 848.0, 100.0),
];
const PANEL: (f32, f32, f32, f32) = (170.0, 60.0, 620.0, 440.0);
const CLOSE: (f32, f32, f32, f32) = (742.0, 70.0, 36.0, 36.0);
const PLAY: (f32, f32, f32, f32) = (400.0, 484.0, 160.0, 48.0);

fn swatch(i: usize) -> (f32, f32) { (446.0 + (i % 5) as f32 * 64.0, 156.0 + (i / 5) as f32 * 62.0) }
fn title_swatch(i: usize) -> (f32, f32) { (255.0 + i as f32 * 50.0, 446.0) }
fn hat_card(i: usize) -> (f32, f32, f32, f32) { (424.0 + i as f32 * 70.0, 290.0, 64.0, 150.0) }
fn map_btn(i: usize) -> (f32, f32, f32, f32) { (205.0 + (i % 2) as f32 * 285.0, 140.0 + (i / 2) as f32 * 82.0, 265.0, 62.0) }

struct Game {
    mode: Mode,
    overlay: Overlay,
    rng: Rng,
    t: f32,
    me: Penguin,
    color_idx: usize,
    room: usize,
    npcs: Vec<Penguin>,
    pending: Act,
    coins: u32,
    owned: u32,
    mouse: (f32, f32),
    mouse_moved: bool,
    click: Option<(f32, f32)>,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    armed: bool,
    balls: Vec<Ball>,
    splats: Vec<(f32, f32, f32)>,
    reply: Option<(f32, String)>,
    toast: (String, f32),
    // multiplayer (net.rs); stays empty / false when there is no server
    online: bool,
    joined: bool,
    synced: bool,
    players: u32,
    remotes: Vec<(u32, Penguin)>,
}

impl Game {
    fn new() -> Self {
        let mut rng = Rng::new(now() as u64 ^ 0x9e37_79b9_7f4a_7c15);
        let mut name = format!("Penguin{}", 100 + rng.pick(900));
        let (mut color_idx, mut hat, mut coins, mut owned) = (0usize, 0u8, 0u32, 1u32);
        let saved = storage_get();
        let parts: Vec<&str> = saved.split('|').collect();
        if parts.len() == 5 && !parts[0].is_empty() {
            name = parts[0].to_string();
            color_idx = parts[1].parse().unwrap_or(0) % COLORS.len();
            hat = parts[2].parse().unwrap_or(0);
            coins = parts[3].parse().unwrap_or(0);
            owned = parts[4].parse::<u32>().unwrap_or(1) | 1;
            if hat as usize >= HATS.len() || owned & (1 << hat) == 0 { hat = 0; }
        }
        Game {
            mode: Mode::Title, overlay: Overlay::None, rng, t: 0.0,
            me: Penguin::new(&name, 480.0, 440.0, COLORS[color_idx], hat),
            color_idx, room: rooms::PLAZA, npcs: Vec::new(), pending: Act::None, coins, owned,
            mouse: (0.0, 0.0), mouse_moved: false, click: None, left: false, right: false, up: false, down: false,
            armed: false, balls: Vec::new(), splats: Vec::new(), reply: None, toast: (String::new(), 0.0),
            online: false, joined: false, synced: false, players: 0, remotes: Vec::new(),
        }
    }

    fn save(&self) {
        storage_set(&format!("{}|{}|{}|{}|{}", self.me.name, self.color_idx, self.me.hat, self.coins, self.owned));
    }

    fn toast(&mut self, s: &str) { self.toast = (s.to_string(), 2.6); }

    fn enter_room(&mut self, room: usize, x: f32, y: f32) {
        self.room = room;
        self.me.place(x, y);
        self.pending = Act::None;
        self.armed = false;
        self.balls.clear();
        self.splats.clear();
        self.reply = None;
        let b = rooms::bounds(room);
        self.npcs.clear();
        // when real penguins can be around, keep only a couple of residents for flavour
        let residents = if self.online { 2 } else { usize::MAX };
        for &(name, ci, hat) in rooms::residents(room).iter().take(residents) {
            let mut n = Penguin::new(name, self.rng.range(b.0 + 40.0, b.2 - 40.0), self.rng.range(b.1, b.3), COLORS[ci % COLORS.len()], hat);
            n.think = self.rng.range(0.5, 4.0);
            n.talk = self.rng.range(2.0, 12.0);
            self.npcs.push(n);
        }
        if self.joined {
            net::send(&net::Up::Room(room as u8, x as i32, y as i32));
            self.synced = false;
            self.remotes.clear();
        }
    }

    fn do_act(&mut self, act: Act) {
        match act {
            Act::None => {}
            Act::Goto(room, x, y) => self.enter_room(room, x, y),
            Act::Wardrobe => self.overlay = Overlay::Wardrobe,
            Act::Play(id) => {
                if let Some(g) = minigames::create(id) {
                    self.mode = Mode::Game(g);
                    self.mouse_moved = false;
                    self.click = None;
                } else {
                    self.toast("Coming soon!");
                }
            }
        }
    }

    // ------------------------------------------------------------ update

    fn update(&mut self, dt: f32) {
        self.t += dt;
        self.toast.1 = (self.toast.1 - dt).max(0.0);
        match &mut self.mode {
            Mode::Title => {
                if self.me.anim == Anim::Idle && (self.t % 4.0) < dt { self.me.play(Anim::Wave); }
                self.me.update(dt);
            }
            Mode::World => self.update_world(dt),
            Mode::Game(g) => {
                let dir = (self.right as i32 - self.left as i32) as f32;
                let dir_y = (self.down as i32 - self.up as i32) as f32;
                let inp = Input { dir, dir_y, mouse: self.mouse, mouse_moved: self.mouse_moved, click: self.click.take() };
                g.update(dt, &mut self.rng, &inp);
            }
        }
        self.mouse_moved = false;
    }

    fn update_world(&mut self, dt: f32) {
        if self.me.update(dt) {
            let act = core::mem::replace(&mut self.pending, Act::None);
            self.do_act(act);
        }
        let b = rooms::bounds(self.room);
        for n in self.npcs.iter_mut() {
            n.update(dt);
            n.think -= dt;
            if n.think <= 0.0 {
                n.think = self.rng.range(2.5, 7.0);
                n.go(self.rng.range(b.0, b.2), self.rng.range(b.1, b.3));
            }
            n.talk -= dt;
            if n.talk <= 0.0 {
                n.talk = self.rng.range(7.0, 18.0);
                let r = self.rng.f();
                if r < 0.15 {
                    n.play(Anim::Wave);
                } else if r < 0.25 {
                    n.play(Anim::Dance);
                } else if r < 0.38 {
                    n.emote(1 + self.rng.pick(2) as u8);
                } else if r < 0.7 {
                    n.say(rooms::SMALL_TALK[self.rng.pick(rooms::SMALL_TALK.len())]);
                } else {
                    let lines = rooms::room_talk(self.room);
                    n.say(lines[self.rng.pick(lines.len())]);
                }
            }
        }
        if let Some((t, line)) = &mut self.reply {
            *t -= dt;
            if *t <= 0.0 {
                let (mx, my) = (self.me.x, self.me.y);
                let d2 = |n: &Penguin| (n.x - mx).powi(2) + (n.y - my).powi(2);
                if let Some(n) = self.npcs.iter_mut().min_by(|a, b| d2(a).partial_cmp(&d2(b)).unwrap_or(core::cmp::Ordering::Equal)) {
                    n.say(line);
                    n.talk = n.talk.max(5.0);
                }
                self.reply = None;
            }
        }
        for (_, r) in self.remotes.iter_mut() { r.update(dt); }
        let mut i = 0;
        while i < self.balls.len() {
            self.balls[i].t += dt / 0.55;
            if self.balls[i].t >= 1.0 {
                let ball = self.balls.swap_remove(i);
                self.splats.push((ball.x1, ball.y1, 1.0));
                for n in self.npcs.iter_mut() {
                    if (n.x - ball.x1).abs() < 34.0 && ball.y1 > n.y - 90.0 && ball.y1 < n.y + 14.0 {
                        n.say(["Hey!", "Brrr! Got me!", "Snowball fight!", "Oh, it's on!"][self.rng.pick(4)]);
                    }
                }
            } else {
                i += 1;
            }
        }
        for s in self.splats.iter_mut() { s.2 -= dt * 1.4; }
        self.splats.retain(|s| s.2 > 0.0);
    }

    // ------------------------------------------------------------- input

    fn pointer_down(&mut self, x: f32, y: f32) {
        let p = (x, y);
        match &self.mode {
            Mode::Title => {
                for i in 0..COLORS.len() {
                    let (sx, sy) = title_swatch(i);
                    if (x - sx).abs() < 22.0 && (y - sy).abs() < 22.0 { self.set_color(i); }
                }
                if inside(p, PLAY) { self.start(); }
            }
            Mode::World => self.click_world(p),
            Mode::Game(g) => {
                if g.done() || inside(p, minigames::QUIT) {
                    let earned = g.coins();
                    self.coins += earned;
                    self.mode = Mode::World;
                    self.save();
                    if earned > 0 { self.toast(&format!("+{} coins!", earned)); }
                } else {
                    self.click = Some(p);
                }
            }
        }
    }

    fn start(&mut self) {
        self.mode = Mode::World;
        let (x, y) = rooms::SPAWN[rooms::PLAZA];
        self.enter_room(rooms::PLAZA, x, y);
        self.net_join();
        self.save();
        self.toast("Click anywhere to waddle. Explore the doors and signs!");
    }

    fn set_color(&mut self, i: usize) {
        self.color_idx = i;
        self.me.color = COLORS[i];
        self.save();
        self.net_look();
    }

    fn click_world(&mut self, p: (f32, f32)) {
        if self.overlay != Overlay::None {
            self.click_overlay(p);
            return;
        }
        if p.1 >= BAR_Y {
            for (i, b) in BTNS.iter().enumerate() {
                if inside(p, (b.1, BAR_Y + 8.0, b.2, 44.0)) {
                    match i {
                        0 => { self.me.play(Anim::Wave); self.net_anim(1); }
                        1 => { self.me.play(Anim::Dance); self.net_anim(2); }
                        2 => self.armed = !self.armed,
                        3 => { self.me.emote(1); self.net(net::Up::Emote(1)); }
                        4 => { self.me.emote(2); self.net(net::Up::Emote(2)); }
                        5 => self.overlay = Overlay::Wardrobe,
                        _ => self.overlay = Overlay::Map,
                    }
                    if i != 2 { self.armed = false; }
                    self.pending = Act::None;
                }
            }
            return;
        }
        if self.armed {
            self.armed = false;
            if (p.0 - self.me.x).abs() > 1.0 { self.me.facing = (p.0 - self.me.x).signum(); }
            self.me.play(Anim::Wave);
            self.balls.push(Ball { x0: self.me.x + self.me.facing * 28.0, y0: self.me.y - 60.0, x1: p.0, y1: p.1, t: 0.0 });
            self.net(net::Up::Move(self.me.x as i32, self.me.y as i32));
            self.net(net::Up::Snow(p.0 as i32, p.1 as i32));
            return;
        }
        for h in rooms::hotspots(self.room) {
            if inside(p, h.rect) {
                let close = (self.me.x - h.walk.0).abs() < 1.0 && (self.me.y - h.walk.1).abs() < 1.0;
                if close {
                    self.do_act(h.act);
                } else {
                    self.me.go(h.walk.0, h.walk.1);
                    self.net(net::Up::Move(h.walk.0 as i32, h.walk.1 as i32));
                    self.pending = h.act;
                }
                return;
            }
        }
        let b = rooms::bounds(self.room);
        self.me.go(p.0.clamp(b.0, b.2), p.1.clamp(b.1, b.3));
        self.net(net::Up::Move(self.me.tx as i32, self.me.ty as i32));
        self.pending = Act::None;
    }

    fn click_overlay(&mut self, p: (f32, f32)) {
        if inside(p, CLOSE) || !inside(p, PANEL) {
            self.overlay = Overlay::None;
            return;
        }
        if self.overlay == Overlay::Wardrobe {
            for i in 0..COLORS.len() {
                let (sx, sy) = swatch(i);
                if (p.0 - sx).abs() < 24.0 && (p.1 - sy).abs() < 24.0 { self.set_color(i); }
            }
            for (i, hat) in HATS.iter().enumerate() {
                if !inside(p, hat_card(i)) { continue; }
                if self.owned & (1 << i) != 0 {
                    self.me.hat = i as u8;
                } else if self.coins >= hat.1 {
                    self.coins -= hat.1;
                    self.owned |= 1 << i;
                    self.me.hat = i as u8;
                    self.toast(&format!("You bought the {}!", hat.0));
                } else {
                    self.toast("Not enough coins - play a minigame!");
                }
                self.save();
                self.net_look();
            }
        } else {
            for i in 0..rooms::COUNT {
                if inside(p, map_btn(i)) {
                    let (x, y) = rooms::SPAWN[i];
                    self.enter_room(i, x, y);
                    self.overlay = Overlay::None;
                }
            }
        }
    }

    fn submit_text(&mut self, s: &str) {
        let s = s.trim().replace('|', "");
        if s.is_empty() { return; }
        match self.mode {
            Mode::Title => {
                self.me.name = s.chars().take(14).collect();
                self.save();
            }
            Mode::World => {
                let msg: String = s.chars().take(70).collect();
                self.me.say(&msg);
                self.net(net::Up::Chat(msg.clone()));
                let low = msg.to_lowercase();
                let has = |words: &[&str]| words.iter().any(|w| low.contains(w));
                let line = if has(&["hi", "hello", "hey", "sup"]) {
                    format!("Hi {}!", self.me.name)
                } else if has(&["coin", "money"]) {
                    "Play the minigames to earn coins!".to_string()
                } else if has(&["hat", "wear", "clothes"]) {
                    "The Hat Hut in the plaza has the best hats!".to_string()
                } else if has(&["fish"]) {
                    "Try Fish Fling down at the harbor!".to_string()
                } else if has(&["sled", "race", "ski"]) {
                    "Sled Dash is up at the Summit Slopes!".to_string()
                } else if low.ends_with('?') {
                    ["Good question!", "Hmm, no idea!", "Ask Mocha at the cafe!"][self.rng.pick(3)].to_string()
                } else {
                    ["Haha!", "Cool!", "Brrr, totally.", "Waddle on!", "So true."][self.rng.pick(5)].to_string()
                };
                if !self.npcs.is_empty() && self.remotes.is_empty() { self.reply = Some((1.1 + self.rng.f(), line)); }
            }
            Mode::Game(_) => {}
        }
    }

    // ------------------------------------------------------- multiplayer

    /// Sends a message if we are in the shared world.
    fn net(&self, m: net::Up) {
        if self.joined { net::send(&m); }
    }

    fn net_join(&mut self) {
        if !self.online || matches!(self.mode, Mode::Title) { return; }
        net::send(&net::Up::Join {
            name: self.me.name.clone(), color: self.color_idx as u8, hat: self.me.hat,
            room: self.room as u8, x: self.me.tx as i32, y: self.me.ty as i32,
        });
        self.joined = true;
        self.synced = false;
        self.remotes.clear();
    }

    fn net_look(&self) { self.net(net::Up::Look(self.color_idx as u8, self.me.hat)); }

    /// Animations stop the penguin, so tell the others where it stopped first.
    fn net_anim(&self, a: u8) {
        self.net(net::Up::Move(self.me.x as i32, self.me.y as i32));
        self.net(net::Up::Anim(a));
    }

    fn net_open(&mut self) {
        self.online = true;
        self.players = 0;
        self.net_join();
    }

    fn net_close(&mut self) {
        self.online = false;
        self.joined = false;
        self.synced = false;
        self.remotes.clear();
    }

    fn net_message(&mut self, line: &str) {
        use net::Down;
        let Some(m) = Down::parse(line) else { return };
        let b = rooms::bounds(self.room);
        let clamp = |x: i32, y: i32| ((x as f32).clamp(b.0, b.2), (y as f32).clamp(b.1, b.3));
        match m {
            Down::Welcome(_) => {}
            Down::Online(n) => self.players = n,
            Down::Enter(r) => {
                // the occupants that follow are in room `r`; ignore them unless that is where we are
                self.synced = r as usize == self.room;
                if self.synced { self.remotes.clear(); }
            }
            _ if !self.synced => {}
            Down::Here { id, name, color, hat, x, y } => {
                self.remotes.retain(|r| r.0 != id);
                let (x, y) = clamp(x, y);
                self.remotes.push((id, Penguin::new(&name, x, y, COLORS[color as usize % COLORS.len()], hat)));
            }
            Down::Gone(id) => self.remotes.retain(|r| r.0 != id),
            Down::Look(id, c, h) => {
                if let Some(p) = self.remote(id) {
                    p.color = COLORS[c as usize % COLORS.len()];
                    p.hat = h;
                }
            }
            Down::Move(id, x, y) => {
                let (x, y) = clamp(x, y);
                if let Some(p) = self.remote(id) { p.go(x, y); }
            }
            Down::Chat(id, s) => {
                if let Some(p) = self.remote(id) { p.say(&s); }
            }
            Down::Emote(id, e) => {
                if let Some(p) = self.remote(id) { p.emote(e); }
            }
            Down::Anim(id, a) => {
                if let Some(p) = self.remote(id) {
                    settle(p);
                    p.play(if a == 1 { Anim::Wave } else { Anim::Dance });
                }
            }
            Down::Snow(id, x, y) => {
                if let Some(p) = self.remote(id) {
                    settle(p);
                    let (x, y) = (x as f32, (y as f32).min(BAR_Y));
                    if (x - p.x).abs() > 1.0 { p.facing = (x - p.x).signum(); }
                    p.play(Anim::Wave);
                    let ball = Ball { x0: p.x + p.facing * 28.0, y0: p.y - 60.0, x1: x, y1: y, t: 0.0 };
                    self.balls.push(ball);
                }
            }
        }
    }

    fn remote(&mut self, id: u32) -> Option<&mut Penguin> {
        self.remotes.iter_mut().find(|r| r.0 == id).map(|r| &mut r.1)
    }

    /// Online / offline dot and player count, just right of the room name.
    fn draw_net_badge(&self) {
        let name_w = text_w(rooms::NAMES[self.room], 16.0, true) + 16.0 * 1.4;
        let (label, dot) = if self.online {
            (format!("{} online", self.players.max(1)), 0x4fd16b)
        } else {
            ("offline".to_string(), 0xa3b1c2)
        };
        let x = 480.0 + name_w / 2.0 + 8.0;
        let w = text_w(&label, 13.0, true) + 34.0;
        fill_a(0x16263a, 0.6);
        rrect(x, 15.0, w, 26.0, 13.0);
        fill(dot);
        stroke(0xffffff, 1.5);
        circ_s(x + 14.0, 28.0, 5.0);
        fill(0xffffff);
        text(&label, x + 25.0, 29.0, 13.0, L, true);
    }

    // -------------------------------------------------------------- draw

    fn draw(&self) {
        match &self.mode {
            Mode::Title => self.draw_title(),
            Mode::World => self.draw_world(),
            Mode::Game(g) => {
                g.draw(Look { color: self.me.color, hat: self.me.hat }, self.t);
                if g.done() {
                    fill_a(0x0b2540, 0.5);
                    rect(0.0, 0.0, W, H);
                    fill(0xffffff);
                    stroke(INK, 3.0);
                    rrect_s(280.0, 190.0, 400.0, 220.0, 24.0);
                    fill(0x1c5fc4);
                    text(g.title(), 480.0, 236.0, 30.0, C, true);
                    fill(INK);
                    text(&format!("You earned {} coins!", g.coins()), 480.0, 296.0, 24.0, C, true);
                    coin(480.0, 340.0, 14.0);
                    fill_a(INK, 0.6);
                    text("Click to waddle back", 480.0, 382.0, 15.0, C, false);
                }
            }
        }
        if self.toast.1 > 0.0 {
            alpha(self.toast.1.min(0.4) / 0.4);
            pill(&self.toast.0, 480.0, 510.0, 16.0, 0x16263a, 0xffffff, 0.85);
            alpha(1.0);
        }
    }

    fn draw_title(&self) {
        fill(0xbfe6ff);
        rect(0.0, 0.0, W, H);
        fill(0x9cc3e8);
        poly(&[(-20.0, 420.0), (200.0, 170.0), (420.0, 420.0)]);
        poly(&[(540.0, 420.0), (780.0, 150.0), (990.0, 420.0)]);
        fill(0xf2f8ff);
        ell(480.0, 620.0, 760.0, 280.0);
        rooms::snowfall(self.t);
        fill(0xffffff);
        text("Waddle Cove", 480.0, 82.0, 72.0, C, true);
        fill(0x1c5fc4);
        text("Waddle Cove", 480.0, 78.0, 72.0, C, true);
        fill(INK);
        text("A snowy little penguin hangout, written in Rust", 480.0, 134.0, 18.0, C, false);
        draw_body(480.0, 372.0, 1.7, self.me.color, self.me.hat, 1.0, 0.0, false, self.me.anim, self.me.anim_t);
        pill(&self.me.name, 480.0, 402.0, 16.0, 0xffffff, 0x1c5fc4, 0.9);
        for (i, c) in COLORS.iter().enumerate() {
            let (x, y) = title_swatch(i);
            fill(*c);
            stroke(if i == self.color_idx { 0xffffff } else { INK }, if i == self.color_idx { 5.0 } else { 2.0 });
            circ_s(x, y, 18.0);
        }
        button("Play", PLAY.0, PLAY.1, PLAY.2, PLAY.3, 0x3fae5a, inside(self.mouse, PLAY));
        fill_a(INK, 0.7);
        text("Pick a colour. Type a name in the box below and press Enter to change it.", 480.0, 566.0, 14.0, C, false);
    }

    fn draw_world(&self) {
        rooms::draw_bg(self.room, self.t);
        // depth-sort penguins and props by their feet
        let props = rooms::props(self.room);
        let mut order: Vec<(f32, usize)> = Vec::with_capacity(props.len() + self.npcs.len() + 1);
        order.push((self.me.y, 0));
        for (i, n) in self.npcs.iter().enumerate() { order.push((n.y, 1 + i)); }
        for (i, pr) in props.iter().enumerate() { order.push((pr.y, 1000 + i)); }
        for (i, r) in self.remotes.iter().enumerate() { order.push((r.1.y, 2000 + i)); }
        order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(core::cmp::Ordering::Equal));
        for (_, id) in order {
            match id {
                0 => self.me.draw(),
                i if i >= 2000 => self.remotes[i - 2000].1.draw(),
                i if i >= 1000 => rooms::draw_prop(&props[i - 1000]),
                i => self.npcs[i - 1].draw(),
            }
        }
        for s in &self.splats {
            fill_a(0xffffff, s.2);
            stroke_a(0xbcd6f2, s.2, 2.0);
            circ_s(s.0, s.1, 16.0 - s.2 * 6.0);
            for k in 0..6 {
                let a = k as f32 * 1.05;
                circ(s.0 + a.cos() * (26.0 - s.2 * 12.0), s.1 + a.sin() * (18.0 - s.2 * 8.0), 4.0);
            }
        }
        for b in &self.balls {
            let x = b.x0 + (b.x1 - b.x0) * b.t;
            let y = b.y0 + (b.y1 - b.y0) * b.t - (b.t * core::f32::consts::PI).sin() * 90.0;
            fill(0xffffff);
            stroke(0x9cc3e8, 2.0);
            circ_s(x, y, 8.0);
        }
        if rooms::outdoors(self.room) { rooms::snowfall(self.t); }
        let hover_ok = self.overlay == Overlay::None && self.mouse.1 < BAR_Y;
        for h in rooms::hotspots(self.room) {
            let hot = hover_ok && inside(self.mouse, h.rect);
            let x = (h.rect.0 + h.rect.2 / 2.0).clamp(64.0, W - 64.0);
            let y = h.rect.1 - 6.0 + if hot { 0.0 } else { (self.t * 2.5).sin() * 2.0 };
            pill(h.label, x, y, if hot { 15.0 } else { 13.0 }, if hot { 0xffd23f } else { 0x1c5fc4 }, if hot { INK } else { 0xffffff }, 0.95);
        }
        for n in &self.npcs { n.draw_tags(false); }
        for (_, r) in &self.remotes { r.draw_tags(false); }
        self.me.draw_tags(true);

        // HUD
        fill_a(0x16263a, 0.6);
        rrect(10.0, 10.0, 112.0, 36.0, 18.0);
        coin(30.0, 28.0, 11.0);
        fill(0xffffff);
        text(&format!("{}", self.coins), 50.0, 29.0, 18.0, L, true);
        pill(rooms::NAMES[self.room], 480.0, 28.0, 16.0, 0x16263a, 0xffffff, 0.6);
        self.draw_net_badge();
        fill(0x1f4e8c);
        rect(0.0, BAR_Y, W, H - BAR_Y);
        fill(0x2a66b3);
        rect(0.0, BAR_Y, W, 4.0);
        for (i, b) in BTNS.iter().enumerate() {
            let r = (b.1, BAR_Y + 8.0, b.2, 38.0);
            let hot = inside(self.mouse, (r.0, r.1, r.2, 44.0)) || (i == 2 && self.armed);
            button(b.0, r.0, r.1, r.2, r.3, if i == 2 && self.armed { 0xe8a33d } else { 0x3f8ae0 }, hot);
            if i == 3 || i == 4 {
                save();
                translate(r.0 + r.2 / 2.0, r.1 + r.3 / 2.0);
                scale(0.85, 0.85);
                draw_emote(i as u8 - 2, 0.0, 0.0);
                restore();
            }
        }
        fill_a(0xffffff, 0.75);
        text("Chat in the box below", 570.0, BAR_Y + 28.0, 14.0, C, false);
        if self.armed {
            pill("Click anywhere to throw!", 480.0, 70.0, 15.0, 0xe8a33d, INK, 0.95);
            fill(0xffffff);
            stroke(0x9cc3e8, 2.0);
            circ_s(self.mouse.0, self.mouse.1, 8.0);
        }
        match self.overlay {
            Overlay::Wardrobe => self.draw_wardrobe(),
            Overlay::Map => self.draw_map(),
            Overlay::None => {}
        }
    }

    fn draw_panel(&self, title: &str) {
        fill_a(0x0b2540, 0.5);
        rect(0.0, 0.0, W, H);
        fill(0xf7fbff);
        stroke(INK, 3.0);
        rrect_s(PANEL.0, PANEL.1, PANEL.2, PANEL.3, 24.0);
        fill(0x1c5fc4);
        text(title, PANEL.0 + 30.0, PANEL.1 + 36.0, 28.0, L, true);
        button("X", CLOSE.0, CLOSE.1, CLOSE.2, CLOSE.3 - 4.0, 0xe0483e, inside(self.mouse, CLOSE));
    }

    fn draw_wardrobe(&self) {
        self.draw_panel("Wardrobe");
        fill(0xdcecfb);
        rrect(196.0, 120.0, 200.0, 350.0, 18.0);
        draw_body(296.0, 430.0, 2.0, self.me.color, self.me.hat, 1.0, 0.0, false, Anim::Idle, 0.0);
        coin(600.0, 96.0, 11.0);
        fill(INK);
        text(&format!("{}", self.coins), 618.0, 97.0, 18.0, L, true);
        text("Colour", 424.0, 118.0, 16.0, L, true);
        text("Hats", 424.0, 270.0, 16.0, L, true);
        for (i, c) in COLORS.iter().enumerate() {
            let (x, y) = swatch(i);
            fill(*c);
            stroke(if i == self.color_idx { 0xffd23f } else { INK }, if i == self.color_idx { 5.0 } else { 2.0 });
            circ_s(x, y, 21.0);
        }
        for (i, hat) in HATS.iter().enumerate() {
            let r = hat_card(i);
            let on = self.me.hat as usize == i;
            let own = self.owned & (1 << i) != 0;
            fill(if on { 0xfff1b8 } else if inside(self.mouse, r) { 0xffffff } else { 0xe8f1fb });
            stroke(if on { 0xe8a33d } else { INK }, if on { 3.5 } else { 2.0 });
            rrect_s(r.0, r.1, r.2, r.3, 12.0);
            draw_body(r.0 + r.2 / 2.0, r.1 + 92.0, 0.62, self.me.color, i as u8, 1.0, 0.0, false, Anim::Idle, 0.0);
            fill(INK);
            text(hat.0, r.0 + r.2 / 2.0, r.1 + 112.0, 12.0, C, true);
            if on {
                fill(0xb36b00);
                text("Wearing", r.0 + r.2 / 2.0, r.1 + 132.0, 12.0, C, true);
            } else if own {
                fill(0x2f8f57);
                text("Owned", r.0 + r.2 / 2.0, r.1 + 132.0, 12.0, C, true);
            } else {
                coin(r.0 + 18.0, r.1 + 131.0, 7.0);
                fill(if self.coins >= hat.1 { INK } else { 0xc22f2f });
                text(&format!("{}", hat.1), r.0 + 30.0, r.1 + 132.0, 13.0, L, true);
            }
        }
        fill_a(INK, 0.6);
        text("Earn coins in minigames, then click a hat to buy it.", 606.0, 468.0, 13.0, C, false);
    }

    fn draw_map(&self) {
        self.draw_panel("Map");
        for i in 0..rooms::COUNT {
            let r = map_btn(i);
            let here = i == self.room;
            button(rooms::NAMES[i], r.0, r.1, r.2, r.3 - 4.0, if here { 0xe8a33d } else { 0x3f8ae0 }, inside(self.mouse, r));
        }
        fill_a(INK, 0.6);
        text("Click a place to waddle straight there.", 480.0, 474.0, 14.0, C, false);
    }
}

fn coin(x: f32, y: f32, r: f32) {
    fill(0xffc928);
    stroke(0xb37a00, 2.0);
    circ_s(x, y, r);
    fill(0xfff1b8);
    circ(x - r * 0.25, y - r * 0.25, r * 0.3);
}

/// A remote penguin that is nearly where it was told to go snaps there, so an
/// animation started right after a move plays on the right spot.
fn settle(p: &mut Penguin) {
    if (p.tx - p.x).abs() + (p.ty - p.y).abs() < 60.0 { p.place(p.tx, p.ty); }
}

// ------------------------------------------------------------ wasm exports

thread_local! {
    static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
}
static mut INPUT: [u8; 256] = [0; 256];

fn with_game(f: impl FnOnce(&mut Game)) {
    GAME.with(|g| {
        if let Ok(mut g) = g.try_borrow_mut() {
            f(g.get_or_insert_with(Game::new));
        }
    });
}

#[no_mangle]
pub extern "C" fn init() { with_game(|_| {}); }

#[no_mangle]
pub extern "C" fn frame(dt_ms: f32) {
    with_game(|g| {
        g.update((dt_ms / 1000.0).clamp(0.0, 0.05));
        g.draw();
    });
}

#[no_mangle]
pub extern "C" fn pointer_move(x: f32, y: f32) {
    with_game(|g| {
        g.mouse = (x, y);
        g.mouse_moved = true;
    });
}

#[no_mangle]
pub extern "C" fn pointer_down(x: f32, y: f32) {
    with_game(|g| {
        g.mouse = (x, y);
        g.mouse_moved = true;
        g.pointer_down(x, y);
    });
}

/// Key codes: 37/65 = left, 39/68 = right, 38/87 = up, 40/83 = down.
#[no_mangle]
pub extern "C" fn key(code: u32, down: u32) {
    with_game(|g| match code {
        37 | 65 => g.left = down != 0,
        39 | 68 => g.right = down != 0,
        38 | 87 => g.up = down != 0,
        40 | 83 => g.down = down != 0,
        _ => {}
    });
}

/// Buffer the host writes UTF-8 text into before calling `submit_text`.
#[no_mangle]
pub extern "C" fn input_buf() -> *mut u8 { core::ptr::addr_of_mut!(INPUT) as *mut u8 }

#[no_mangle]
pub extern "C" fn submit_text(len: usize) {
    let bytes = unsafe { core::slice::from_raw_parts(core::ptr::addr_of!(INPUT) as *const u8, len.min(256)) };
    let s = String::from_utf8_lossy(bytes).into_owned();
    with_game(|g| g.submit_text(&s));
}

/// Buffer the host writes one incoming server line into before `net_message`.
static mut NET_IN: [u8; net::MAX_LINE] = [0; net::MAX_LINE];

#[no_mangle]
pub extern "C" fn net_buf() -> *mut u8 { core::ptr::addr_of_mut!(NET_IN) as *mut u8 }

/// Capacity of `net_buf` in bytes; the host drops longer lines.
#[no_mangle]
pub extern "C" fn net_buf_len() -> usize { net::MAX_LINE }

/// The host's WebSocket connected.
#[no_mangle]
pub extern "C" fn net_open() { with_game(|g| g.net_open()); }

/// The host's WebSocket closed or failed: back to solo play.
#[no_mangle]
pub extern "C" fn net_close() { with_game(|g| g.net_close()); }

#[no_mangle]
pub extern "C" fn net_message(len: usize) {
    let bytes = unsafe { core::slice::from_raw_parts(core::ptr::addr_of!(NET_IN) as *const u8, len.min(net::MAX_LINE)) };
    if let Ok(s) = core::str::from_utf8(bytes) {
        let s = s.to_string();
        with_game(|g| g.net_message(&s));
    }
}

/// 1 while the title screen is showing (the host uses it for the input hint).
#[no_mangle]
pub extern "C" fn in_title() -> u32 {
    let mut r = 0;
    with_game(|g| r = matches!(g.mode, Mode::Title) as u32);
    r
}
