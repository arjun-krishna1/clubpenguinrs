//! The rooms of Waddle Cove: room data (exits, hotspots, props, residents,
//! small talk) lives here; each room's backdrop is painted in its own file.
//!
//! World graph (all reachable on foot):
//!
//! ```text
//!                 Frostpine Lodge
//!                       |
//!   Summit Slopes -- Pinewood Trail -- Glimmer Pond
//!         |             |
//!         +------ Snowdrift Plaza -- Icicle Harbor
//!                       |
//!                   Cocoa Cafe
//! ```
use crate::gfx::*;
use core::sync::atomic::{AtomicU32, Ordering};

mod cafe;
mod harbor;
mod lodge;
mod plaza;
mod pond;
mod props;
mod summit;
mod trail;

pub const PLAZA: usize = 0;
pub const CAFE: usize = 1;
pub const HARBOR: usize = 2;
pub const SUMMIT: usize = 3;
pub const TRAIL: usize = 4;
pub const LODGE: usize = 5;
pub const POND: usize = 6;
pub const COUNT: usize = 7;
pub const NAMES: [&str; COUNT] = [
    "Snowdrift Plaza", "Cocoa Cafe", "Icicle Harbor", "Summit Slopes",
    "Pinewood Trail", "Frostpine Lodge", "Glimmer Pond",
];
pub const SPAWN: [(f32, f32); COUNT] = [
    (480.0, 440.0), (480.0, 430.0), (220.0, 440.0), (700.0, 440.0),
    (480.0, 430.0), (330.0, 455.0), (300.0, 450.0),
];

#[derive(Clone, Copy)]
pub enum Act { None, Goto(usize, f32, f32), Wardrobe, Play(usize) }

pub struct Hotspot {
    pub rect: (f32, f32, f32, f32),
    pub label: &'static str,
    pub walk: (f32, f32),
    pub act: Act,
}

pub struct Prop { pub kind: u8, pub x: f32, pub y: f32 }
const fn p(kind: u8, x: f32, y: f32) -> Prop { Prop { kind, x, y } }
const TREE: u8 = 0;
const SNOWMAN: u8 = 1;
const LAMP: u8 = 2;
const TABLE: u8 = 3;
const CRATE: u8 = 4;
const PLANT: u8 = 5;
const BIG_TREE: u8 = 6;
const LANTERN: u8 = 7;
const CAMPFIRE: u8 = 8;
const LOG_SEAT: u8 = 9;
const CHAIR_RED: u8 = 10;
const CHAIR_GREEN: u8 = 11;
const LOG_PILE: u8 = 12;
const GAME_TABLE: u8 = 13;
const BENCH: u8 = 14;
const REEDS: u8 = 15;
const ROCK: u8 = 16;
const SMALL_TREE: u8 = 17;
const BUOY_POST: u8 = 18;

/// Walkable rectangle (x0, y0, x1, y1).
pub fn bounds(room: usize) -> (f32, f32, f32, f32) {
    match room {
        CAFE => (70.0, 335.0, 890.0, 525.0),
        LODGE => (70.0, 345.0, 890.0, 525.0),
        POND => (30.0, 362.0, 930.0, 525.0),
        _ => (30.0, 350.0, 930.0, 525.0),
    }
}

pub fn outdoors(room: usize) -> bool { room != CAFE && room != LODGE }

/// Edge exits are 64px strips at the screen edge.
const WEST: (f32, f32, f32, f32) = (0.0, 340.0, 64.0, 190.0);
const EAST: (f32, f32, f32, f32) = (896.0, 340.0, 64.0, 190.0);
/// The door mat of an interior.
const MAT: (f32, f32, f32, f32) = (420.0, 492.0, 120.0, 50.0);

