use super::{hint, hud, Fx, Input, Look, Minigame, Phase};
use crate::gfx::*;
use crate::penguin::{draw_body, Anim};
use crate::rooms::pine;
use crate::Rng;

struct Ob { x: f32, y: f32, kind: u8, hit: bool }

pub struct SledGame {
    px: f32,
    /// Sideways speed, used to lean the sled.
    vx: f32,
    obs: Vec<Ob>,
    gap: f32,
    dist: f32,
    lives: i32,
    flags: u32,
    inv: f32,
    finished: bool,
    spray: f32,
    phase: Phase,
    fx: Fx,
}

const GOAL: f32 = 16000.0;
const PY: f32 = 170.0;
const INV: f32 = 1.3;

impl SledGame {
    pub fn new() -> Self {
        SledGame {
            px: 480.0, vx: 0.0, obs: Vec::new(), gap: 300.0, dist: 0.0, lives: 3, flags: 0, inv: 0.0,
            finished: false, spray: 0.0, phase: Phase::new(), fx: Fx::new(),
        }
    }
    fn payout(&self) -> u32 { self.flags * 2 + (self.dist / 400.0) as u32 + if self.finished { 20 } else { 0 } }

    fn steer(&mut self, to: f32, dt: f32) {
        let nx = to.clamp(60.0, 900.0);
        if dt > 0.0 { self.vx += ((nx - self.px) / dt - self.vx) * (dt * 12.0).min(1.0); }
        self.px = nx;
    }

    fn step(&mut self, dt: f32, rng: &mut Rng, inp: &Input) {
        self.phase.tick(dt);
        self.fx.update(dt);
        if self.phase.ended() {
            self.vx *= 0.9;
            return;
        }
        let target = if inp.mouse_moved { inp.mouse.0 } else { self.px + inp.dir * 460.0 * dt };
        self.steer(target, dt);
        if !inp.mouse_moved && inp.dir == 0.0 { self.vx *= (1.0 - dt * 10.0).max(0.0); }
        if !self.phase.playing() { return; }
        let speed = (260.0 + self.dist * 0.025).min(640.0);
        let dy = speed * dt;
        self.dist += dy;
        self.inv = (self.inv - dt).max(0.0);
        if self.dist >= GOAL {
            self.dist = GOAL;
            self.finished = true;
            self.fx.burst(rng, self.px, PY, 0xffd23f, 24, 380.0, 200.0, 5.0);
            self.phase.finish("Finish!");
            return;
        }
        // snow spray off the runners
        self.spray -= dt * speed / 260.0;
        while self.spray <= 0.0 {
            self.spray += 0.03;
            let side = if rng.f() < 0.5 { -18.0 } else { 18.0 };
            self.fx.burst(rng, self.px + side, PY + 18.0, 0xffffff, 1, 70.0, -60.0, 4.0);
        }
        self.gap -= dy;
        if self.gap <= 0.0 && self.dist < GOAL - 520.0 {
            let prog = self.dist / GOAL;
            self.gap = rng.range(80.0, 160.0) * (1.0 - 0.35 * prog);
            let r = rng.f();
            let kind = if r < 0.25 { 2 } else if r < 0.5 { 1 } else { 0 };
            self.obs.push(Ob { x: rng.range(60.0, 900.0), y: 660.0, kind, hit: false });
        }
        let (px, inv) = (self.px, self.inv);
        let mut bonk = None;
        let mut grabbed = Vec::new();
        for o in self.obs.iter_mut() {
            o.y -= dy;
            if o.hit || (o.x - px).abs() > 34.0 || (o.y - PY).abs() > 24.0 { continue; }
            if o.kind == 2 {
                o.hit = true;
                grabbed.push(o.x);
            } else if inv <= 0.0 && bonk.is_none() {
                bonk = Some((o.x, o.y));
            }
        }
        for x in grabbed {
            self.flags += 1;
            self.fx.burst(rng, x, PY - 14.0, 0xffd23f, 12, 260.0, 300.0, 4.0);
            self.fx.pop_small(x, PY - 40.0, "+2", 0xffd23f);
        }
        if let Some((x, y)) = bonk {
            self.lives -= 1;
            self.inv = INV;
            self.fx.hit();
            self.fx.burst(rng, x, y, 0xffffff, 16, 300.0, 500.0, 6.0);
            self.fx.pop(px, PY + 70.0, if self.lives > 0 { "Bonk!" } else { "Crash!" }, 0xff6b6b);
        }
        self.obs.retain(|o| o.y > -70.0 && !o.hit);
        if self.lives <= 0 { self.phase.finish("Out of hearts!"); }
    }

