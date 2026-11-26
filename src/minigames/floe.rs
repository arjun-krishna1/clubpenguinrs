//! Floe Hop: cross the pond by hopping between rows of drifting ice floes.
//! Each crossing pays coins and the next one drifts faster, with thinner
//! floes and cracked ones that sink if you stand on them too long.
use super::{hint, hud, outlined, Fx, Input, Look, Minigame, Phase};
use crate::gfx::*;
use crate::penguin::{draw_body, Anim};
use crate::rooms::pine;
use crate::Rng;

const LENGTH: f32 = 60.0;
/// Rows: 0 = near bank, 1..=LANES = floe lanes, FAR = far bank.
const LANES: usize = 5;
const FAR: usize = LANES + 1;
const HOP_T: f32 = 0.32;
/// How far sideways a single hop can go.
const REACH: f32 = 170.0;
/// Keyboard sideways hop distance.
const SIDE_STEP: f32 = 80.0;
/// Seconds a cracked floe holds a penguin before sinking.
const CRACK_TIME: f32 = 1.3;
/// Floes wrap around between x = -WRAP and period - WRAP.
const WRAP: f32 = 200.0;

fn row_y(r: usize) -> f32 {
    match r {
        0 => 552.0,
        FAR => 114.0,
        _ => 470.0 - (r - 1) as f32 * 70.0,
    }
}

fn row_at(y: f32) -> usize {
    if y > 508.0 { 0 } else if y < 152.0 { FAR } else { (((470.0 - y) / 70.0).round() as i32 + 1).clamp(1, LANES as i32) as usize }
}

struct Floe { x: f32, w: f32, cracked: bool, crack: f32, sunk: f32, fish: bool }

struct Lane { speed: f32, period: f32, floes: Vec<Floe> }

impl Lane {
    /// Index of a floe covering `x` (within `assist` px of its edge), if any.
    fn at(&self, x: f32, assist: f32, ahead: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, f) in self.floes.iter().enumerate() {
            if f.sunk > 0.0 || f.crack >= CRACK_TIME { continue; }
            let d = (x - (f.x + self.speed * ahead)).abs() - f.w / 2.0;
            if d <= assist && best.map_or(true, |b| d < b.1) { best = Some((i, d)); }
        }
        best.map(|b| b.0)
    }
}

#[derive(Clone, Copy)]
enum State {
    Stand,
    /// from (x, y), destination row, destination x, floe we will land on (index, offset), progress.
    Hop { fx: f32, fy: f32, row: usize, x: f32, lock: Option<(usize, f32)>, t: f32 },
    Splash(f32),
    Cheer(f32),
}

pub struct FloeGame {
    lanes: Vec<Lane>,
    row: usize,
    x: f32,
    /// Floe we stand on: (index, offset from its centre).
    on: Option<(usize, f32)>,
    state: State,
    facing: f32,
    crossings: u32,
    coins: u32,
    lives: i32,
    time: f32,
    prev: (f32, f32),
    mouse: (f32, f32),
    phase: Phase,
    fx: Fx,
}

impl FloeGame {
    pub fn new() -> Self {
        FloeGame {
            lanes: Vec::new(), row: 0, x: 480.0, on: None, state: State::Stand, facing: 1.0, crossings: 0, coins: 0,
            lives: 3, time: LENGTH, prev: (0.0, 0.0), mouse: (0.0, 0.0), phase: Phase::new(), fx: Fx::new(),
        }
    }

    fn make_lanes(&mut self, rng: &mut Rng) {
        let c = self.crossings as f32;
        let wmin = (130.0 - 11.0 * c).max(78.0);
        let gmin = (50.0 + 12.0 * c).min(120.0);
        let cracked_p = if self.crossings == 0 { 0.0 } else { (0.1 + 0.07 * c).min(0.4) };
        let dir0 = if rng.f() < 0.5 { 1.0 } else { -1.0 };
        self.lanes.clear();
        for l in 0..LANES {
            let dir = if l % 2 == 0 { dir0 } else { -dir0 };
            let speed = (38.0 + 14.0 * c).min(135.0) * rng.range(0.8, 1.25) * dir;
            let mut floes = Vec::new();
            let mut cur = rng.range(0.0, 120.0);
            while cur < 960.0 + 2.0 * WRAP || floes.len() < 3 {
                let w = rng.range(wmin, wmin + 55.0);
                let cracked = rng.f() < cracked_p;
                floes.push(Floe { x: cur + w / 2.0 - WRAP, w, cracked, crack: 0.0, sunk: 0.0, fish: rng.f() < 0.13 });
                cur += w + rng.range(gmin, gmin + 90.0);
            }
            self.lanes.push(Lane { speed, period: cur, floes });
        }
    }

