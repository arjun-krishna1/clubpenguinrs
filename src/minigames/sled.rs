use super::{hud, Input, Look, Minigame};
use crate::gfx::*;
use crate::penguin::{draw_body, Anim};
use crate::Rng;
use crate::rooms::pine;

struct Ob { x: f32, y: f32, kind: u8, hit: bool }

pub struct SledGame {
    pub px: f32,
    obs: Vec<Ob>,
    gap: f32,
    dist: f32,
    lives: i32,
    flags: u32,
    inv: f32,
    finished: bool,
    pub done: bool,
}

const GOAL: f32 = 16000.0;
const PY: f32 = 170.0;

impl SledGame {
    pub fn new() -> Self {
        SledGame { px: 480.0, obs: Vec::new(), gap: 300.0, dist: 0.0, lives: 3, flags: 0, inv: 0.0, finished: false, done: false }
    }
    fn payout(&self) -> u32 { self.flags * 3 + (self.dist / 200.0) as u32 + if self.finished { 25 } else { 0 } }

    fn step(&mut self, dt: f32, rng: &mut Rng, dir: f32) {
        if self.done { return; }
        self.px = (self.px + dir * 460.0 * dt).clamp(60.0, 900.0);
        let speed = (260.0 + self.dist * 0.025).min(640.0);
        let dy = speed * dt;
        self.dist += dy;
        self.inv = (self.inv - dt).max(0.0);
        if self.dist >= GOAL {
            self.finished = true;
            self.done = true;
            return;
        }
        self.gap -= dy;
        if self.gap <= 0.0 {
            self.gap = rng.range(70.0, 150.0);
            let r = rng.f();
            let kind = if r < 0.25 { 2 } else if r < 0.5 { 1 } else { 0 };
            self.obs.push(Ob { x: rng.range(60.0, 900.0), y: 660.0, kind, hit: false });
        }
        for o in self.obs.iter_mut() {
            o.y -= dy;
            if o.hit || (o.x - self.px).abs() > 34.0 || (o.y - PY).abs() > 24.0 { continue; }
            if o.kind == 2 {
                o.hit = true;
                self.flags += 1;
            } else if self.inv <= 0.0 {
                self.lives -= 1;
                self.inv = 1.3;
            }
        }
        self.obs.retain(|o| o.y > -70.0 && !o.hit);
        if self.lives <= 0 { self.done = true; }
    }

    fn render(&self, color: u32, hat: u8, t: f32) {
        fill(0xf2f8ff);
        rect(0.0, 0.0, 960.0, 600.0);
        stroke_a(0xcfe1f5, 1.0, 4.0);
        for i in 0..9 {
            let y = 600.0 - (self.dist + i as f32 * 80.0) % 720.0 + 60.0;
            for x in [130.0, 370.0, 610.0, 850.0] {
                line(x + (i % 2) as f32 * 60.0 - 30.0, y, x + (i % 2) as f32 * 60.0 - 30.0, y + 26.0);
            }
        }
        // sled trail
        stroke_a(0xbcd6f2, 1.0, 5.0);
        line(self.px - 16.0, 0.0, self.px - 16.0, PY);
        line(self.px + 16.0, 0.0, self.px + 16.0, PY);
        let blink = self.inv > 0.0 && ((t * 14.0) as i32) % 2 == 0;
        let draw_me = |_: ()| {
            if blink { return; }
            fill(0xe0483e);
            stroke(INK, 2.5);
            rrect_s(self.px - 24.0, PY - 6.0, 48.0, 30.0, 8.0);
            draw_body(self.px, PY + 8.0, 0.8, color, hat, 1.0, 0.0, false, Anim::Idle, 0.0);
        };
        let mut drawn = false;
        let mut order: Vec<&Ob> = self.obs.iter().collect();
        order.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(core::cmp::Ordering::Equal));
        for o in order {
            if !drawn && o.y > PY + 10.0 {
                draw_me(());
                drawn = true;
            }
            match o.kind {
                0 => pine(o.x, o.y + 20.0, 0.75),
                1 => {
                    fill(0x8d99a8);
                    stroke(INK, 2.5);
                    ell_s(o.x, o.y + 6.0, 28.0, 18.0);
                    fill(0xffffff);
                    ell(o.x - 4.0, o.y - 6.0, 16.0, 6.0);
                }
                _ => {
                    stroke(INK, 3.0);
                    line(o.x, o.y + 20.0, o.x, o.y - 24.0);
                    fill(0xffc928);
                    stroke(INK, 2.0);
                    poly_s(&[(o.x, o.y - 24.0), (o.x + 26.0, o.y - 15.0), (o.x, o.y - 6.0)]);
                }
            }
        }
        if !drawn { draw_me(()); }
        hud(&format!("Flags: {}", self.flags), &format!("{} m", (self.dist / 20.0) as i32), self.lives);
        // progress bar
        fill_a(0x16263a, 0.5);
        rrect(480.0, 20.0, 360.0, 14.0, 7.0);
        fill(0x3fae5a);
        rrect(480.0, 20.0, (360.0 * self.dist / GOAL).max(14.0), 14.0, 7.0);
        if self.dist < 900.0 {
            pill("Steer with the mouse (or arrow keys). Grab flags, dodge trees and rocks!", 480.0, 80.0, 15.0, 0x16263a, 0xffffff, 0.7);
        }
    }
}

impl Minigame for SledGame {
    fn title(&self) -> &'static str { "Sled Dash" }
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input) {
        if inp.mouse_moved { self.px = inp.mouse.0.clamp(60.0, 900.0); }
        self.step(dt, rng, inp.dir);
    }
    fn draw(&self, look: Look, t: f32) { self.render(look.color, look.hat, t) }
    fn done(&self) -> bool { self.done }
    fn coins(&self) -> u32 { self.payout() }
}
