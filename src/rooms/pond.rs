//! Glimmer Pond: a frozen pond under a dusky, aurora-lit sky. Floe Hop is
//! played from the little jetty by the open water.
use super::*;

pub fn draw(t: f32) {
    // dusk sky in soft bands
    for (i, c) in [0x2e437e, 0x3b5592, 0x4e69a8, 0x6884be, 0x89a4d4, 0xb0c6ea].iter().enumerate() {
        fill(*c);
        rect(0.0, i as f32 * 40.0, 960.0, if i == 5 { 140.0 } else { 40.0 });
    }
    aurora(t);
    // stars (kept clear of the HUD in the top-left corner)
    for i in 0..26 {
        let f = i as f32;
        let x = 150.0 + (f * 163.0) % 800.0;
        let y = 14.0 + (f * 47.0) % 150.0;
        let tw = 0.5 + 0.5 * (t * (1.3 + (i % 4) as f32 * 0.4) + f).sin();
        fill_a(0xffffff, 0.35 + 0.65 * tw);
        circ(x, y, 1.2 + tw * 1.0);
    }
    fill_a(0xfff6c9, 0.25);
    circ(830.0, 74.0, 34.0);
    fill(0xfff6c9);
    circ(830.0, 74.0, 24.0);
    fill(0x3b5592);
    circ(841.0, 67.0, 20.0);

    // far hills and forest line
    fill(0x7d97c8);
    ell(180.0, 250.0, 260.0, 60.0);
    ell(720.0, 252.0, 320.0, 70.0);
    for i in 0..30 {
        let f = i as f32;
        far_pine(f * 33.0 - 4.0, 238.0, 36.0 + ((i * 5) % 4) as f32 * 9.0, 0x40598f);
    }
    // far shore
    fill(0xdbe6f6);
    rect(0.0, 232.0, 960.0, 22.0);
    // the ice
    fill(0xbfe3f5);
    rect(0.0, 250.0, 960.0, 110.0);
    fill(0xd3eefb);
    ell(260.0, 300.0, 210.0, 30.0);
    stroke_a(0xffffff, 0.7, 2.5);
    for (x, y, l) in [(120.0f32, 280.0f32, 70.0f32), (300.0, 318.0, 90.0), (450.0, 276.0, 60.0), (210.0, 336.0, 50.0)] {
        line(x, y, x + l, y - l * 0.18);
    }
    // a skater's figure-eight scratched in the ice
    stroke_a(0x9ccbe6, 0.8, 1.5);
    ring(170.0, 312.0, 40.0, 10.0);
    ring(250.0, 312.0, 40.0, 10.0);
    // open water with drifting floes
    fill(0x3b7fc4);
    stroke(0x8cc4ea, 3.0);
    ell_s(760.0, 300.0, 170.0, 36.0);
    stroke_a(0xffffff, 0.35, 2.0);
    for i in 0..4 {
        let x = 640.0 + ((i as f32 * 67.0 + t * 10.0) % 230.0);
        let y = 288.0 + (i % 2) as f32 * 18.0;
        line(x, y, x + 14.0, y);
    }
    for (i, (fx, fy, r)) in [(645.0f32, 296.0f32, 20.0f32), (720.0, 306.0, 26.0), (795.0, 292.0, 22.0), (872.0, 304.0, 18.0)].iter().enumerate() {
        let f = i as f32;
        let bob = (t * 1.4 + f * 1.7).sin() * 2.0;
        let sway = (t * 0.6 + f).sin() * 5.0;
        floe(fx + sway, fy + bob, *r);
    }
    jetty(t);
    sparkles(t);

    // snowy near bank with a soft edge
    fill(0xf2f8ff);
    rect(0.0, 352.0, 960.0, 260.0);
    begin();
    move_to(0.0, 352.0);
    let mut x = 0.0;
    while x < 960.0 {
        quad_to(x + 40.0, 338.0, x + 80.0, 352.0);
        x += 80.0;
    }
    close();
    paint(FILL);
    // jetty planks continue onto the bank
    fill(0xb9814f);
    stroke(INK, 2.5);
    rrect_s(640.0, 334.0, 50.0, 22.0, 3.0);
    fill(0xe3eefb);
    ell(180.0, 480.0, 140.0, 14.0);
    ell(640.0, 500.0, 170.0, 16.0);
    signpost(70.0, 362.0, "< Trail");
}

fn ring(x: f32, y: f32, rx: f32, ry: f32) {
    begin();
    move_to(x - rx, y);
    quad_to(x - rx, y - ry, x, y - ry);
    quad_to(x + rx, y - ry, x + rx, y);
    quad_to(x + rx, y + ry, x, y + ry);
    quad_to(x - rx, y + ry, x - rx, y);
    paint(STROKE);
}