    fn draw_me(&self, color: u32, hat: u8, t: f32) {
        // Ghost-flicker while invulnerable, but never disappear completely.
        let flicker = self.inv > 0.0 && ((t * 12.0) as i32) % 2 == 0;
        if flicker { alpha(0.45); }
        save();
        translate(self.px, PY + 8.0);
        rotate((-self.vx * 0.0006).clamp(-0.3, 0.3));
        fill(0xe0483e);
        stroke(INK, 2.5);
        rrect_s(-24.0, -14.0, 48.0, 30.0, 8.0);
        fill(0xffffff);
        rect(-18.0, 10.0, 36.0, 3.0);
        draw_body(0.0, 0.0, 0.8, color, hat, 1.0, 0.0, false, if self.finished { Anim::Dance } else { Anim::Idle }, self.phase.t);
        restore();
        alpha(1.0);
        if self.inv > 0.0 {
            // dizzy stars circling the head
            for i in 0..3 {
                let a = t * 6.0 + i as f32 * 2.1;
                fill(0xffd23f);
                circ(self.px + a.cos() * 22.0, PY - 66.0 + a.sin() * 6.0, 4.0);
            }
        }
    }

    fn render(&self, color: u32, hat: u8, t: f32) {
        self.fx.begin_shake(t);
        fill(0xf2f8ff);
        rect(-20.0, -20.0, 1000.0, 640.0);
        stroke_a(0xcfe1f5, 1.0, 4.0);
        for i in 0..9 {
            let y = 600.0 - (self.dist + i as f32 * 80.0) % 720.0 + 60.0;
            for x in [130.0, 370.0, 610.0, 850.0] {
                line(x + (i % 2) as f32 * 60.0 - 30.0, y, x + (i % 2) as f32 * 60.0 - 30.0, y + 26.0);
            }
        }
        // finish line scrolls into view near the end
        let fy = PY + 20.0 + (GOAL - self.dist);
        if fy < 640.0 {
            for i in 0..24 {
                for j in 0..2 {
                    fill(if (i + j) % 2 == 0 { INK } else { 0xffffff });
                    rect(i as f32 * 40.0, fy + j as f32 * 20.0, 40.0, 20.0);
                }
            }
        }
        // sled trail
        stroke_a(0xbcd6f2, 1.0, 5.0);
        line(self.px - 16.0, 0.0, self.px - 16.0, PY);
        line(self.px + 16.0, 0.0, self.px + 16.0, PY);
        let mut drawn = false;
        let mut order: Vec<&Ob> = self.obs.iter().collect();
        order.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(core::cmp::Ordering::Equal));
        for o in order {
            if !drawn && o.y > PY + 10.0 {
                self.draw_me(color, hat, t);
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
                    let wave = (t * 7.0 + o.x).sin() * 3.0;
                    stroke(INK, 3.0);
                    line(o.x, o.y + 20.0, o.x, o.y - 24.0);
                    fill(0xffc928);
                    stroke(INK, 2.0);
                    poly_s(&[(o.x, o.y - 24.0), (o.x + 26.0, o.y - 15.0 + wave), (o.x, o.y - 6.0)]);
                }
            }
        }
        if !drawn { self.draw_me(color, hat, t); }
        self.fx.draw();
        restore();
        self.fx.draw_flash();
        hud(&format!("Flags: {}", self.flags), &format!("{} m", (self.dist / 20.0) as i32), self.lives);
        // progress bar with a little goal flag
        fill_a(0x16263a, 0.5);
        rrect(480.0, 20.0, 360.0, 14.0, 7.0);
        fill(0x3fae5a);
        rrect(480.0, 20.0, (360.0 * self.dist / GOAL).max(14.0), 14.0, 7.0);
        stroke(INK, 2.0);
        line(846.0, 14.0, 846.0, 40.0);
        fill(0xffffff);
        poly_s(&[(846.0, 14.0), (860.0, 19.0), (846.0, 24.0)]);
        if self.phase.show_hint() {
            hint("Steer with the mouse (or arrow keys). Grab flags, dodge trees and rocks!");
        }
        self.phase.draw();
    }
}

impl Minigame for SledGame {
    fn title(&self) -> &'static str { "Sled Dash" }
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input) { self.step(dt, rng, inp); }
    fn draw(&self, look: Look, t: f32) { self.render(look.color, look.hat, t) }
    fn done(&self) -> bool { self.phase.done() }
    fn coins(&self) -> u32 { self.payout() }
}
