//! Cocoa Rush: run the cafe counter. Each customer thinks of a drink (mug
//! size, cocoa flavour, toppings); build it from the ingredient buttons and
//! hit Serve before their patience runs out.
use super::{hint, hud, outlined, Fx, Input, Look, Minigame, Phase};
use crate::gfx::*;
use crate::penguin::{draw_body, draw_emote, Anim, COLORS};
use crate::Rng;

const LENGTH: f32 = 60.0;
/// Cocoa flavours: (label, drink colour).
const FLAVS: [(&str, u32); 3] = [("Choco", 0x7a4a2a), ("Mint", 0x4fbf8a), ("Berry", 0xe0628f)];
const TOPS: [&str; 3] = ["Mallows", "Cream", "Cinnamon"];
const BTN_Y: f32 = 432.0;
const BTN_W: f32 = 84.0;
const BTN_H: f32 = 98.0;
const SERVE: (f32, f32, f32, f32) = (832.0, 432.0, 114.0, 60.0);
const REDO: (f32, f32, f32, f32) = (832.0, 502.0, 114.0, 30.0);
/// Where the drink being made sits on the counter.
const CUP_X: f32 = 410.0;
const COUNTER_Y: f32 = 300.0;
const FLOOR_Y: f32 = 376.0;

#[derive(Clone, Copy, PartialEq)]
struct Drink {
    /// 0 = no mug yet, 1 = small, 2 = big.
    size: u8,
    /// 0 = empty, 1.. = index into FLAVS + 1.
    flav: u8,
    /// Bitmask over TOPS.
    tops: u8,
}

const EMPTY: Drink = Drink { size: 0, flav: 0, tops: 0 };

struct Cust {
    x: f32,
    color: u32,
    hat: u8,
    order: Drink,
    patience: f32,
    max: f32,
    walk: f32,
    puff: f32,
}

struct Leaver { x: f32, color: u32, hat: u8, happy: bool, t: f32, walk: f32 }

pub struct CocoaGame {
    queue: Vec<Cust>,
    leaving: Vec<Leaver>,
    cup: Drink,
    /// Drink sliding over to the customer after Serve (drink, seconds).
    slide: Option<(Drink, f32)>,
    time: f32,
    lives: i32,
    coins: u32,
    served: u32,
    streak: u32,
    mouse: (f32, f32),
    /// Short message under the buttons ("Pick a mug first!").
    msg: (&'static str, f32),
    /// Button press flash (index, seconds).
    press: (usize, f32),
    barista_t: f32,
    phase: Phase,
    fx: Fx,
}

fn btn_rect(i: usize) -> (f32, f32, f32, f32) {
    let group = if i < 2 { 0.0 } else if i < 5 { 1.0 } else { 2.0 };
    (22.0 + i as f32 * (BTN_W + 10.0) + group * 22.0, BTN_Y, BTN_W, BTN_H)
}

fn slot_x(i: usize) -> f32 { 650.0 + i as f32 * 108.0 }

impl CocoaGame {
    pub fn new() -> Self {
        CocoaGame {
            queue: Vec::new(), leaving: Vec::new(), cup: EMPTY, slide: None, time: LENGTH, lives: 3, coins: 0,
            served: 0, streak: 0, mouse: (0.0, 0.0), msg: ("", 0.0), press: (0, 0.0), barista_t: 9.0,
            phase: Phase::new(), fx: Fx::new(),
        }
    }

    fn prog(&self) -> f32 { (1.0 - self.time / LENGTH).clamp(0.0, 1.0) }