pub fn hotspots(room: usize) -> Vec<Hotspot> {
    let h = |rect, label, walk, act| Hotspot { rect, label, walk, act };
    match room {
        PLAZA => vec![
            h((245.0, 250.0, 70.0, 92.0), "Go inside", (280.0, 354.0), Act::Goto(CAFE, 480.0, 440.0)),
            h((615.0, 250.0, 70.0, 92.0), "Try on hats", (650.0, 354.0), Act::Wardrobe),
            h((412.0, 236.0, 106.0, 108.0), "To Pinewood Trail", (465.0, 356.0), Act::Goto(TRAIL, 480.0, 452.0)),
            h(WEST, "To Summit", (40.0, 440.0), Act::Goto(SUMMIT, 870.0, 440.0)),
            h(EAST, "To Harbor", (920.0, 440.0), Act::Goto(HARBOR, 90.0, 440.0)),
        ],
        CAFE => vec![
            h((330.0, 205.0, 300.0, 122.0), "Play Cocoa Rush", (480.0, 342.0), Act::Play(2)),
            h(MAT, "Exit", (480.0, 520.0), Act::Goto(PLAZA, 280.0, 385.0)),
        ],
        HARBOR => vec![
            h((630.0, 215.0, 180.0, 125.0), "Play Fish Fling", (720.0, 356.0), Act::Play(crate::minigames::FISH)),
            h(WEST, "To Plaza", (40.0, 440.0), Act::Goto(PLAZA, 870.0, 440.0)),
        ],
        SUMMIT => vec![
            h((220.0, 205.0, 180.0, 135.0), "Play Sled Dash", (310.0, 356.0), Act::Play(crate::minigames::SLED)),
            h(WEST, "To Trail", (40.0, 440.0), Act::Goto(TRAIL, 90.0, 440.0)),
            h(EAST, "To Plaza", (920.0, 440.0), Act::Goto(PLAZA, 90.0, 440.0)),
        ],
        TRAIL => vec![
            h((235.0, 250.0, 80.0, 92.0), "Go inside", (275.0, 354.0), Act::Goto(LODGE, 480.0, 440.0)),
            h((400.0, 496.0, 160.0, 46.0), "To Plaza", (480.0, 522.0), Act::Goto(PLAZA, 465.0, 388.0)),
            h(WEST, "To Summit", (40.0, 440.0), Act::Goto(SUMMIT, 90.0, 440.0)),
            h(EAST, "To Pond", (920.0, 440.0), Act::Goto(POND, 90.0, 445.0)),
        ],
        LODGE => vec![h(MAT, "Exit", (480.0, 520.0), Act::Goto(TRAIL, 275.0, 388.0))],
        _ => vec![
            h((590.0, 235.0, 150.0, 118.0), "Play Floe Hop", (665.0, 372.0), Act::Play(3)),
            h(WEST, "To Trail", (40.0, 445.0), Act::Goto(TRAIL, 870.0, 440.0)),
        ],
    }
}

pub fn props(room: usize) -> &'static [Prop] {
    const A: [Prop; 6] = [
        p(TREE, 150.0, 342.0), p(LAMP, 392.0, 392.0), p(LAMP, 540.0, 392.0),
        p(SNOWMAN, 770.0, 425.0), p(TREE, 805.0, 342.0), p(SMALL_TREE, 120.0, 520.0),
    ];
    const B: [Prop; 4] = [p(TABLE, 200.0, 430.0), p(TABLE, 760.0, 430.0), p(PLANT, 100.0, 350.0), p(PLANT, 860.0, 350.0)];
    const D: [Prop; 5] = [
        p(CRATE, 560.0, 380.0), p(CRATE, 880.0, 390.0), p(LAMP, 330.0, 370.0), p(CRATE, 600.0, 400.0),
        p(BUOY_POST, 520.0, 352.0),
    ];
    const E: [Prop; 5] = [p(TREE, 150.0, 348.0), p(TREE, 520.0, 345.0), p(TREE, 660.0, 350.0), p(SNOWMAN, 170.0, 490.0), p(TREE, 800.0, 340.0)];
    const F: [Prop; 12] = [
        p(BIG_TREE, 455.0, 350.0), p(TREE, 545.0, 346.0), p(BIG_TREE, 765.0, 352.0),
        p(SMALL_TREE, 630.0, 348.0), p(BIG_TREE, 205.0, 560.0),
        p(CAMPFIRE, 680.0, 455.0), p(LOG_SEAT, 600.0, 470.0), p(LOG_SEAT, 760.0, 470.0), p(LOG_SEAT, 680.0, 418.0),
        p(LANTERN, 360.0, 400.0), p(LANTERN, 378.0, 508.0), p(ROCK, 870.0, 520.0),
    ];
    const G: [Prop; 6] = [
        p(CHAIR_RED, 140.0, 418.0), p(CHAIR_GREEN, 525.0, 418.0), p(LOG_PILE, 462.0, 352.0),
        p(GAME_TABLE, 720.0, 455.0), p(PLANT, 790.0, 350.0), p(PLANT, 62.0, 352.0),
    ];
    const H: [Prop; 8] = [
        p(TREE, 200.0, 364.0), p(BIG_TREE, 905.0, 372.0), p(SMALL_TREE, 845.0, 366.0),
        p(REEDS, 430.0, 366.0), p(REEDS, 790.0, 368.0), p(BENCH, 300.0, 432.0),
        p(LANTERN, 545.0, 395.0), p(ROCK, 800.0, 492.0),
    ];
    match room {
        PLAZA => &A,
        CAFE => &B,
        HARBOR => &D,
        SUMMIT => &E,
        TRAIL => &F,
        LODGE => &G,
        _ => &H,
    }
}

