//! The four rooms of Waddle Cove: scenery, props, exits and residents.
use crate::gfx::*;

pub const PLAZA: usize = 0;
pub const CAFE: usize = 1;
pub const HARBOR: usize = 2;
pub const SUMMIT: usize = 3;
pub const COUNT: usize = 4;
pub const NAMES: [&str; 4] = ["Snowdrift Plaza", "Cocoa Cafe", "Icicle Harbor", "Summit Slopes"];
pub const SPAWN: [(f32, f32); 4] = [(480.0, 440.0), (480.0, 470.0), (220.0, 440.0), (700.0, 440.0)];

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

/// Walkable rectangle (x0, y0, x1, y1).
pub fn bounds(room: usize) -> (f32, f32, f32, f32) {
    match room {
        CAFE => (70.0, 335.0, 890.0, 525.0),
        _ => (30.0, 350.0, 930.0, 525.0),
    }
}

pub fn outdoors(room: usize) -> bool { room != CAFE }

pub fn hotspots(room: usize) -> Vec<Hotspot> {
    let h = |rect, label, walk, act| Hotspot { rect, label, walk, act };
    match room {
        PLAZA => vec![
            h((240.0, 240.0, 80.0, 100.0), "Cocoa Cafe", (280.0, 352.0), Act::Goto(CAFE, 480.0, 500.0)),
            h((610.0, 240.0, 80.0, 100.0), "Hat Hut", (650.0, 352.0), Act::Wardrobe),
            h((0.0, 340.0, 64.0, 190.0), "To Summit", (40.0, 440.0), Act::Goto(SUMMIT, 870.0, 440.0)),
            h((896.0, 340.0, 64.0, 190.0), "To Harbor", (920.0, 440.0), Act::Goto(HARBOR, 90.0, 440.0)),
        ],
        CAFE => vec![h((420.0, 492.0, 120.0, 50.0), "Exit", (480.0, 520.0), Act::Goto(PLAZA, 280.0, 370.0))],
        HARBOR => vec![
            h((630.0, 215.0, 180.0, 125.0), "Play Fish Fling", (720.0, 356.0), Act::Play(crate::minigames::FISH)),
            h((0.0, 340.0, 64.0, 190.0), "To Plaza", (40.0, 440.0), Act::Goto(PLAZA, 870.0, 440.0)),
        ],
        _ => vec![
            h((220.0, 205.0, 180.0, 135.0), "Play Sled Dash", (310.0, 356.0), Act::Play(crate::minigames::SLED)),
            h((896.0, 340.0, 64.0, 190.0), "To Plaza", (920.0, 440.0), Act::Goto(PLAZA, 90.0, 440.0)),
        ],
    }
}

pub fn props(room: usize) -> &'static [Prop] {
    const A: [Prop; 5] = [p(TREE, 110.0, 345.0), p(TREE, 470.0, 340.0), p(LAMP, 400.0, 400.0), p(SNOWMAN, 800.0, 400.0), p(TREE, 860.0, 345.0)];
    const B: [Prop; 4] = [p(TABLE, 200.0, 430.0), p(TABLE, 760.0, 430.0), p(PLANT, 100.0, 350.0), p(PLANT, 860.0, 350.0)];
    const D: [Prop; 4] = [p(CRATE, 560.0, 380.0), p(CRATE, 880.0, 390.0), p(LAMP, 330.0, 370.0), p(CRATE, 600.0, 400.0)];
    const E: [Prop; 5] = [p(TREE, 90.0, 360.0), p(TREE, 520.0, 345.0), p(TREE, 660.0, 350.0), p(SNOWMAN, 150.0, 480.0), p(TREE, 800.0, 340.0)];
    match room {
        PLAZA => &A,
        CAFE => &B,
        HARBOR => &D,
        _ => &E,
    }
}

/// (name, colour index, hat)
pub fn residents(room: usize) -> &'static [(&'static str, usize, u8)] {
    match room {
        PLAZA => &[("Pebble", 1, 1), ("Frostine", 6, 0), ("Biscuit", 4, 3), ("Tundra", 7, 0)],
        CAFE => &[("Mocha", 9, 0), ("Marsh", 5, 2), ("Nib", 2, 0)],
        HARBOR => &[("Gill", 7, 1), ("Marina", 8, 0), ("Old Salt", 3, 3)],
        _ => &[("Blizz", 2, 1), ("Piney", 4, 0), ("Avalanche Al", 1, 4)],
    }
}