    fn start_hop(&mut self, row: usize, x: f32, lock: Option<(usize, f32)>) {
        let x = if row == 0 || row == FAR { x.clamp(40.0, 920.0) } else { x };
        if (x - self.x).abs() > 4.0 { self.facing = (x - self.x).signum(); }
        self.state = State::Hop { fx: self.x, fy: row_y(self.row), row, x, lock, t: 0.0 };
        self.on = None;
    }

    /// Keyboard hop: land wherever a floe will be under us when we touch down.
    fn key_hop(&mut self, row: usize, x: f32) {
        let lock = if row >= 1 && row <= LANES {
            let lane = &self.lanes[row - 1];
            lane.at(x, 16.0, HOP_T).map(|i| {
                let f = &lane.floes[i];
                let half = f.w / 2.0 - 12.0;
                (i, (x - (f.x + lane.speed * HOP_T)).clamp(-half, half))
            })
        } else {
            None
        };
        self.start_hop(row, x, lock);
    }

    /// Mouse hop onto the clicked spot; sticks to the floe that was clicked.
    fn click_hop(&mut self, p: (f32, f32)) {
        let row = row_at(p.1);
        if (row as i32 - self.row as i32).abs() > 1 {
            self.fx.pop_small(p.0, p.1, "One row at a time!", 0xffffff);
            return;
        }
        if (p.0 - self.x).abs() > REACH {
            self.fx.pop_small(p.0, p.1, "Too far!", 0xffffff);
            return;
        }
        if row == self.row && (p.0 - self.x).abs() < 12.0 { return; }
        let lock = if row >= 1 && row <= LANES {
            let lane = &self.lanes[row - 1];
            lane.at(p.0, 14.0, 0.0).map(|i| {
                let f = &lane.floes[i];
                let half = f.w / 2.0 - 12.0;
                (i, (p.0 - f.x).clamp(-half, half))
            })
        } else {
            None
        };
        self.start_hop(row, p.0, lock);
    }

    fn fall(&mut self, rng: &mut Rng, why: &str) {
        self.lives -= 1;
        self.on = None;
        self.state = State::Splash(0.0);
        self.fx.hit();
        self.fx.splash(rng, self.x, row_y(self.row), 18, 420.0);
        self.fx.pop(self.x, row_y(self.row) - 60.0, why, 0xff6b6b);
    }

    fn land(&mut self, rng: &mut Rng, row: usize, x: f32, lock: Option<(usize, f32)>) {
        self.row = row;
        self.x = x;
        self.state = State::Stand;
        if row == FAR {
            let pay = 8 + 2 * (self.crossings + 1);
            self.coins += pay;
            self.crossings += 1;
            self.state = State::Cheer(0.0);
            self.fx.pop(x, 190.0, &format!("Made it! +{}", pay), 0xffd23f);
            self.fx.burst(rng, x, row_y(row) - 30.0, 0xffd23f, 22, 360.0, 300.0, 5.0);
            self.fx.burst(rng, x, row_y(row) - 30.0, 0x7fd6ff, 12, 300.0, 300.0, 4.0);
            return;
        }
        if row == 0 { return; }
        let lane = &self.lanes[row - 1];
        let found = match lock {
            Some((i, off)) if lane.floes[i].sunk <= 0.0 && lane.floes[i].crack < CRACK_TIME => Some((i, off)),
            _ => lane.at(x, 6.0, 0.0).map(|i| {
                let f = &lane.floes[i];
                let half = f.w / 2.0 - 10.0;
                (i, (x - f.x).clamp(-half, half))
            }),
        };
        match found {
            Some((i, off)) => {
                self.on = Some((i, off));
                let f = &mut self.lanes[row - 1].floes[i];
                self.x = f.x + off;
                if f.fish {
                    f.fish = false;
                    self.coins += 2;
                    self.fx.pop_small(self.x, row_y(row) - 70.0, "Fish! +2", 0x8ff0a4);
                    self.fx.burst(rng, self.x, row_y(row) - 20.0, 0x4fb0e8, 8, 200.0, 300.0, 4.0);
                }
                if f.cracked && f.crack == 0.0 {
                    self.fx.pop_small(self.x, row_y(row) - 70.0, "Cracking! Keep hopping!", 0xffffff);
                }
                self.fx.burst(rng, self.x, row_y(row) + 6.0, 0xffffff, 6, 120.0, 200.0, 3.5);
            }
            None => self.fall(rng, "Splash!"),
        }
    }