/// (name, colour index, hat)
pub fn residents(room: usize) -> &'static [(&'static str, usize, u8)] {
    match room {
        PLAZA => &[("Pebble", 1, 1), ("Frostine", 6, 0), ("Biscuit", 4, 3), ("Tundra", 7, 0)],
        CAFE => &[("Mocha", 9, 0), ("Marsh", 5, 2), ("Nib", 2, 0)],
        HARBOR => &[("Gill", 7, 1), ("Marina", 8, 0), ("Old Salt", 3, 3)],
        SUMMIT => &[("Blizz", 2, 1), ("Piney", 4, 0), ("Avalanche Al", 1, 4)],
        TRAIL => &[("Juniper", 2, 1), ("Bramble", 9, 0), ("Hazel", 6, 1), ("Scout", 4, 2)],
        LODGE => &[("Ember", 1, 0), ("Professor Quill", 3, 3), ("Cosmo", 5, 1)],
        _ => &[("Skimmer", 0, 1), ("Luna", 5, 0), ("Pip", 8, 2), ("Dewdrop", 7, 4)],
    }
}

pub const SMALL_TALK: [&str; 8] = [
    "Brrr! Lovely weather.", "Waddle on!", "Anyone seen my mittens?", "I love it here.",
    "Snowball fight later?", "Nice hat!", "What a day for a waddle.", "Hello there!",
];

pub fn room_talk(room: usize) -> &'static [&'static str] {
    match room {
        PLAZA => &["The Hat Hut has new stock!", "Cocoa at the cafe?", "Harbor is east, slopes are west.", "That gate leads into the pines."],
        CAFE => &["One cocoa, extra marshmallows!", "It's so cozy in here.", "The counter needs a helper!", "Can you serve cocoa fast enough?"],
        HARBOR => &["The fish are jumping today!", "Watch out for old boots.", "Golden fish are worth loads!"],
        SUMMIT => &["Race you down the hill!", "Mind the pine trees!", "Grab the flags for bonus coins!", "A trail runs west into the woods."],
        TRAIL => &["The lodge fire is lovely and warm.", "Glimmer Pond is just east of here!", "Marshmallows by the campfire?", "The west path climbs to the Summit."],
        LODGE => &["Shh... I'm reading a mystery.", "Nothing beats a crackling fire.", "Look at the snow out there!", "Your move - I mean, my move!"],
        _ => &["The ice really glimmers at dusk!", "Hop the floes from the little jetty!", "Is that the sky glowing green?", "Careful - the middle isn't frozen!"],
    }
}

// ------------------------------------------------------------- shared art

/// Scene time, stashed by `draw_bg` so props (which get no `t`) can animate.
static SCENE_T: AtomicU32 = AtomicU32::new(0);
fn scene_t() -> f32 { f32::from_bits(SCENE_T.load(Ordering::Relaxed)) }

pub fn draw_bg(room: usize, t: f32) {
    SCENE_T.store(t.to_bits(), Ordering::Relaxed);
    match room {
        PLAZA => plaza::draw(t),
        CAFE => cafe::draw(t),
        HARBOR => harbor::draw(t),
        SUMMIT => summit::draw(t),
        TRAIL => trail::draw(t),
        LODGE => lodge::draw(t),
        _ => pond::draw(t),
    }
}

pub fn draw_prop(pr: &Prop) { props::draw(pr, scene_t()) }