pub const SMALL_TALK: [&str; 8] = [
    "Brrr! Lovely weather.", "Waddle on!", "Anyone seen my mittens?", "I love it here.",
    "Snowball fight later?", "Nice hat!", "What a day for a waddle.", "Hello there!",
];

pub fn room_talk(room: usize) -> &'static [&'static str] {
    match room {
        PLAZA => &["The Hat Hut has new stock!", "Cocoa at the cafe?", "Harbor is east, slopes are west."],
        CAFE => &["One cocoa, extra marshmallows!", "It's so cozy in here.", "This cocoa is perfect."],
        HARBOR => &["The fish are jumping today!", "Watch out for old boots.", "Golden fish are worth loads!"],
        _ => &["Race you down the hill!", "Mind the pine trees!", "Grab the flags for bonus coins!"],
    }
}

fn signpost(x: f32, y: f32, label: &str) {
    fill(0x8a5a3c);
    rect(x - 4.0, y - 60.0, 8.0, 62.0);
    stroke(0x5c3a22, 2.0);
    fill(0xd9a066);
    rrect_s(x - 48.0, y - 86.0, 96.0, 30.0, 6.0);
    fill(0x4a2c17);
    text(label, x, y - 70.0, 14.0, C, true);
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

pub fn draw_bg(room: usize, t: f32) {
    match room {
        PLAZA => {
            fill(0xbfe6ff);
            rect(0.0, 0.0, 960.0, 330.0);
            fill(0xfff6c9);
            circ(820.0, 80.0, 38.0);
            mountains(0x9cc3e8);
            ground();
            // Cocoa Cafe
            fill(0xc9744a);
            stroke(INK, 2.5);
            rrect_s(180.0, 180.0, 200.0, 162.0, 8.0);
            snow_roof(162.0, 398.0, 104.0, 186.0, 0x7a3b2a);
            door(280.0, 342.0, 0x5a2d1c);
            window(215.0, 270.0);
            window(345.0, 270.0);
            pill("Cocoa Cafe", 280.0, 212.0, 15.0, 0xfff1d6, 0x5a2d1c, 1.0);
            // Hat Hut
            fill(0x6d8fd6);
            stroke(INK, 2.5);
            rrect_s(550.0, 200.0, 200.0, 142.0, 8.0);
            snow_roof(532.0, 768.0, 130.0, 206.0, 0x3d5aa8);
            door(650.0, 342.0, 0x2e4380);
            window(585.0, 280.0);
            window(715.0, 280.0);
            pill("Hat Hut", 650.0, 226.0, 15.0, 0xfff1d6, 0x2e4380, 1.0);
            signpost(70.0, 352.0, "< Summit");
            signpost(890.0, 352.0, "Harbor >");
        }
        CAFE => {
            fill(0xf6dfb4);
            rect(0.0, 0.0, 960.0, 320.0);
            fill(0xe9c98f);
            let mut x = 0.0;
            while x < 960.0 {
                rect(x, 0.0, 30.0, 250.0);
                x += 60.0;
            }
            fill(0x8a5a3c);
            rect(0.0, 250.0, 960.0, 70.0);
            fill(0xb9814f);
            rect(0.0, 320.0, 960.0, 280.0);
            stroke_a(0x8a5a3c, 0.45, 2.0);
            let mut y = 360.0;
            while y < 544.0 {
                line(0.0, y, 960.0, y);
                y += 44.0;
            }
            // windows with snowy view
            for wx in [140.0, 820.0] {
                fill(0xbfe6ff);
                stroke(0x5c3a22, 5.0);
                rrect_s(wx - 60.0, 70.0, 120.0, 110.0, 10.0);
                fill(0xffffff);
                ell(wx, 180.0, 56.0, 22.0);
                stroke(0x5c3a22, 4.0);
                line(wx, 70.0, wx, 180.0);
            }
            // menu board
            fill(0x2f3b33);
            stroke(0x5c3a22, 5.0);
            rrect_s(380.0, 50.0, 200.0, 110.0, 8.0);
            fill(0xf2f8ff);
            text("TODAY", 480.0, 76.0, 16.0, C, true);
            text("Hot cocoa .... 2", 480.0, 104.0, 14.0, C, false);
            text("Fish muffin .. 3", 480.0, 126.0, 14.0, C, false);
            // counter
            fill(0x6e4428);
            stroke(INK, 2.5);
            rrect_s(300.0, 232.0, 360.0, 92.0, 8.0);
            fill(0xd9a066);
            rrect_s(290.0, 222.0, 380.0, 22.0, 8.0);
            for (i, mx) in [340.0f32, 400.0, 560.0, 620.0].iter().enumerate() {
                fill([0xe0483e, 0xffffff, 0x39c5e8, 0xffd23f][i]);
                stroke(INK, 2.0);
                rrect_s(mx - 9.0, 202.0, 18.0, 20.0, 4.0);
                stroke_a(0xffffff, 0.7, 2.0);
                let w = (t * 2.0 + i as f32).sin() * 3.0;
                begin();
                move_to(*mx, 198.0);
                quad_to(mx + w, 190.0, *mx, 182.0);
                paint(STROKE);
            }
            // rug and door mat
            fill(0xc0453b);
            ell(480.0, 420.0, 210.0, 60.0);
            fill(0xe8a33d);
            ell(480.0, 420.0, 170.0, 44.0);
            fill(0x4a2c17);
            rrect(420.0, 512.0, 120.0, 30.0, 8.0);
        }
        HARBOR => {
            fill(0xbfe6ff);
            rect(0.0, 0.0, 960.0, 180.0);
            fill(0x3d8fd1);
            rect(0.0, 170.0, 960.0, 160.0);
            stroke_a(0xffffff, 0.5, 2.5);
            for i in 0..14 {
                let x = (i as f32 * 139.0 + t * 18.0) % 1000.0 - 20.0;
                let y = 190.0 + (i % 5) as f32 * 26.0;
                begin();
                move_to(x, y);
                quad_to(x + 12.0, y - 7.0, x + 24.0, y);
                paint(STROKE);
            }
            // lighthouse
            fill(0xffffff);
            stroke(INK, 2.5);
            poly_s(&[(96.0, 300.0), (108.0, 110.0), (152.0, 110.0), (164.0, 300.0)]);
            fill(0xe0483e);
            poly(&[(103.0, 190.0), (157.0, 190.0), (159.0, 230.0), (101.0, 230.0)]);
            rrect_s(100.0, 84.0, 60.0, 28.0, 4.0);
            fill(0xffe26b);
            rect(116.0, 90.0, 28.0, 18.0);
            fill(0x3d5aa8);
            poly_s(&[(94.0, 84.0), (130.0, 54.0), (166.0, 84.0)]);
            // boat
            let bob = (t * 1.5).sin() * 4.0;
            fill(0xb5553a);
            stroke(INK, 2.5);
            poly_s(&[(380.0, 250.0 + bob), (520.0, 250.0 + bob), (496.0, 284.0 + bob), (400.0, 284.0 + bob)]);
            fill(0x8a5a3c);
            rect(446.0, 170.0 + bob, 6.0, 80.0);
            fill(0xffffff);
            poly_s(&[(454.0, 174.0 + bob), (454.0, 240.0 + bob), (506.0, 240.0 + bob)]);
            ground();
            // wooden pier deck
            fill(0xb9814f);
            stroke(INK, 2.5);
            rrect_s(540.0, 330.0, 440.0, 100.0, 6.0);
            stroke_a(0x8a5a3c, 0.6, 2.0);
            let mut x = 580.0;
            while x < 960.0 {
                line(x, 332.0, x, 428.0);
                x += 40.0;
            }
            // Fish Fling stall
            fill(0xd9a066);
            stroke(INK, 2.5);
            rrect_s(650.0, 250.0, 140.0, 92.0, 6.0);
            for i in 0..7 {
                fill(if i % 2 == 0 { 0xe0483e } else { 0xffffff });
                let x = 636.0 + i as f32 * 24.0;
                poly_s(&[(x, 222.0), (x + 24.0, 222.0), (x + 24.0, 256.0), (x + 12.0, 266.0), (x, 256.0)]);
            }
            pill("Fish Fling", 720.0, 300.0, 15.0, 0xfff1d6, 0x1c5fc4, 1.0);
            signpost(70.0, 352.0, "< Plaza");
        }
        _ => {
            fill(0xa9d8ff);
            rect(0.0, 0.0, 960.0, 330.0);
            mountains(0x86b4e0);
            // the big slope
            fill(0xffffff);
            begin();
            move_to(0.0, 120.0);
            quad_to(300.0, 150.0, 520.0, 330.0);
            line_to(0.0, 330.0);
            close();
            paint(FILL);
            stroke_a(0xbcd6f2, 1.0, 3.0);
            begin();
            move_to(40.0, 150.0);
            quad_to(250.0, 180.0, 400.0, 320.0);
            paint(STROKE);
            begin();
            move_to(20.0, 190.0);
            quad_to(190.0, 215.0, 300.0, 320.0);
            paint(STROKE);
            ground();
            // start gate
            fill(0xe0483e);
            stroke(INK, 2.5);
            rrect_s(232.0, 232.0, 14.0, 110.0, 4.0);
            rrect_s(374.0, 232.0, 14.0, 110.0, 4.0);
            fill(0xffd23f);
            rrect_s(222.0, 214.0, 176.0, 40.0, 8.0);
            fill(0x7a3b2a);
            text("SLED DASH", 310.0, 235.0, 18.0, C, true);
            // parked sled
            fill(0x39c5e8);
            rrect_s(280.0, 316.0, 60.0, 12.0, 6.0);
            stroke(INK, 3.0);
            line(276.0, 334.0, 344.0, 334.0);
            signpost(890.0, 352.0, "Plaza >");
        }
    }
}

pub fn draw_prop(pr: &Prop) {
    let (x, y) = (pr.x, pr.y);
    fill_a(0x0b2540, 0.14);
    ell(x, y, 30.0, 8.0);
    stroke(INK, 2.5);
    match pr.kind {
        TREE => pine(x, y, 1.0),
        SNOWMAN => {
            fill(0xffffff);
            circ_s(x, y - 22.0, 24.0);
            circ_s(x, y - 58.0, 17.0);
            fill(INK);
            circ(x - 6.0, y - 62.0, 2.5);
            circ(x + 6.0, y - 62.0, 2.5);
            circ(x, y - 30.0, 2.5);
            circ(x, y - 18.0, 2.5);
            fill(0xf59a23);
            poly(&[(x, y - 58.0), (x + 16.0, y - 54.0), (x, y - 52.0)]);
            fill(0xe0483e);
            rrect(x - 16.0, y - 46.0, 32.0, 7.0, 3.0);
        }
        LAMP => {
            fill(0x39485c);
            rrect_s(x - 4.0, y - 110.0, 8.0, 110.0, 3.0);
            fill_a(0xffe26b, 0.3);
            circ(x, y - 122.0, 28.0);
            fill(0xffe26b);
            circ_s(x, y - 122.0, 13.0);
        }
        TABLE => {
            fill(0x6e4428);
            rrect_s(x - 6.0, y - 40.0, 12.0, 40.0, 3.0);
            fill(0xd9a066);
            ell_s(x, y - 42.0, 46.0, 15.0);
            fill(0xffffff);
            rrect_s(x - 8.0, y - 62.0, 16.0, 16.0, 4.0);
            fill(0x7a3b2a);
            ell(x, y - 60.0, 6.0, 2.5);
        }
        CRATE => {
            fill(0xc48a4f);
            rrect_s(x - 24.0, y - 44.0, 48.0, 44.0, 4.0);
            stroke(0x8a5a3c, 2.5);
            line(x - 22.0, y - 42.0, x + 22.0, y - 2.0);
            line(x + 22.0, y - 42.0, x - 22.0, y - 2.0);
        }
        _ => {
            fill(0xc9744a);
            poly_s(&[(x - 16.0, y - 30.0), (x + 16.0, y - 30.0), (x + 11.0, y), (x - 11.0, y)]);
            fill(0x3fae5a);
            ell_rs(x - 10.0, y - 50.0, 8.0, 24.0, -0.4);
            ell_rs(x + 10.0, y - 50.0, 8.0, 24.0, 0.4);
            ell_s(x, y - 58.0, 8.0, 28.0);
        }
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

pub fn snowfall(t: f32) {
    fill_a(0xffffff, 0.9);
    for i in 0..46 {
        let f = i as f32;
        let x = (f * 191.0) % 960.0 + (t * 0.8 + f).sin() * 14.0;
        let y = (f * 67.0 + t * (28.0 + (i % 5) as f32 * 9.0)) % 544.0;
        circ(x, y, 1.6 + (i % 3) as f32 * 0.7);
    }
}