    fn step(&mut self, dt: f32, rng: &mut Rng, inp: &Input) {
        if self.lanes.is_empty() { self.make_lanes(rng); }
        self.phase.tick(dt);
        self.fx.update(dt);
        self.mouse = inp.mouse;
        let keys = (inp.dir, inp.dir_y);
        let prev = self.prev;
        self.prev = keys;
        // floes drift and wrap around
        for lane in self.lanes.iter_mut() {
            for f in lane.floes.iter_mut() {
                f.x += lane.speed * dt;
                if f.x > lane.period - WRAP { f.x -= lane.period; }
                if f.x < -WRAP { f.x += lane.period; }
                if f.sunk > 0.0 {
                    f.sunk -= dt;
                    if f.sunk <= 0.0 { f.sunk = 0.0; f.crack = 0.0; }
                }
            }
        }
        // ride along with the floe we stand on
        if let (State::Stand, Some((i, off))) = (self.state, self.on) {
            self.x = self.lanes[self.row - 1].floes[i].x + off;
        }
        if self.phase.ended() { return; }
        if self.phase.playing() { self.time -= dt; }
        match self.state {
            State::Stand => {
                if let Some((i, _)) = self.on {
                    let f = &mut self.lanes[self.row - 1].floes[i];
                    if f.cracked {
                        f.crack += dt;
                        if f.crack >= CRACK_TIME {
                            f.sunk = 3.5;
                            self.fall(rng, "The ice broke!");
                            return;
                        }
                    }
                    if self.x < 18.0 || self.x > 942.0 {
                        self.x = self.x.clamp(18.0, 942.0);
                        self.fall(rng, "Swept away!");
                        return;
                    }
                }
                if !self.phase.playing() { return; }
                if keys.1 < 0.0 && prev.1 >= 0.0 {
                    self.key_hop(self.row + 1, self.x);
                } else if keys.1 > 0.0 && prev.1 <= 0.0 && self.row > 0 {
                    self.key_hop(self.row - 1, self.x);
                } else if keys.0 != 0.0 && keys.0 != prev.0 {
                    self.key_hop(self.row, self.x + keys.0 * SIDE_STEP);
                } else if let Some(p) = inp.click {
                    self.click_hop(p);
                }
            }
            State::Hop { fx, fy, row, x, lock, t } => {
                let t = t + dt / HOP_T;
                if t >= 1.0 {
                    let lx = match lock { Some((i, off)) => self.lanes[row - 1].floes[i].x + off, None => x };
                    self.land(rng, row, lx, lock);
                } else {
                    self.state = State::Hop { fx, fy, row, x, lock, t };
                }
            }
            State::Splash(t) => {
                let t = t + dt;
                if t > 1.1 {
                    if self.lives <= 0 {
                        self.phase.finish("Out of hearts!");
                        return;
                    }
                    self.row = 0;
                    self.x = self.x.clamp(60.0, 900.0);
                    self.state = State::Stand;
                } else {
                    self.state = State::Splash(t);
                }
            }
            State::Cheer(t) => {
                let t = t + dt;
                if t > 1.3 {
                    self.make_lanes(rng);
                    self.row = 0;
                    self.x = 480.0;
                    self.state = State::Stand;
                    self.fx.pop(480.0, 330.0, &format!("Crossing {}: faster!", self.crossings + 1), 0x7fd6ff);
                } else {
                    self.state = State::Cheer(t);
                }
            }
        }
        if self.time <= 0.0 { self.phase.finish("Time's up!"); }
    }

    // ------------------------------------------------------------ drawing

