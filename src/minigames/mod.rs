//! Coin-earning minigames. Each game lives in its own file and implements
//! [`Minigame`]; register new games in [`create`].
use crate::gfx::*;
use crate::Rng;

mod cocoa;
mod fish;
mod floe;
mod sled;

pub const FISH: usize = 0;
pub const SLED: usize = 1;
pub const COCOA: usize = 2;
pub const FLOE: usize = 3;

/// Per-frame input handed to the running minigame (logical 960x600 coords).
#[allow(dead_code)]
pub struct Input {
    /// -1, 0 or 1 from the arrow / A-D keys.
    pub dir: f32,
    /// -1 (up), 0 or 1 (down) from the arrow / W-S keys.
    pub dir_y: f32,
    pub mouse: (f32, f32),
    /// True if the pointer moved since the last frame.
    pub mouse_moved: bool,
    /// A click that happened since the last frame (Quit is handled by the host).
    pub click: Option<(f32, f32)>,
}

/// The player's current look, so games can draw their penguin.
#[derive(Clone, Copy)]
pub struct Look { pub color: u32, pub hat: u8 }

pub trait Minigame {
    fn title(&self) -> &'static str;
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input);
    /// Draw the whole 960x600 frame, including the HUD (see [`hud`]).
    fn draw(&self, look: Look, t: f32);
    /// Once true the host shows the result panel and pays out `coins()`.
    fn done(&self) -> bool;
    fn coins(&self) -> u32;
}

pub fn create(id: usize) -> Option<Box<dyn Minigame>> {
    match id {
        FISH => Some(Box::new(fish::FishGame::new())),
        SLED => Some(Box::new(sled::SledGame::new())),
        COCOA => Some(Box::new(cocoa::CocoaGame::new())),
        FLOE => Some(Box::new(floe::FloeGame::new())),
        _ => None,
    }
}

/// Standard HUD: two text slots, up to three hearts and the Quit button.
pub fn hud(left: &str, mid: &str, lives: i32) {
    fill_a(0x16263a, 0.55);
    rrect(10.0, 10.0, 330.0, 36.0, 18.0);
    fill(0xffffff);
    text(left, 26.0, 29.0, 16.0, L, true);
    text(mid, 190.0, 29.0, 16.0, L, true);
    for i in 0..3 {
        if i < lives { fill(0xe8456b) } else { fill_a(0xffffff, 0.3) }
        heart(374.0 + i as f32 * 30.0, 27.0, 9.0);
    }
    button("Quit", 868.0, 10.0, 80.0, 34.0, 0xe0483e, false);
}

pub const QUIT: (f32, f32, f32, f32) = (868.0, 10.0, 80.0, 38.0);

// ------------------------------------------------------------------
// Shared helpers for the games: intro / ending phases, hints, juice.

/// Seconds of "Ready... Go!" before a game starts.
pub const READY: f32 = 1.5;
/// Seconds the ending banner shows before the host's result panel appears.
pub const END_HOLD: f32 = 1.6;
/// How long the how-to-play hint stays up after "Go!".
pub const HINT_TIME: f32 = 5.0;

/// Game clock: intro countdown, playing, then an ending banner.
pub struct Phase {
    /// Seconds since the game was opened.
    pub t: f32,
    end_t: f32,
    end_msg: &'static str,
}

impl Phase {
    pub fn new() -> Self { Phase { t: 0.0, end_t: 0.0, end_msg: "" } }
    pub fn tick(&mut self, dt: f32) {
        self.t += dt;
        if !self.end_msg.is_empty() { self.end_t += dt; }
    }
    /// True while the player is in control (after "Go!", before the ending).
    pub fn playing(&self) -> bool { self.t >= READY && self.end_msg.is_empty() }
    pub fn ended(&self) -> bool { !self.end_msg.is_empty() }
    pub fn finish(&mut self, msg: &'static str) {
        if self.end_msg.is_empty() { self.end_msg = msg; }
    }
    pub fn done(&self) -> bool { self.ended() && self.end_t >= END_HOLD }
    pub fn show_hint(&self) -> bool { self.t < READY + HINT_TIME && !self.ended() }
    /// Draws the countdown or the ending banner on top of the frame.
    pub fn draw(&self) {
        if self.ended() {
            let k = (self.end_t / 0.25).min(1.0);
            fill_a(0x0b2540, 0.25 * k);
            rect(0.0, 0.0, 960.0, 600.0);
            banner(self.end_msg, 300.0, 56.0 * (0.6 + 0.4 * k), 0xffd23f, k);
        } else if self.t < READY {
            if self.t < 0.95 {
                let k = (self.t / 0.2).min(1.0);
                banner("Ready...", 300.0, 54.0, 0xffffff, k);
            } else {
                let k = (self.t - 0.95) / (READY - 0.95);
                banner("Go!", 300.0, 64.0 + 30.0 * k, 0x7ee081, 1.0 - k * k);
            }
        }
    }
}

