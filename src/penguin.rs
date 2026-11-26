//! Penguin avatars: movement, speech bubbles and drawing.
use crate::gfx::*;

pub const COLORS: [u32; 10] = [
    0x2f6fde, 0xe0483e, 0x3fae5a, 0x2a3445, 0xf08a24, 0x8e52c7, 0xf06fa8, 0x1fb5b0, 0xe8c22e, 0x8a5a3c,
];
/// (name, price in coins)
pub const HATS: [(&str, u32); 5] =
    [("No hat", 0), ("Beanie", 40), ("Party", 100), ("Top hat", 220), ("Crown", 450)];

#[derive(Clone, Copy, PartialEq)]
pub enum Anim { Idle, Wave, Dance }

pub struct Penguin {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub tx: f32,
    pub ty: f32,
    pub color: u32,
    pub hat: u8,
    pub facing: f32,
    pub walk: f32,
    pub moving: bool,
    pub anim: Anim,
    pub anim_t: f32,
    pub bubble: String,
    pub bubble_t: f32,
    pub emote: u8,
    pub emote_t: f32,
    // NPC brain timers
    pub think: f32,
    pub talk: f32,
}

impl Penguin {
    pub fn new(name: &str, x: f32, y: f32, color: u32, hat: u8) -> Self {
        Penguin {
            name: name.to_string(), x, y, tx: x, ty: y, color, hat, facing: 1.0, walk: 0.0,
            moving: false, anim: Anim::Idle, anim_t: 0.0, bubble: String::new(), bubble_t: 0.0,
            emote: 0, emote_t: 0.0, think: 1.0, talk: 4.0,
        }
    }

    pub fn go(&mut self, x: f32, y: f32) {
        self.tx = x;
        self.ty = y;
        self.anim = Anim::Idle;
    }

    pub fn place(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.tx = x;
        self.ty = y;
        self.moving = false;
    }

    pub fn say(&mut self, s: &str) {
        self.bubble = s.to_string();
        self.bubble_t = 3.0 + s.len() as f32 * 0.06;
        self.emote_t = 0.0;
    }

    pub fn emote(&mut self, e: u8) {
        self.emote = e;
        self.emote_t = 2.5;
        self.bubble_t = 0.0;
    }

    pub fn play(&mut self, a: Anim) {
        self.anim = a;
        self.anim_t = 0.0;
        self.tx = self.x;
        self.ty = self.y;
    }

    /// Returns true on the frame the penguin reaches its target.
    pub fn update(&mut self, dt: f32) -> bool {
        self.bubble_t = (self.bubble_t - dt).max(0.0);
        self.emote_t = (self.emote_t - dt).max(0.0);
        if self.anim != Anim::Idle {
            self.anim_t += dt;
            let limit = if self.anim == Anim::Wave { 1.8 } else { 4.0 };
            if self.anim_t > limit { self.anim = Anim::Idle; }
        }
        let (dx, dy) = (self.tx - self.x, self.ty - self.y);
        let d = (dx * dx + dy * dy).sqrt();
        if d < 0.5 {
            let arrived = self.moving;
            self.moving = false;
            return arrived;
        }
        let step = 190.0 * dt;
        self.moving = true;
        self.walk += dt;
        if dx.abs() > 1.0 { self.facing = dx.signum(); }
        if step >= d {
            self.x = self.tx;
            self.y = self.ty;
        } else {
            self.x += dx / d * step;
            self.y += dy / d * step;
        }
        false
    }

    pub fn draw(&self) {
        draw_body(self.x, self.y, 1.0, self.color, self.hat, self.facing, self.walk, self.moving, self.anim, self.anim_t);
    }

    /// Name tag, speech bubble and emote; drawn above everything in the room.
    pub fn draw_tags(&self, is_me: bool) {
        pill(&self.name, self.x, self.y + 16.0, 12.0, 0xffffff, if is_me { 0x1c5fc4 } else { INK }, 0.8);
        let top = self.y - if self.hat > 0 { 122.0 } else { 100.0 };
        if self.bubble_t > 0.0 {
            let lines = wrap(&self.bubble, 26);
            let w = lines.iter().map(|l| text_w(l, 14.0, false)).fold(30.0, f32::max) + 24.0;
            let h = lines.len() as f32 * 18.0 + 14.0;
            let x = (self.x - w / 2.0).clamp(6.0, 954.0 - w);
            let y = (top - h).max(6.0);
            alpha(self.bubble_t.min(0.4) / 0.4);
            fill(0xffffff);
            stroke(INK, 2.0);
            rrect_s(x, y, w, h, 12.0);
            poly(&[(self.x - 7.0, y + h - 1.5), (self.x + 7.0, y + h - 1.5), (self.x, y + h + 9.0)]);
            line(self.x - 7.0, y + h, self.x, y + h + 9.0);
            line(self.x + 7.0, y + h, self.x, y + h + 9.0);
            fill(INK);
            for (i, l) in lines.iter().enumerate() {
                text(l, x + w / 2.0, y + 17.0 + i as f32 * 18.0, 14.0, C, false);
            }
            alpha(1.0);
        } else if self.emote_t > 0.0 {
            let (x, y) = (self.x, top - 24.0);
            alpha(self.emote_t.min(0.4) / 0.4);
            fill(0xffffff);
            stroke(INK, 2.0);
            circ_s(x, y, 22.0);
            draw_emote(self.emote, x, y);
            alpha(1.0);
        }
    }
}