    /// Where the penguin is drawn (x, ground y, height above ground).
    fn me_pos(&self) -> (f32, f32, f32) {
        match self.state {
            State::Hop { fx, fy, row, x, lock, t } => {
                let tx = match lock { Some((i, off)) => self.lanes[row - 1].floes[i].x + off, None => x };
                let gx = fx + (tx - fx) * t;
                let gy = fy + (row_y(row) - fy) * t;
                (gx, gy, (t * core::f32::consts::PI).sin() * 34.0)
            }
            _ => (self.x, row_y(self.row), 0.0),
        }
    }

    fn draw_floe(&self, f: &Floe, y: f32, t: f32) {
        if f.sunk > 0.0 {
            // ripples where a floe sank
            let k = (t * 1.5) % 1.0;
            fill_a(0xffffff, 0.35 * (1.0 - k));
            ell(f.x, y + 4.0, f.w * 0.3 + k * 20.0, 8.0 + k * 4.0);
            return;
        }
        let shake = if f.crack > 0.0 { (t * 50.0).sin() * f.crack * 2.0 } else { 0.0 };
        let x = f.x + shake;
        let y = y + (t * 2.0 + f.x * 0.013).sin() * 1.5;
        let r = f.w / 2.0;
        fill_a(0x1d5f9a, 0.45);
        ell(x + 4.0, y + 12.0, r + 4.0, 17.0);
        stroke(INK, 2.5);
        fill(if f.cracked { 0x9cb6cc } else { 0x9fd0f2 });
        ell_s(x, y + 7.0, r, 18.0);
        fill(if f.cracked { 0xdde7ef } else { 0xf6fcff });
        ell_s(x, y, r, 17.0);
        fill_a(0xffffff, 0.9);
        ell(x - r * 0.3, y - 6.0, r * 0.25, 4.0);
        if f.cracked {
            let k = (f.crack / CRACK_TIME).min(1.0);
            stroke(0x5c7891, 2.0 + k * 1.5);
            line(x - r * 0.45, y - 6.0, x - r * 0.1, y + 2.0);
            line(x - r * 0.1, y + 2.0, x + r * 0.15, y - 5.0);
            line(x + r * 0.15, y - 5.0, x + r * 0.4, y + 6.0);
            if k > 0.0 {
                line(x - r * 0.1, y + 2.0, x - r * 0.2, y + 12.0);
                line(x + r * 0.15, y - 5.0, x + r * 0.25, y - 13.0 + 4.0 * (1.0 - k));
            }
        }
        if f.fish {
            let fx = x + r * 0.45;
            let fy = y - 2.0 + (t * 6.0 + f.x).sin() * 1.5;
            stroke(INK, 2.0);
            fill(0x4fb0e8);
            poly_s(&[(fx + 8.0, fy), (fx + 18.0, fy - 7.0), (fx + 18.0, fy + 7.0)]);
            ell_s(fx, fy, 12.0, 6.5);
            fill(INK);
            circ(fx - 6.0, fy - 1.5, 1.6);
        }
    }

    fn draw_banks(&self, t: f32) {
        // far bank
        fill(0xeef6ff);
        rect(-20.0, -20.0, 1000.0, 160.0);
        for i in 0..14 {
            ell(i as f32 * 76.0, 140.0, 46.0, 14.0);
        }
        for (x, s) in [(70.0, 0.55), (150.0, 0.45), (820.0, 0.5), (900.0, 0.6)] {
            pine(x, 96.0, s);
        }
        // goal flags at both ends of the far bank
        for x in [240.0, 720.0] {
            stroke(INK, 3.0);
            line(x, 128.0, x, 76.0);
            fill(0x3fae5a);
            stroke(INK, 2.0);
            let w = (t * 5.0 + x).sin() * 3.0;
            poly_s(&[(x, 76.0), (x + 28.0, 84.0 + w), (x, 94.0)]);
        }
        // near bank
        fill(0xeef6ff);
        rect(-20.0, 520.0, 1000.0, 100.0);
        for i in 0..14 {
            ell(i as f32 * 76.0 + 38.0, 520.0, 46.0, 12.0);
        }
        fill(0xd6e7f7);
        for i in 0..6 {
            ell(80.0 + i as f32 * 170.0, 584.0, 40.0, 6.0);
        }
    }