/// One-line how-to-play hint under the HUD.
pub fn hint(s: &str) {
    pill(s, 480.0, 80.0, 15.0, 0x16263a, 0xffffff, 0.78);
}

/// Text with a thick dark outline so it reads on any background.
pub fn outlined(s: &str, x: f32, y: f32, size: f32, col: u32) {
    let o = (size * 0.07).max(1.5);
    fill(INK);
    for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o), (-o, -o), (o, o), (-o, o), (o, -o)] {
        text(s, x + dx, y + dy, size, C, true);
    }
    fill(col);
    text(s, x, y, size, C, true);
}

/// Big centred word ("Go!", "Time's up!").
pub fn banner(s: &str, y: f32, size: f32, col: u32, a: f32) {
    alpha(a);
    outlined(s, 480.0, y, size, col);
    alpha(1.0);
}

struct Part { x: f32, y: f32, vx: f32, vy: f32, life: f32, max: f32, r: f32, col: u32, grav: f32 }
struct Pop { x: f32, y: f32, s: String, col: u32, life: f32, size: f32 }

/// Particles, floating score text, screen shake and hit flash.
pub struct Fx {
    parts: Vec<Part>,
    pops: Vec<Pop>,
    shake: f32,
    flash: f32,
}

impl Fx {
    pub fn new() -> Self { Fx { parts: Vec::new(), pops: Vec::new(), shake: 0.0, flash: 0.0 } }

    /// `n` round particles flying out from (x, y).
    #[allow(clippy::too_many_arguments)]
    pub fn burst(&mut self, rng: &mut Rng, x: f32, y: f32, col: u32, n: usize, speed: f32, grav: f32, r: f32) {
        for _ in 0..n {
            let a = rng.range(0.0, core::f32::consts::TAU);
            let v = speed * rng.range(0.35, 1.0);
            let life = rng.range(0.35, 0.7);
            self.parts.push(Part { x, y, vx: a.cos() * v, vy: a.sin() * v - speed * 0.3, life, max: life, r: r * rng.range(0.6, 1.2), col, grav });
        }
    }

    /// Water splash (droplets thrown upward).
    pub fn splash(&mut self, rng: &mut Rng, x: f32, y: f32, n: usize, power: f32) {
        for _ in 0..n {
            let vx = rng.range(-1.0, 1.0) * power * 0.5;
            let vy = -rng.range(0.5, 1.0) * power;
            let life = rng.range(0.4, 0.75);
            let col = if rng.f() < 0.5 { 0xffffff } else { 0x9fdcff };
            self.parts.push(Part { x: x + rng.range(-14.0, 14.0), y, vx, vy, life, max: life, r: rng.range(3.0, 6.0), col, grav: 900.0 });
        }
    }

    /// Floating text that drifts up and fades.
    pub fn pop(&mut self, x: f32, y: f32, s: &str, col: u32) {
        self.pops.push(Pop { x: x.clamp(80.0, 880.0), y, s: s.to_string(), col, life: 1.0, size: 24.0 });
    }

    /// Smaller floating text.
    pub fn pop_small(&mut self, x: f32, y: f32, s: &str, col: u32) {
        self.pops.push(Pop { x: x.clamp(80.0, 880.0), y, s: s.to_string(), col, life: 1.0, size: 18.0 });
    }

    /// Screen shake + red flash for taking a hit.
    pub fn hit(&mut self) {
        self.shake = 0.35;
        self.flash = 0.35;
    }

    pub fn update(&mut self, dt: f32) {
        for p in self.parts.iter_mut() {
            p.vy += p.grav * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
        }
        self.parts.retain(|p| p.life > 0.0);
        for p in self.pops.iter_mut() {
            p.life -= dt * 0.9;
            p.y -= 45.0 * dt;
        }
        self.pops.retain(|p| p.life > 0.0);
        self.shake = (self.shake - dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
    }

    /// Call before drawing the playfield; pair with `restore()`.
    pub fn begin_shake(&self, t: f32) {
        save();
        if self.shake > 0.0 {
            let m = self.shake / 0.35 * 9.0;
            translate((t * 91.0).sin() * m, (t * 73.0).cos() * m);
        }
    }

    pub fn draw(&self) {
        for p in &self.parts {
            fill_a(p.col, (p.life / p.max).min(1.0));
            circ(p.x, p.y, p.r);
        }
        for p in &self.pops {
            alpha(p.life.min(0.4) / 0.4);
            let grow = if p.life > 0.85 { (1.0 - p.life) / 0.15 } else { 1.0 };
            outlined(&p.s, p.x, p.y, p.size * (0.7 + 0.3 * grow), p.col);
            alpha(1.0);
        }
    }

    /// Red full-screen flash after a hit; draw after the playfield.
    pub fn draw_flash(&self) {
        if self.flash > 0.0 {
            fill_a(0xff3048, self.flash / 0.35 * 0.28);
            rect(0.0, 0.0, 960.0, 600.0);
        }
    }
}