pub fn draw_emote(e: u8, x: f32, y: f32) {
    if e == 2 {
        fill(0xe8456b);
        heart(x, y - 2.0, 9.0);
    } else {
        fill(0xffd23f);
        stroke(INK, 2.0);
        circ_s(x, y, 14.0);
        fill(INK);
        circ(x - 5.0, y - 3.0, 2.2);
        circ(x + 5.0, y - 3.0, 2.2);
        begin();
        move_to(x - 7.0, y + 3.0);
        quad_to(x, y + 11.0, x + 7.0, y + 3.0);
        paint(STROKE);
    }
}

fn wrap(s: &str, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        if !cur.is_empty() && cur.chars().count() + word.chars().count() + 1 > max {
            lines.push(core::mem::take(&mut cur));
        }
        if !cur.is_empty() { cur.push(' '); }
        cur.push_str(word);
    }
    if !cur.is_empty() { lines.push(cur); }
    lines
}

#[allow(clippy::too_many_arguments)]
pub fn draw_body(x: f32, y: f32, s: f32, color: u32, hat: u8, facing: f32, walk: f32, moving: bool, anim: Anim, at: f32) {
    let dark = shade(color, 0.72);
    let beak = 0xf59a23;
    let beak_dark = 0x9a5a10;
    save();
    translate(x, y);
    scale(s, s);
    fill_a(0x0b2540, 0.16);
    ell(0.0, 0.0, 29.0, 8.0);

    let mut bob = 0.0;
    let mut face = facing;
    let swing = (walk * 12.0).sin();
    if moving { bob = -swing.abs() * 3.0; }
    if anim == Anim::Dance {
        bob = -(at * 9.0).sin().abs() * 10.0;
        face = if ((at * 3.0) as i32) % 2 == 0 { 1.0 } else { -1.0 };
    }
    let step = if moving { swing * 4.0 } else { 0.0 };
    fill(beak);
    stroke(beak_dark, 2.0);
    ell_s(-11.0 + step, -3.0, 11.0, 5.5);
    ell_s(11.0 - step, -3.0, 11.0, 5.5);

    translate(0.0, bob);
    if moving { rotate(swing * 0.05); }
    stroke(INK, 2.5);
    fill(dark);
    // flippers
    match anim {
        Anim::Dance => {
            ell_rs(-31.0, -52.0, 7.0, 18.0, -0.7);
            ell_rs(31.0, -52.0, 7.0, 18.0, 0.7);
        }
        Anim::Wave => {
            ell_rs(-26.0, -36.0, 7.0, 18.0, 0.35);
            ell_rs(31.0, -54.0, 7.0, 18.0, 0.65 + (at * 11.0).sin() * 0.4);
        }
        Anim::Idle => {
            ell_rs(-26.0, -36.0, 7.0, 18.0, 0.35);
            ell_rs(26.0, -36.0, 7.0, 18.0, -0.35);
        }
    }
    fill(color);
    ell_s(0.0, -34.0, 26.0, 31.0);
    ell_s(0.0, -64.0, 21.0, 19.0);
    ell(0.0, -50.0, 18.5, 9.0); // hide the seam between head and body
    fill(0xffffff);
    ell(face * 2.0, -29.0, 18.0, 22.0);
    let fx = face * 4.0;
    ell(fx - 7.0, -65.0, 7.5, 8.5);
    ell(fx + 7.0, -65.0, 7.5, 8.5);
    fill(INK);
    ell(fx - 6.0 + face, -65.0, 2.8, 3.8);
    ell(fx + 6.0 + face, -65.0, 2.8, 3.8);
    fill(beak);
    stroke(beak_dark, 1.5);
    ell_s(fx, -56.5, 8.0, 4.5);
    draw_hat(hat, fx * 0.3);
    restore();
}

/// Draws a hat in penguin-local coordinates (head top is around y = -82).
fn draw_hat(hat: u8, ox: f32) {
    stroke(INK, 2.0);
    match hat {
        1 => {
            fill(0xe0483e);
            begin();
            move_to(ox - 19.0, -74.0);
            quad_to(ox - 19.0, -101.0, ox, -101.0);
            quad_to(ox + 19.0, -101.0, ox + 19.0, -74.0);
            close();
            paint(BOTH);
            fill(0xffffff);
            rrect_s(ox - 21.0, -80.0, 42.0, 9.0, 4.0);
            circ_s(ox, -103.0, 5.5);
        }
        2 => {
            fill(0xf06fa8);
            poly_s(&[(ox - 13.0, -79.0), (ox + 13.0, -79.0), (ox, -114.0)]);
            fill(0x39c5e8);
            circ(ox - 3.0, -88.0, 2.5);
            circ(ox + 3.0, -97.0, 2.2);
            fill(0xffd23f);
            circ_s(ox, -115.0, 5.0);
        }
        3 => {
            fill(0x222a36);
            rrect_s(ox - 15.0, -111.0, 30.0, 30.0, 3.0);
            rrect_s(ox - 23.0, -85.0, 46.0, 7.0, 3.0);
            fill(0xe0483e);
            rect(ox - 14.0, -92.0, 28.0, 5.0);
        }
        4 => {
            fill(0xffd23f);
            poly_s(&[
                (ox - 17.0, -78.0), (ox - 17.0, -100.0), (ox - 8.0, -89.0), (ox, -104.0),
                (ox + 8.0, -89.0), (ox + 17.0, -100.0), (ox + 17.0, -78.0),
            ]);
            fill(0xe0483e);
            circ(ox, -85.0, 3.2);
            fill(0x39c5e8);
            circ(ox - 10.0, -84.0, 2.2);
            circ(ox + 10.0, -84.0, 2.2);
        }
        _ => {}
    }
}