    fn draw_target(&self) {
        if !matches!(self.state, State::Stand) || !self.phase.playing() { return; }
        let m = self.mouse;
        if m.1 < 52.0 || m.1 > 600.0 { return; }
        let row = row_at(m.1);
        if (row as i32 - self.row as i32).abs() > 1 || (m.0 - self.x).abs() > REACH { return; }
        if row == self.row && (m.0 - self.x).abs() < 12.0 { return; }
        let y = row_y(row);
        let safe = row == 0 || row == FAR || self.lanes[row - 1].at(m.0, 14.0, 0.0).is_some();
        let col = if safe { 0x3fae5a } else { 0xe0483e };
        fill_a(col, 0.3);
        stroke(col, 3.0);
        ell_s(m.0, y + 2.0, 26.0, 11.0);
        if !safe {
            stroke(col, 3.0);
            line(m.0 - 7.0, y - 3.0, m.0 + 7.0, y + 7.0);
            line(m.0 + 7.0, y - 3.0, m.0 - 7.0, y + 7.0);
        }
    }

    fn render(&self, look: Look, t: f32) {
        self.fx.begin_shake(t);
        fill(0x3d8fd1);
        rect(-20.0, -20.0, 1000.0, 640.0);
        // drifting ripples show which way each lane flows
        for (l, lane) in self.lanes.iter().enumerate() {
            let y = row_y(l + 1);
            fill_a(0x6fb2e6, 0.6);
            for i in 0..6 {
                let x = (i as f32 * 190.0 + lane.speed * t * 0.6).rem_euclid(1140.0) - 90.0;
                rrect(x, y + 24.0, 46.0, 4.0, 2.0);
            }
        }
        self.draw_banks(t);
        for (l, lane) in self.lanes.iter().enumerate() {
            let y = row_y(l + 1);
            for f in &lane.floes {
                if f.x + f.w / 2.0 < -10.0 || f.x - f.w / 2.0 > 970.0 { continue; }
                self.draw_floe(f, y, t);
            }
        }
        self.draw_target();
        let (x, gy, h) = self.me_pos();
        match self.state {
            State::Splash(st) => {
                let k = (st / 1.1).min(1.0);
                stroke_a(0xffffff, 1.0 - k, 3.0);
                fill_a(0xffffff, 0.0);
                ell_s(x, gy + 4.0, 14.0 + k * 40.0, 5.0 + k * 14.0);
                fill_a(0xffffff, 0.8 * (1.0 - k));
                circ(x - 6.0, gy - 6.0 - k * 20.0, 4.0);
                circ(x + 8.0, gy - 12.0 - k * 26.0, 3.0);
            }
            _ => {
                if h > 0.0 {
                    fill_a(0x0b2540, 0.25);
                    ell(x, gy + 2.0, 18.0, 6.0);
                }
                let (anim, at) = if let State::Cheer(ct) = self.state { (Anim::Dance, ct) } else { (Anim::Idle, 0.0) };
                draw_body(x, gy + 4.0 - h, 0.62, look.color, look.hat, self.facing, 0.0, false, anim, at);
                let danger = self.on.is_some() && (self.x < 110.0 || self.x > 850.0);
                let cracking = match self.on {
                    Some((i, _)) if self.row >= 1 => self.lanes[self.row - 1].floes[i].crack > 0.0,
                    _ => false,
                };
                if (danger || cracking) && ((t * 6.0) as i32) % 2 == 0 {
                    pill("!", x, gy - 74.0, 16.0, 0xe0483e, 0xffffff, 1.0);
                }
            }
        }
        self.fx.draw();
        restore();
        self.fx.draw_flash();
        hud(&format!("Coins: {}", self.coins), &format!("Time: {}", self.time.max(0.0).ceil() as i32), self.lives);
        pill(&format!("Crossing {}", self.crossings + 1), 560.0, 28.0, 14.0, 0x16263a, 0xffffff, 0.55);
        if self.time < 6.0 && self.phase.playing() {
            alpha(0.6 + 0.4 * (t * 8.0).sin());
            outlined(&format!("{}", self.time.ceil() as i32), 700.0, 28.0, 30.0, 0xffd23f);
            alpha(1.0);
        }
        if self.phase.show_hint() {
            hint("Click a floe (or use the arrow keys) to hop across to the far bank!");
        }
        self.phase.draw();
    }
}

impl Minigame for FloeGame {
    fn title(&self) -> &'static str { "Floe Hop" }
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input) { self.step(dt, rng, inp); }
    fn draw(&self, look: Look, t: f32) { self.render(look, t) }
    fn done(&self) -> bool { self.phase.done() }
    fn coins(&self) -> u32 { self.coins }
}