/// Wooden signpost whose board grows to fit the label.
fn signpost(x: f32, y: f32, label: &str) {
    let w = (text_w(label, 14.0, true) + 24.0).max(70.0);
    fill(0x8a5a3c);
    stroke(INK, 2.5);
    rrect_s(x - 4.0, y - 60.0, 8.0, 62.0, 2.0);
    fill(0xd9a066);
    rrect_s(x - w / 2.0, y - 86.0, w, 30.0, 6.0);
    fill(0xffffff);
    rrect(x - w / 2.0 + 6.0, y - 89.0, w - 12.0, 5.0, 2.5);
    fill(0x4a2c17);
    text(label, x, y - 70.0, 14.0, C, true);
}

/// Painted board sign (outlined), sized to its text.
fn board(s: &str, x: f32, y: f32, size: f32, bg: u32, fg: u32) {
    let w = text_w(s, size, true) + size * 1.6;
    let h = size * 1.9;
    fill(bg);
    stroke(INK, 2.5);
    rrect_s(x - w / 2.0, y - h / 2.0, w, h, 6.0);
    fill(fg);
    text(s, x, y + 1.0, size, C, true);
}

fn mountains(col: u32) {
    fill(col);
    poly(&[(-20.0, 330.0), (150.0, 130.0), (320.0, 330.0)]);
    poly(&[(240.0, 330.0), (470.0, 80.0), (700.0, 330.0)]);
    poly(&[(600.0, 330.0), (800.0, 150.0), (990.0, 330.0)]);
    fill(0xffffff);
    poly(&[(150.0, 130.0), (116.0, 170.0), (140.0, 180.0), (158.0, 166.0), (184.0, 170.0)]);
    poly(&[(470.0, 80.0), (424.0, 130.0), (452.0, 144.0), (476.0, 124.0), (516.0, 130.0)]);
    poly(&[(800.0, 150.0), (767.0, 180.0), (790.0, 190.0), (808.0, 176.0), (832.0, 182.0)]);
}

fn ground() {
    fill(0xf2f8ff);
    rect(0.0, 310.0, 960.0, 290.0);
    fill(0xe3eefb);
    ell(220.0, 470.0, 150.0, 16.0);
    ell(700.0, 510.0, 190.0, 18.0);
    ell(560.0, 400.0, 120.0, 10.0);
}

/// Slow drifting clouds.
fn clouds(t: f32, y0: f32) {
    fill_a(0xffffff, 0.85);
    for i in 0..3 {
        let f = i as f32;
        let x = (f * 380.0 + t * (5.0 + f * 2.0)) % 1200.0 - 120.0;
        let y = y0 + f * 34.0;
        ell(x, y, 46.0, 14.0);
        ell(x + 26.0, y - 10.0, 30.0, 14.0);
        ell(x - 24.0, y - 4.0, 24.0, 11.0);
    }
}

fn snow_roof(x0: f32, x1: f32, peak_y: f32, base_y: f32, col: u32) {
    let mid = (x0 + x1) / 2.0;
    fill(col);
    stroke(INK, 2.5);
    poly_s(&[(x0, base_y), (mid, peak_y), (x1, base_y)]);
    fill(0xffffff);
    poly(&[(x0 - 4.0, base_y), (mid, peak_y - 8.0), (x1 + 4.0, base_y), (x1 - 22.0, base_y), (mid, peak_y + 18.0), (x0 + 22.0, base_y)]);
}

fn door(x: f32, y: f32, col: u32) {
    fill(col);
    stroke(INK, 2.5);
    rrect_s(x - 27.0, y - 86.0, 54.0, 86.0, 22.0);
    stroke_a(INK, 0.35, 2.0);
    line(x, y - 80.0, x, y - 4.0);
    fill(0xffd23f);
    circ(x + 14.0, y - 40.0, 4.0);
}

fn window(x: f32, y: f32) {
    fill(0xffe9a3);
    stroke(INK, 2.5);
    rrect_s(x - 22.0, y - 20.0, 44.0, 40.0, 6.0);
    stroke(INK, 2.0);
    line(x, y - 20.0, x, y + 20.0);
    line(x - 22.0, y, x + 22.0, y);
}

/// Brick chimney stub whose base the roof will cover, plus rising smoke.
fn chimney(x: f32, top: f32, h: f32, t: f32) {
    fill(0x9a4f3a);
    stroke(INK, 2.5);
    rrect_s(x - 12.0, top, 24.0, h, 3.0);
    fill(0xffffff);
    rrect(x - 15.0, top - 6.0, 30.0, 9.0, 4.5);
    smoke(x, top - 8.0, t);
}