    fn new_customer(&self, rng: &mut Rng, x: f32) -> Cust {
        let prog = self.prog();
        let n = self.served as usize + self.queue.len();
        let ntops = if n < 2 { rng.pick(2) } else if prog < 0.4 { 1 + rng.pick(2) } else { 1 + rng.pick(3) };
        let mut tops = 0u8;
        while (tops.count_ones() as usize) < ntops { tops |= 1 << rng.pick(3); }
        let order = Drink { size: 1 + rng.pick(2) as u8, flav: 1 + rng.pick(3) as u8, tops };
        // Patience shrinks from ~16s to ~8s over the shift.
        let max = 16.0 - 8.0 * prog + ntops as f32 * 1.0;
        Cust { x, color: COLORS[rng.pick(COLORS.len())], hat: rng.pick(5) as u8, order, patience: max, max, walk: 0.0, puff: 0.0 }
    }

    fn say(&mut self, s: &'static str) { self.msg = (s, 1.6); }

    fn front_leaves(&mut self, happy: bool) {
        if self.queue.is_empty() { return; }
        let c = self.queue.remove(0);
        self.leaving.push(Leaver { x: c.x, color: c.color, hat: c.hat, happy, t: 0.0, walk: 0.0 });
    }

    fn click(&mut self, rng: &mut Rng, p: (f32, f32)) {
        for i in 0..8 {
            if !inside(p, btn_rect(i)) { continue; }
            self.press = (i, 0.15);
            if i < 2 {
                self.cup = Drink { size: i as u8 + 1, flav: self.cup.flav, tops: self.cup.tops };
            } else if self.cup.size == 0 {
                self.say("Pick a mug size first!");
            } else if i < 5 {
                self.cup.flav = (i - 1) as u8;
                self.fx.burst(rng, CUP_X, COUNTER_Y - 40.0, FLAVS[i - 2].1, 8, 160.0, 300.0, 4.0);
            } else {
                let bit = 1 << (i - 5);
                if self.cup.flav == 0 {
                    self.say("Pour the cocoa first!");
                } else {
                    self.cup.tops ^= bit;
                }
            }
            return;
        }
        if inside(p, REDO) {
            self.cup = EMPTY;
            self.press = (9, 0.15);
            return;
        }
        if inside(p, SERVE) {
            self.press = (8, 0.15);
            self.serve(rng);
        }
    }

    fn serve(&mut self, rng: &mut Rng) {
        if self.cup.size == 0 || self.cup.flav == 0 {
            self.say("Make a drink first!");
            return;
        }
        let Some(c) = self.queue.first() else { return };
        if c.x > slot_x(0) + 30.0 {
            self.say("Wait for the customer!");
            return;
        }
        let (cx, frac, order) = (c.x, c.patience / c.max, c.order);
        self.slide = Some((self.cup, 0.0));
        self.barista_t = 0.0;
        if self.cup == order {
            self.served += 1;
            self.streak += 1;
            let tip = (frac * 2.0).ceil() as u32;
            let mut earned = 2 + order.tops.count_ones() + tip;
            let mut label = format!("+{} coins", earned);
            if self.streak % 3 == 0 {
                earned += 2;
                label = format!("+{} coins  Streak!", earned);
            }
            self.coins += earned;
            self.fx.pop(cx + 20.0, 322.0, &label, 0xffd23f);
            self.fx.burst(rng, cx, 260.0, 0xffd23f, 14, 260.0, 300.0, 4.5);
            self.fx.burst(rng, cx, 260.0, 0xf06fa8, 6, 200.0, 300.0, 4.0);
            self.front_leaves(true);
        } else {
            self.lives -= 1;
            self.streak = 0;
            self.fx.hit();
            self.fx.pop(cx + 20.0, 322.0, "Wrong drink!", 0xff6b6b);
            self.front_leaves(false);
        }
        self.cup = EMPTY;
    }

    fn step(&mut self, dt: f32, rng: &mut Rng, inp: &Input) {
        self.phase.tick(dt);
        self.fx.update(dt);
        self.mouse = inp.mouse;
        self.msg.1 = (self.msg.1 - dt).max(0.0);
        self.press.1 = (self.press.1 - dt).max(0.0);
        self.barista_t += dt;
        if let Some((_, t)) = &mut self.slide {
            *t += dt;
            if *t > 0.45 { self.slide = None; }
        }
        for l in self.leaving.iter_mut() {
            l.t += dt;
            l.x += 170.0 * dt;
            l.walk += dt;
        }
        self.leaving.retain(|l| l.x < 1040.0);
        // customers shuffle forward to their slot
        for (i, c) in self.queue.iter_mut().enumerate() {
            let tx = slot_x(i);
            if c.x > tx {
                c.x = (c.x - 190.0 * dt).max(tx);
                c.walk += dt;
            }
        }
        if self.phase.ended() { return; }
        if self.phase.t > 0.4 && self.queue.len() < 3 {
            let x = self.queue.last().map_or(slot_x(0) + 340.0, |c| c.x + 150.0).max(1000.0);
            let c = self.new_customer(rng, x);
            self.queue.push(c);
        }
        if !self.phase.playing() { return; }
        self.time -= dt;
        if let Some(p) = inp.click { self.click(rng, p); }
        // only the customer at the counter loses patience
        let mut walked_off = false;
        if let Some(c) = self.queue.first_mut() {
            if c.x <= slot_x(0) + 1.0 {
                c.patience -= dt;
                c.puff += dt;
                if c.patience <= 0.0 { walked_off = true; }
            }
        }
        if walked_off {
            let x = self.queue[0].x;
            self.lives -= 1;
            self.streak = 0;
            self.fx.hit();
            self.fx.pop(x + 20.0, 322.0, "Too slow!", 0xff6b6b);
            self.front_leaves(false);
            self.cup = EMPTY;
        }
        if self.lives <= 0 {
            self.phase.finish("Out of hearts!");
        } else if self.time <= 0.0 {
            self.phase.finish("Closing time!");
        }
    }

    // ------------------------------------------------------------ drawing

    fn draw_room(&self, t: f32) {
        // back wall with stripes
        fill(0xf3d9b1);
        rect(-20.0, -20.0, 1000.0, 400.0);
        fill(0xeccb9c);
        for i in 0..14 {
            rect(i as f32 * 76.0 - 10.0, 0.0, 34.0, 330.0);
        }
        // window with falling snow
        fill(0x9fd3f5);
        stroke(INK, 2.5);
        rrect_s(600.0, 60.0, 240.0, 120.0, 10.0);
        fill(0xffffff);
        for i in 0..9 {
            let x = 612.0 + (i as f32 * 53.0) % 220.0;
            let y = 66.0 + ((t * 22.0 + i as f32 * 37.0) % 108.0);
            circ(x, y, 3.0);
        }
        stroke(0x8a5a3c, 5.0);
        line(720.0, 62.0, 720.0, 178.0);
        line(602.0, 120.0, 838.0, 120.0);
        // menu board
        fill(0x2d3b33);
        stroke(0x8a5a3c, 5.0);
        rrect_s(40.0, 112.0, 200.0, 96.0, 8.0);
        fill(0xffffff);
        text("COCOA", 140.0, 134.0, 20.0, C, true);
        for (i, f) in FLAVS.iter().enumerate() {
            fill(f.1);
            circ(80.0 + i as f32 * 60.0, 166.0, 12.0);
            fill(0xffffff);
            text(f.0, 80.0 + i as f32 * 60.0, 192.0, 12.0, C, false);
        }
        // floor on the customer side
        fill(0xb7835a);
        rect(-20.0, 330.0, 1000.0, 70.0);
        fill(0xa8744d);
        for i in 0..12 {
            rect(i as f32 * 90.0, 330.0, 4.0, 70.0);
        }
    }

    fn draw_counter(&self) {
        // the barista (you) behind the counter
        fill(0x8a5a3c);
        stroke(INK, 2.5);
        rrect_s(-20.0, COUNTER_Y - 14.0, 600.0, 18.0, 6.0);
        fill(0xa86f45);
        rrect_s(-20.0, COUNTER_Y + 4.0, 600.0, 96.0, 4.0);
        fill(0x96603a);
        for i in 0..6 {
            rrect(10.0 + i as f32 * 96.0, COUNTER_Y + 18.0, 80.0, 68.0, 6.0);
        }
        // cocoa machine
        fill(0xc9d3de);
        stroke(INK, 2.5);
        rrect_s(250.0, COUNTER_Y - 104.0, 74.0, 92.0, 10.0);
        fill(0x7a4a2a);
        rrect_s(262.0, COUNTER_Y - 92.0, 50.0, 26.0, 5.0);
        fill(0xe0483e);
        circ_s(287.0, COUNTER_Y - 48.0, 7.0);
    }

    fn draw_bubble(&self, c: &Cust, t: f32) {
        let items = order_items(c.order);
        let n = items.len() as f32;
        let w = n * 50.0 + 20.0;
        let h = 96.0;
        let x = (c.x - w / 2.0).clamp(450.0, 950.0 - w);
        let y = 116.0;
        let angry = c.patience / c.max < 0.3;
        let wob = if angry { (t * 30.0).sin() * 1.5 } else { 0.0 };
        fill(0xffffff);
        stroke(INK, 2.5);
        rrect_s(x + wob, y, w, h, 18.0);
        circ_s(c.x - 6.0, y + h + 12.0, 7.0);
        circ_s(c.x - 2.0, y + h + 26.0, 4.5);
        for (i, it) in items.iter().enumerate() {
            let ix = x + wob + 35.0 + i as f32 * 50.0;
            let iy = y + 38.0;
            draw_item(*it, ix, iy, 0.8);
            if has_item(self.cup, *it) {
                fill(0x3fae5a);
                stroke(0xffffff, 2.0);
                circ_s(ix + 16.0, iy - 20.0, 9.0);
                stroke(0xffffff, 3.0);
                line(ix + 11.5, iy - 20.0, ix + 15.0, iy - 16.5);
                line(ix + 15.0, iy - 16.5, ix + 21.0, iy - 24.0);
            }
        }
        // patience bar
        let f = (c.patience / c.max).clamp(0.0, 1.0);
        fill(0xe3e8ef);
        rrect(x + 14.0, y + h - 22.0, w - 28.0, 10.0, 5.0);
        fill(if f > 0.6 { 0x3fae5a } else if f > 0.3 { 0xf0b323 } else { 0xe0483e });
        rrect(x + 14.0, y + h - 22.0, ((w - 28.0) * f).max(10.0), 10.0, 5.0);
    }

    fn draw_customers(&self) {
        for (i, c) in self.queue.iter().enumerate().rev() {
            let moving = c.x > slot_x(i) + 0.5;
            draw_body(c.x, FLOOR_Y, 1.0, c.color, c.hat, -1.0, c.walk, moving, Anim::Idle, 0.0);
            if i == 0 && !moving && c.patience / c.max < 0.3 {
                // grumpy steam puffs
                let k = (c.puff * 1.5) % 1.0;
                fill_a(0x9aa7b8, 1.0 - k);
                circ(c.x + 26.0, FLOOR_Y - 92.0 - k * 26.0, 6.0 + k * 6.0);
                circ(c.x - 24.0, FLOOR_Y - 96.0 - ((k + 0.5) % 1.0) * 26.0, 5.0 + k * 4.0);
            }
        }
        for l in &self.leaving {
            let a = (1.0 - (l.x - 900.0) / 140.0).clamp(0.0, 1.0);
            alpha(a);
            draw_body(l.x, FLOOR_Y + 14.0, 1.0, l.color, l.hat, 1.0, l.walk, true, Anim::Idle, 0.0);
            let top = FLOOR_Y + 14.0 - if l.hat > 0 { 122.0 } else { 100.0 };
            fill(0xffffff);
            stroke(INK, 2.0);
            circ_s(l.x, top - 8.0, 20.0);
            if l.happy {
                draw_emote(2, l.x, top - 8.0);
            } else {
                // frowny face
                fill(0xffd23f);
                stroke(INK, 2.0);
                circ_s(l.x, top - 8.0, 13.0);
                fill(INK);
                circ(l.x - 4.5, top - 11.0, 2.0);
                circ(l.x + 4.5, top - 11.0, 2.0);
                begin();
                move_to(l.x - 6.0, top - 1.0);
                quad_to(l.x, top - 7.0, l.x + 6.0, top - 1.0);
                paint(STROKE);
            }
            alpha(1.0);
        }
    }

    fn draw_panel(&self, t: f32) {
        fill(0x5b3a24);
        rect(-20.0, 400.0, 1000.0, 220.0);
        fill(0x6d4630);
        rect(-20.0, 400.0, 1000.0, 8.0);
        let heads = [("Mug", 0usize, 2usize), ("Cocoa", 2, 5), ("Toppings", 5, 8)];
        for (label, a, b) in heads {
            let r0 = btn_rect(a);
            let r1 = btn_rect(b - 1);
            fill(0xffe3b8);
            text(label, (r0.0 + r1.0 + r1.2) / 2.0, 420.0, 15.0, C, true);
        }
        for i in 0..8 {
            let r = btn_rect(i);
            let hot = inside(self.mouse, r);
            let pressed = self.press.0 == i && self.press.1 > 0.0;
            let on = match i {
                0 | 1 => self.cup.size == i as u8 + 1,
                2..=4 => self.cup.flav == (i - 1) as u8,
                _ => self.cup.tops & (1 << (i - 5)) != 0,
            };
            let dy = if pressed { 3.0 } else { 0.0 };
            fill(0x3a2416);
            rrect(r.0, r.1 + 4.0, r.2, r.3, 12.0);
            fill(if on { 0xfff1c9 } else if hot { 0xfffaf0 } else { 0xf3e6d3 });
            stroke(if on { 0xf0b323 } else { INK }, if on { 4.0 } else { 2.5 });
            rrect_s(r.0, r.1 + dy, r.2, r.3, 12.0);
            let item = match i { 0 | 1 => Item::Mug(i as u8 + 1), 2..=4 => Item::Flav(i as u8 - 1), _ => Item::Top(i as u8 - 5) };
            draw_item(item, r.0 + r.2 / 2.0, r.1 + 40.0 + dy, 1.0);
            fill(INK);
            let label = match i { 0 => "Small", 1 => "Big", 2..=4 => FLAVS[i - 2].0, _ => TOPS[i - 5] };
            text(label, r.0 + r.2 / 2.0, r.1 + r.3 - 14.0 + dy, 14.0, C, true);
        }
        let ready = self.cup.size > 0 && self.cup.flav > 0;
        let pulse = if ready { 1.0 + 0.12 * (t * 6.0).sin() } else { 1.0 };
        button("Serve!", SERVE.0, SERVE.1, SERVE.2, SERVE.3, if ready { shade(0x3fae5a, pulse) } else { 0x8a9a8e }, inside(self.mouse, SERVE));
        button("Start over", REDO.0, REDO.1, REDO.2, REDO.3, 0xb86b3c, inside(self.mouse, REDO));
        if self.msg.1 > 0.0 {
            alpha(self.msg.1.min(0.3) / 0.3);
            pill(self.msg.0, 420.0, 566.0, 15.0, 0xe0483e, 0xffffff, 0.95);
            alpha(1.0);
        } else if self.streak >= 2 {
            pill(&format!("Streak: {} happy customers!", self.streak), 420.0, 566.0, 14.0, 0x1c5fc4, 0xffffff, 0.9);
        }
    }

    fn render(&self, look: Look, t: f32) {
        self.fx.begin_shake(t);
        self.draw_room(t);
        // barista: waves after serving a drink
        let (anim, at) = if self.phase.ended() && self.lives > 0 { (Anim::Dance, self.phase.t) } else if self.barista_t < 1.2 { (Anim::Wave, self.barista_t) } else { (Anim::Idle, 0.0) };
        draw_body(150.0, COUNTER_Y + 18.0, 1.0, look.color, look.hat, 1.0, 0.0, false, anim, at);
        self.draw_customers();
        self.draw_counter();
        // the drink being made
        if self.cup.size == 0 {
            fill_a(0xffffff, 0.5);
            stroke_a(INK, 0.4, 2.0);
            rrect_s(CUP_X - 30.0, COUNTER_Y - 52.0, 60.0, 46.0, 10.0);
            fill_a(INK, 0.5);
            text("?", CUP_X, COUNTER_Y - 28.0, 24.0, C, true);
        } else {
            draw_drink(self.cup, CUP_X, COUNTER_Y - 6.0, 1.35, t);
        }
        if let Some((d, st)) = self.slide {
            let k = (st / 0.45).min(1.0);
            let x = CUP_X + (slot_x(0) - 40.0 - CUP_X) * k;
            alpha(1.0 - k * k);
            draw_drink(d, x, COUNTER_Y - 6.0 - (k * 3.14).sin() * 30.0, 1.35, t);
            alpha(1.0);
        }
        if let Some(c) = self.queue.first() {
            if c.x <= slot_x(0) + 1.0 && !self.phase.ended() { self.draw_bubble(c, t); }
        }
        self.draw_panel(t);
        self.fx.draw();
        restore();
        self.fx.draw_flash();
        hud(&format!("Coins: {}", self.coins), &format!("Time: {}", self.time.max(0.0).ceil() as i32), self.lives);
        if self.time < 6.0 && self.phase.playing() {
            alpha(0.6 + 0.4 * (t * 8.0).sin());
            outlined(&format!("{}", self.time.ceil() as i32), 480.0, 80.0, 36.0, 0xffd23f);
            alpha(1.0);
        }
        if self.phase.show_hint() {
            hint("Make the drink in the thought bubble: mug, cocoa, toppings - then Serve!");
        }
        self.phase.draw();
    }
}

#[derive(Clone, Copy)]
enum Item { Mug(u8), Flav(u8), Top(u8) }

fn order_items(d: Drink) -> Vec<Item> {
    let mut v = vec![Item::Mug(d.size), Item::Flav(d.flav)];
    for b in 0..3 {
        if d.tops & (1 << b) != 0 { v.push(Item::Top(b)); }
    }
    v
}

fn has_item(cup: Drink, it: Item) -> bool {
    match it {
        Item::Mug(s) => cup.size == s,
        Item::Flav(f) => cup.flav == f,
        Item::Top(b) => cup.tops & (1 << b) != 0,
    }
}

/// Icon for one ingredient, centred on (x, y).
fn draw_item(it: Item, x: f32, y: f32, s: f32) {
    save();
    translate(x, y);
    scale(s, s);
    match it {
        Item::Mug(size) => {
            let h = if size == 1 { 24.0 } else { 40.0 };
            mug(0.0, h / 2.0, 30.0, h, 0x8a8f99);
        }
        Item::Flav(f) => {
            // a splash drop of cocoa
            fill(FLAVS[(f.max(1) - 1) as usize].1);
            stroke(INK, 2.5);
            begin();
            move_to(0.0, -20.0);
            quad_to(16.0, 2.0, 12.0, 10.0);
            quad_to(0.0, 24.0, -12.0, 10.0);
            quad_to(-16.0, 2.0, 0.0, -20.0);
            close();
            paint(BOTH);
            fill_a(0xffffff, 0.6);
            ell(-5.0, 4.0, 3.0, 6.0);
        }
        Item::Top(0) => marshmallows(0.0, 6.0),
        Item::Top(1) => cream(0.0, 12.0, 20.0),
        Item::Top(_) => cinnamon(0.0, 0.0),
    }
    restore();
}

fn mug(x: f32, bottom: f32, w: f32, h: f32, inside: u32) {
    stroke(INK, 9.0);
    begin();
    move_to(x + w / 2.0 - 2.0, bottom - h * 0.78);
    quad_to(x + w / 2.0 + 16.0, bottom - h * 0.5, x + w / 2.0 - 2.0, bottom - h * 0.22);
    paint(STROKE);
    stroke(0x39a0e8, 4.5);
    begin();
    move_to(x + w / 2.0 - 2.0, bottom - h * 0.78);
    quad_to(x + w / 2.0 + 16.0, bottom - h * 0.5, x + w / 2.0 - 2.0, bottom - h * 0.22);
    paint(STROKE);
    fill(0x39a0e8);
    stroke(INK, 2.5);
    rrect_s(x - w / 2.0, bottom - h, w, h, 7.0);
    fill_a(0xffffff, 0.35);
    rrect(x - w / 2.0 + 5.0, bottom - h + 8.0, 5.0, h - 16.0, 2.5);
    fill(inside);
    ell_s(x, bottom - h, w / 2.0, 5.5);
}

fn marshmallows(x: f32, y: f32) {
    stroke(INK, 2.0);
    fill(0xffffff);
    rrect_s(x - 15.0, y - 8.0, 13.0, 12.0, 4.0);
    fill(0xffd0e2);
    rrect_s(x + 2.0, y - 9.0, 13.0, 12.0, 4.0);
    fill(0xffffff);
    rrect_s(x - 6.0, y - 19.0, 13.0, 12.0, 4.0);
}

fn cream(x: f32, base: f32, r: f32) {
    fill(0xffffff);
    stroke(INK, 2.0);
    ell_s(x, base - 5.0, r, 9.0);
    ell_s(x, base - 14.0, r * 0.7, 8.0);
    ell_s(x + 1.0, base - 22.0, r * 0.4, 6.0);
}

fn cinnamon(x: f32, y: f32) {
    save();
    translate(x, y);
    rotate(0.45);
    fill(0xa0522d);
    stroke(INK, 2.0);
    rrect_s(-4.5, -20.0, 9.0, 40.0, 4.0);
    stroke(0x6e3517, 1.5);
    line(-1.0, -16.0, -1.0, 16.0);
    restore();
}

/// The assembled drink standing on `bottom`.
fn draw_drink(d: Drink, x: f32, bottom: f32, s: f32, t: f32) {
    save();
    translate(x, bottom);
    scale(s, s);
    let h = if d.size == 1 { 30.0 } else { 48.0 };
    let w = 40.0;
    if d.tops & 4 != 0 { cinnamon(8.0, -h - 8.0); }
    let inside = if d.flav > 0 { FLAVS[d.flav as usize - 1].1 } else { 0x8a8f99 };
    mug(0.0, 0.0, w, h, inside);
    let mut top = -h;
    if d.tops & 2 != 0 {
        cream(0.0, top + 2.0, 19.0);
        top -= 18.0;
    }
    if d.tops & 1 != 0 { marshmallows(-2.0, top + 4.0); }
    if d.flav > 0 {
        // steam
        stroke_a(0xffffff, 0.8, 3.0);
        for i in 0..2 {
            let ox = -8.0 + i as f32 * 14.0;
            let k = (t * 1.3 + i as f32 * 0.5) % 1.0;
            let y0 = top - 12.0 - k * 18.0;
            begin();
            move_to(ox, y0);
            quad_to(ox + 6.0, y0 - 6.0, ox, y0 - 12.0);
            paint(STROKE);
        }
    }
    restore();
}

impl Minigame for CocoaGame {
    fn title(&self) -> &'static str { "Cocoa Rush" }
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input) { self.step(dt, rng, inp); }
    fn draw(&self, look: Look, t: f32) { self.render(look, t) }
    fn done(&self) -> bool { self.phase.done() }
    fn coins(&self) -> u32 { self.coins }
}
