use super::{hint, hud, outlined, Fx, Input, Look, Minigame, Phase};
use crate::gfx::*;
use crate::penguin::{draw_body, Anim};
use crate::Rng;

const G: f32 = 700.0;
const LENGTH: f32 = 40.0;
/// Every this many catches in a row pays a bonus.
const STREAK: u32 = 5;

struct Item { x: f32, y: f32, vx: f32, vy: f32, kind: u8 }

pub struct FishGame {
    px: f32,
    items: Vec<Item>,
    spawn: f32,
    time: f32,
    lives: i32,
    score: u32,
    streak: u32,
    /// Bucket wobble after a catch (seconds left).
    squash: f32,
    phase: Phase,
    fx: Fx,
}

impl FishGame {
    pub fn new() -> Self {
        FishGame {
            px: 480.0, items: Vec::new(), spawn: 0.3, time: LENGTH, lives: 3, score: 0, streak: 0, squash: 0.0,
            phase: Phase::new(), fx: Fx::new(),
        }
    }

    fn throw(&mut self, rng: &mut Rng, prog: f32) {
        let x0 = rng.range(80.0, 880.0);
        let tx = rng.range(90.0, 870.0);
        let vy = rng.range(640.0, 780.0);
        let flight = (vy + (vy * vy - 2.0 * G * 210.0).sqrt()) / G;
        let r = rng.f();
        let boot = 0.13 + 0.14 * prog;
        let kind = if r < boot { 2 } else if r < boot + 0.1 { 1 } else { 0 };
        self.items.push(Item { x: x0, y: 600.0, vx: (tx - x0) / flight, vy: -vy, kind });
        self.fx.splash(rng, x0, 548.0, 6, 260.0);
    }

    fn step(&mut self, dt: f32, rng: &mut Rng, dir: f32) {
        self.phase.tick(dt);
        self.fx.update(dt);
        self.squash = (self.squash - dt).max(0.0);
        if self.phase.ended() { return; }
        self.px = (self.px + dir * 460.0 * dt).clamp(70.0, 890.0);
        if !self.phase.playing() { return; }
        self.time -= dt;
        if self.lives <= 0 {
            self.phase.finish("Out of hearts!");
            return;
        }
        if self.time <= 0.0 {
            self.phase.finish("Time's up!");
            return;
        }
        let prog = 1.0 - self.time / LENGTH;
        self.spawn -= dt;
        if self.spawn <= 0.0 {
            self.spawn = 0.95 - 0.5 * prog + rng.f() * 0.2;
            self.throw(rng, prog);
            // Later on, fish sometimes leap in pairs.
            if prog > 0.45 && rng.f() < 0.3 { self.throw(rng, prog); }
        }
        let px = self.px;
        let mut i = 0;
        while i < self.items.len() {
            let it = &mut self.items[i];
            it.vy += G * dt;
            it.x += it.vx * dt;
            it.y += it.vy * dt;
            let caught = it.vy > 0.0 && (it.x - px).abs() < 38.0 && it.y > 368.0 && it.y < 406.0;
            if caught {
                let (x, kind) = (it.x, it.kind);
                self.items.swap_remove(i);
                self.catch(rng, x, kind);
            } else if it.y > 560.0 && it.vy > 0.0 {
                if it.kind != 2 { self.streak = 0; }
                let x = it.x;
                self.items.swap_remove(i);
                self.fx.splash(rng, x, 548.0, 5, 200.0);
            } else {
                i += 1;
            }
        }
    }

    fn catch(&mut self, rng: &mut Rng, x: f32, kind: u8) {
        if kind == 2 {
            self.lives -= 1;
            self.streak = 0;
            self.fx.hit();
            self.fx.pop(x, 340.0, "Ouch! A boot!", 0xff6b6b);
            self.fx.burst(rng, x, 380.0, 0x7a4a2a, 8, 260.0, 600.0, 5.0);
            return;
        }
        let pts = if kind == 1 { 5 } else { 1 };
        self.score += pts;
        self.streak += 1;
        self.squash = 0.18;
        self.fx.splash(rng, x, 378.0, 9, 280.0);
        if kind == 1 {
            self.fx.burst(rng, x, 370.0, 0xffd23f, 14, 300.0, 200.0, 4.5);
            self.fx.pop(x, 340.0, "Golden! +5", 0xffd23f);
        } else {
            self.fx.pop_small(x, 340.0, "+1", 0x8ff0a4);
        }
        if self.streak % STREAK == 0 {
            self.score += 3;
            self.fx.pop(self.px, 300.0, &format!("{} in a row! +3", self.streak), 0x7fd6ff);
            self.fx.burst(rng, self.px, 380.0, 0x7fd6ff, 16, 320.0, 150.0, 4.0);
        }
    }