fn smoke(x: f32, y: f32, t: f32) {
    for i in 0..5 {
        let k = (t * 0.3 + i as f32 * 0.2) % 1.0;
        let px = x + (t * 1.3 + i as f32 * 1.7).sin() * 5.0 + k * 22.0;
        fill_a(0xffffff, 0.6 * (1.0 - k));
        circ(px, y - k * 90.0, 6.0 + k * 12.0);
    }
}

/// Point on a sagging string from a to b (sag measured at the middle).
fn sag_pt(a: (f32, f32), b: (f32, f32), sag: f32, s: f32) -> (f32, f32) {
    let x = a.0 + (b.0 - a.0) * s;
    let y = a.1 + (b.1 - a.1) * s + sag * 4.0 * s * (1.0 - s);
    (x, y)
}

fn wire(a: (f32, f32), b: (f32, f32), sag: f32) {
    stroke(0x39485c, 1.5);
    begin();
    move_to(a.0, a.1);
    quad_to((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 + sag * 2.0, b.0, b.1);
    paint(STROKE);
}

/// Twinkling fairy lights.
fn lights(a: (f32, f32), b: (f32, f32), sag: f32, n: usize, t: f32) {
    wire(a, b, sag);
    const COLS: [u32; 4] = [0xffd23f, 0xe0483e, 0x39c5e8, 0x6fd96a];
    for i in 0..n {
        let (x, y) = sag_pt(a, b, sag, (i as f32 + 0.5) / n as f32);
        let tw = 0.55 + 0.45 * (t * 3.0 + i as f32 * 2.3).sin();
        let c = COLS[i % 4];
        fill_a(c, 0.25 * tw);
        circ(x, y + 5.0, 9.0);
        fill_a(c, 0.5 + 0.5 * tw);
        ell(x, y + 5.0, 3.5, 5.0);
    }
}

/// Fluttering pennant bunting.
fn bunting(a: (f32, f32), b: (f32, f32), sag: f32, n: usize, t: f32) {
    wire(a, b, sag);
    const COLS: [u32; 4] = [0xe0483e, 0xffd23f, 0x3f8ae0, 0x3fae5a];
    for i in 0..n {
        let s0 = (i as f32 + 0.1) / n as f32;
        let s1 = (i as f32 + 0.9) / n as f32;
        let p0 = sag_pt(a, b, sag, s0);
        let p1 = sag_pt(a, b, sag, s1);
        let sway = (t * 3.2 + i as f32 * 0.9).sin() * 3.0;
        fill(COLS[i % 4]);
        poly(&[p0, p1, ((p0.0 + p1.0) / 2.0 + sway, (p0.1 + p1.1) / 2.0 + 16.0)]);
    }
}

pub fn pine(x: f32, y: f32, s: f32) {
    stroke(INK, 2.5);
    fill(0x7a4a2a);
    rrect_s(x - 6.0 * s, y - 18.0 * s, 12.0 * s, 18.0 * s, 2.0);
    for i in 0..3 {
        let f = i as f32;
        let w = (36.0 - f * 8.0) * s;
        let by = y - (16.0 + f * 26.0) * s;
        fill(0x2f8f57);
        poly_s(&[(x - w, by), (x + w, by), (x, by - 40.0 * s)]);
        fill(0xffffff);
        poly(&[(x - w * 0.42, by - 23.0 * s), (x + w * 0.42, by - 23.0 * s), (x, by - 39.0 * s)]);
    }
}

/// Flat, unoutlined pine silhouette for distant forest layers.
fn far_pine(x: f32, y: f32, h: f32, col: u32) {
    fill(col);
    let w = h * 0.32;
    poly(&[(x - w, y), (x, y - h), (x + w, y)]);
    poly(&[(x - w * 0.8, y - h * 0.35), (x, y - h * 1.05), (x + w * 0.8, y - h * 0.35)]);
}

pub fn snowfall(t: f32) {
    fill_a(0xffffff, 0.9);
    for i in 0..46 {
        let f = i as f32;
        let x = (f * 191.0) % 960.0 + (t * 0.8 + f).sin() * 14.0;
        let y = (f * 67.0 + t * (28.0 + (i % 5) as f32 * 9.0)) % 544.0;
        circ(x, y, 1.6 + (i % 3) as f32 * 0.7);
    }
}