fn floe(x: f32, y: f32, r: f32) {
    fill(0x8cc4ea);
    stroke(INK, 2.0);
    ell_s(x, y + 3.0, r, r * 0.38);
    fill(0xffffff);
    ell_s(x, y, r, r * 0.38);
    fill(0xd3eefb);
    ell(x + r * 0.2, y + 1.0, r * 0.5, r * 0.16);
}

/// Wooden jetty reaching out to the open water, with a flag and a sign.
fn jetty(t: f32) {
    fill(0x6e4428);
    stroke(INK, 2.5);
    rrect_s(644.0, 300.0, 8.0, 34.0, 2.0);
    rrect_s(678.0, 300.0, 8.0, 34.0, 2.0);
    fill(0xb9814f);
    poly_s(&[(645.0, 292.0), (685.0, 292.0), (690.0, 340.0), (640.0, 340.0)]);
    stroke_a(0x8a5a3c, 0.7, 2.0);
    for i in 0..4 {
        let y = 300.0 + i as f32 * 10.0;
        line(644.0 - i as f32 * 1.0, y, 686.0 + i as f32 * 1.0, y);
    }
    fill(0xffffff);
    rrect(643.0, 288.0, 44.0, 6.0, 3.0);
    // flag
    stroke(INK, 2.5);
    line(690.0, 292.0, 690.0, 244.0);
    let w = (t * 5.0).sin() * 4.0;
    let w2 = (t * 5.0 + 1.2).sin() * 4.0;
    fill(0x1fb5b0);
    poly_s(&[(690.0, 244.0), (716.0, 250.0 + w), (740.0, 252.0 + w2), (714.0, 262.0 + w), (690.0, 264.0)]);
    // sign: a little hop arc between two floes, no words
    fill(0x6e4428);
    rrect_s(612.0, 286.0, 6.0, 40.0, 2.0);
    fill(0xd9a066);
    rrect_s(586.0, 260.0, 58.0, 32.0, 6.0);
    fill(0xffffff);
    stroke(INK, 1.5);
    ell_s(598.0, 282.0, 8.0, 3.0);
    ell_s(630.0, 282.0, 8.0, 3.0);
    stroke(0xe0483e, 2.5);
    begin();
    move_to(600.0, 278.0);
    quad_to(614.0, 258.0, 628.0, 278.0);
    paint(STROKE);
    fill(0xe0483e);
    poly(&[(628.0, 279.0), (622.0, 274.0), (630.0, 272.0)]);
}

fn sparkles(t: f32) {
    for (i, (x, y)) in [(90.0f32, 270.0f32), (230.0, 290.0), (380.0, 330.0), (520.0, 280.0), (330.0, 262.0), (470.0, 342.0), (40.0, 330.0), (560.0, 316.0)].iter().enumerate() {
        let k = ((t * 0.8 + i as f32 * 0.37) % 1.6) / 1.6;
        let s = (k * core::f32::consts::PI).sin();
        if s < 0.05 { continue; }
        let r = 7.0 * s;
        fill_a(0xffffff, 0.9 * s);
        poly(&[(*x, y - r), (x + r * 0.25, *y), (*x, y + r), (x - r * 0.25, *y)]);
        poly(&[(x - r, *y), (*x, y - r * 0.25), (x + r, *y), (*x, y + r * 0.25)]);
    }
}

/// Soft ribbons of green and teal light rippling across the sky.
fn aurora(t: f32) {
    for (k, (col, base, amp)) in [(0x6cf0b0u32, 70.0f32, 18.0f32), (0x5fd6e8, 110.0, 14.0), (0xb48cf0, 52.0, 10.0)].iter().enumerate() {
        let kf = k as f32;
        let n = 25;
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(n * 2);
        for i in 0..n {
            let x = -20.0 + i as f32 * 42.0;
            let y = base + (x * 0.008 + t * 0.35 + kf * 1.9).sin() * amp + (x * 0.019 - t * 0.5).sin() * 6.0;
            pts.push((x, y));
        }
        for i in (0..n).rev() {
            let x = -20.0 + i as f32 * 42.0;
            let (_, y) = pts[i];
            let h = 34.0 + (x * 0.013 + t * 0.6 + kf).sin() * 12.0;
            pts.push((x, y + h));
        }
        fill_a(*col, 0.16 + 0.05 * (t * 0.7 + kf * 2.0).sin());
        poly(&pts);
        fill_a(*col, 0.12);
        let top: Vec<(f32, f32)> = pts[..n].iter().map(|&(x, y)| (x, y)).chain(pts[..n].iter().rev().map(|&(x, y)| (x, y + 10.0))).collect();
        poly(&top);
    }
}
