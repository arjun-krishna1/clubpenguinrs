use super::{hud, Input, Look, Minigame};
use crate::gfx::*;
use crate::penguin::{draw_body, Anim};
use crate::Rng;

const G: f32 = 700.0;

struct Item { x: f32, y: f32, vx: f32, vy: f32, kind: u8 }

pub struct FishGame {
    pub px: f32,
    items: Vec<Item>,
    pops: Vec<(f32, f32, f32, i32)>,
    spawn: f32,
    time: f32,
    lives: i32,
    score: u32,
    pub done: bool,
}

impl FishGame {
    pub fn new() -> Self {
        FishGame { px: 480.0, items: Vec::new(), pops: Vec::new(), spawn: 0.8, time: 40.0, lives: 3, score: 0, done: false }
    }
    
    fn step(&mut self, dt: f32, rng: &mut Rng, dir: f32) {
        if self.done { return; }
        self.px = (self.px + dir * 460.0 * dt).clamp(70.0, 890.0);
        self.time -= dt;
        if self.time <= 0.0 || self.lives <= 0 {
            self.done = true;
            return;
        }
        self.spawn -= dt;
        if self.spawn <= 0.0 {
            let prog = 1.0 - self.time / 40.0;
            self.spawn = 0.95 - 0.5 * prog + rng.f() * 0.2;
            let x0 = rng.range(80.0, 880.0);
            let tx = rng.range(90.0, 870.0);
            let vy = rng.range(640.0, 780.0);
            let flight = (vy + (vy * vy - 2.0 * G * 210.0).sqrt()) / G;
            let r = rng.f();
            let kind = if r < 0.2 { 2 } else if r < 0.3 { 1 } else { 0 };
            self.items.push(Item { x: x0, y: 600.0, vx: (tx - x0) / flight, vy: -vy, kind });
        }
        let px = self.px;
        let mut i = 0;
        while i < self.items.len() {
            let it = &mut self.items[i];
            it.vy += G * dt;
            it.x += it.vx * dt;
            it.y += it.vy * dt;
            let caught = it.vy > 0.0 && (it.x - px).abs() < 36.0 && it.y > 372.0 && it.y < 404.0;
            if caught {
                let delta = match it.kind { 0 => 1, 1 => 5, _ => -1 };
                if delta > 0 { self.score += delta as u32 } else { self.lives -= 1 }
                self.pops.push((it.x, 360.0, 0.9, delta));
                self.items.swap_remove(i);
            } else if it.y > 640.0 && it.vy > 0.0 {
                self.items.swap_remove(i);
            } else {
                i += 1;
            }
        }
        for p in self.pops.iter_mut() {
            p.2 -= dt;
            p.1 -= 40.0 * dt;
        }
        self.pops.retain(|p| p.2 > 0.0);
    }

    fn render(&self, color: u32, hat: u8, t: f32) {
        fill(0xbfe6ff);
        rect(0.0, 0.0, 960.0, 600.0);
        fill(0xfff6c9);
        circ(130.0, 110.0, 44.0);
        fill(0xe6f3ff);
        poly(&[(520.0, 470.0), (700.0, 250.0), (800.0, 360.0), (860.0, 300.0), (980.0, 470.0)]);
        fill(0x3d8fd1);
        rect(0.0, 440.0, 960.0, 160.0);
        // ice floe
        fill(0xd4ebff);
        stroke(INK, 2.5);
        rrect_s(30.0, 482.0, 900.0, 40.0, 18.0);
        fill(0xffffff);
        rrect_s(30.0, 468.0, 900.0, 30.0, 15.0);
        draw_body(self.px, 482.0, 1.0, color, hat, 1.0, 0.0, false, Anim::Dance, 0.0);
        // bucket
        fill(0x9aa7b8);
        stroke(INK, 2.5);
        poly_s(&[(self.px - 36.0, 376.0), (self.px + 36.0, 376.0), (self.px + 27.0, 412.0), (self.px - 27.0, 412.0)]);
        fill(0x6f7c8f);
        ell_s(self.px, 376.0, 36.0, 7.0);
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
        }
        // front water with waves so things appear to leap out of it
        fill(0x2f7fc4);
        rect(0.0, 540.0, 960.0, 60.0);
        fill(0x3d8fd1);
        for i in 0..17 {
            let x = i as f32 * 60.0 + (t * 30.0) % 60.0 - 60.0;
            ell(x, 541.0, 32.0, 9.0);
        }
        for p in &self.pops {
            fill_a(if p.3 > 0 { 0x1c7a3c } else { 0xc22f2f }, p.2.min(1.0));
            let s = if p.3 > 0 { format!("+{}", p.3) } else { "Boot!".to_string() };
            text(&s, p.0, p.1, 22.0, C, true);
        }
        hud(&format!("Fish: {}", self.score), &format!("Time: {}", self.time.max(0.0).ceil() as i32), self.lives);
        if self.time > 36.0 {
            pill("Move the mouse (or arrow keys) to catch fish. Dodge the boots!", 480.0, 80.0, 15.0, 0x16263a, 0xffffff, 0.7);
        }
    }
}

impl Minigame for FishGame {
    fn title(&self) -> &'static str { "Fish Fling" }
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input) {
        if inp.mouse_moved { self.px = inp.mouse.0.clamp(70.0, 890.0); }
        self.step(dt, rng, inp.dir);
    }
    fn draw(&self, look: Look, t: f32) { self.render(look.color, look.hat, t) }
    fn done(&self) -> bool { self.done }
    fn coins(&self) -> u32 { self.score * 2 }
}