    fn render(&self, color: u32, hat: u8, t: f32) {
        self.fx.begin_shake(t);
        fill(0xbfe6ff);
        rect(-20.0, -20.0, 1000.0, 640.0);
        fill(0xfff6c9);
        circ(130.0, 110.0, 44.0);
        fill(0xe6f3ff);
        poly(&[(520.0, 470.0), (700.0, 250.0), (800.0, 360.0), (860.0, 300.0), (980.0, 470.0)]);
        fill(0x3d8fd1);
        rect(-20.0, 440.0, 1000.0, 180.0);
        // ice floe
        fill(0xd4ebff);
        stroke(INK, 2.5);
        rrect_s(30.0, 482.0, 900.0, 40.0, 18.0);
        fill(0xffffff);
        rrect_s(30.0, 468.0, 900.0, 30.0, 15.0);
        let anim = if self.phase.ended() && self.lives > 0 { Anim::Dance } else { Anim::Idle };
        draw_body(self.px, 482.0, 1.0, color, hat, 1.0, 0.0, false, anim, self.phase.t);
        // bucket (squashes a little when something lands in it)
        let sq = (self.squash / 0.18) * (self.squash * 60.0).sin().abs();
        let (bw, by) = (36.0 + sq * 5.0, 376.0 + sq * 4.0);
        fill(0x9aa7b8);
        stroke(INK, 2.5);
        poly_s(&[(self.px - bw, by), (self.px + bw, by), (self.px + bw * 0.75, 412.0), (self.px - bw * 0.75, 412.0)]);
        fill(0x6f7c8f);
        ell_s(self.px, by, bw, 7.0);
        if self.streak >= 2 {
            pill(&format!("x{}", self.streak), self.px, 436.0, 13.0, 0x1c5fc4, 0xffffff, 0.9);
        }
        for it in &self.items {
            save();
            translate(it.x, it.y);
            rotate(it.vy.atan2(it.vx));
            stroke(INK, 2.0);
            if it.kind == 2 {
                fill(0x7a4a2a);
                rrect_s(-16.0, -9.0, 26.0, 18.0, 4.0);
                rrect_s(2.0, -9.0, 14.0, 30.0, 5.0);
            } else {
                fill(if it.kind == 1 { 0xffc928 } else { 0x4fb0e8 });
                poly_s(&[(-12.0, 0.0), (-28.0, -11.0), (-28.0, 11.0)]);
                ell_s(0.0, 0.0, 19.0, 10.0);
                fill(0xffffff);
                circ(10.0, -3.0, 3.6);
                fill(INK);
                circ(11.0, -3.0, 1.8);
            }
            restore();
            if it.kind == 1 {
                // twinkle around golden fish
                let a = (t * 8.0 + it.x * 0.1).sin() * 0.5 + 0.5;
                fill_a(0xfff3a0, a);
                circ(it.x + 16.0, it.y - 16.0, 3.5);
                circ(it.x - 20.0, it.y + 12.0, 2.5);
            }
        }
        // front water with waves so things appear to leap out of it
        fill(0x2f7fc4);
        rect(-20.0, 540.0, 1000.0, 80.0);
        fill(0x3d8fd1);
        for i in 0..18 {
            let x = i as f32 * 60.0 + (t * 30.0) % 60.0 - 60.0;
            ell(x, 541.0, 32.0, 9.0);
        }
        self.fx.draw();
        restore();
        self.fx.draw_flash();
        hud(&format!("Fish: {}", self.score), &format!("Time: {}", self.time.max(0.0).ceil() as i32), self.lives);
        if self.time < 6.0 && self.phase.playing() {
            let a = 0.6 + 0.4 * (t * 8.0).sin();
            alpha(a);
            outlined(&format!("{}", self.time.ceil() as i32), 480.0, 140.0, 40.0, 0xffd23f);
            alpha(1.0);
        }
        if self.phase.show_hint() {
            hint("Move the mouse (or arrow keys) to catch fish. Dodge the boots!");
        }
        self.phase.draw();
    }
}

impl Minigame for FishGame {
    fn title(&self) -> &'static str { "Fish Fling" }
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input) {
        if inp.mouse_moved && !self.phase.ended() { self.px = inp.mouse.0.clamp(70.0, 890.0); }
        self.step(dt, rng, inp.dir);
    }
    fn draw(&self, look: Look, t: f32) { self.render(look.color, look.hat, t) }
    fn done(&self) -> bool { self.phase.done() }
    fn coins(&self) -> u32 { self.score * 2 }
}
