//! Props: scenery that penguins can walk in front of and behind (depth-sorted
//! by `y`, the line where the prop meets the ground).
use super::*;

pub fn draw(pr: &Prop, t: f32) {
    let (x, y) = (pr.x, pr.y);
    // a pseudo-random phase per prop so animations don't march in lockstep
    let ph = x * 0.013 + y * 0.007;
    fill_a(0x0b2540, 0.14);
    ell(x, y, 30.0, 8.0);
    stroke(INK, 2.5);
    match pr.kind {
        TREE => pine(x, y, 1.0),
        BIG_TREE => pine(x, y, 1.35),
        SMALL_TREE => pine(x, y, 0.72),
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
            // scarf tail flutters
            let w = (t * 4.0 + ph).sin() * 3.0;
            poly(&[(x + 8.0, y - 42.0), (x + 22.0 + w, y - 30.0), (x + 14.0 + w, y - 27.0), (x + 4.0, y - 40.0)]);
            // twig arms
            stroke(0x6e4428, 2.5);
            line(x - 22.0, y - 30.0, x - 40.0, y - 44.0);
            line(x + 22.0, y - 30.0, x + 38.0, y - 46.0);
        }
        LAMP => {
            let tw = 0.85 + 0.15 * (t * 2.0 + ph).sin();
            fill(0x39485c);
            rrect_s(x - 4.0, y - 110.0, 8.0, 110.0, 3.0);
            fill_a(0xffe26b, 0.28 * tw);
            circ(x, y - 122.0, 30.0);
            fill(0xffe26b);
            circ_s(x, y - 122.0, 13.0);
            fill(0x39485c);
            rrect_s(x - 9.0, y - 138.0, 18.0, 6.0, 3.0);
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
            stroke_a(0xffffff, 0.6, 2.0);
            let w = (t * 2.2 + ph).sin() * 3.0;
            begin();
            move_to(x, y - 66.0);
            quad_to(x + w, y - 74.0, x, y - 82.0);
            paint(STROKE);
        }
        CRATE => {
            fill(0xc48a4f);
            rrect_s(x - 24.0, y - 44.0, 48.0, 44.0, 4.0);
            stroke(0x8a5a3c, 2.5);
            line(x - 22.0, y - 42.0, x + 22.0, y - 2.0);
            line(x + 22.0, y - 42.0, x - 22.0, y - 2.0);
        }
        PLANT => {
            fill(0xc9744a);
            poly_s(&[(x - 16.0, y - 30.0), (x + 16.0, y - 30.0), (x + 11.0, y), (x - 11.0, y)]);
            fill(0x3fae5a);
            ell_rs(x - 10.0, y - 50.0, 8.0, 24.0, -0.4);
            ell_rs(x + 10.0, y - 50.0, 8.0, 24.0, 0.4);
            ell_s(x, y - 58.0, 8.0, 28.0);
        }
        LANTERN => {
            let fl = 0.8 + 0.2 * (t * 7.0 + ph).sin() * (t * 3.1 + ph).cos();
            fill(0x7a4a2a);
            rrect_s(x - 4.0, y - 100.0, 8.0, 100.0, 2.0);
            rrect_s(x - 4.0, y - 100.0, 30.0, 6.0, 2.0);
            stroke(INK, 2.0);
            line(x + 20.0, y - 94.0, x + 20.0, y - 86.0);
            fill_a(0xffc94a, 0.25 * fl);
            circ(x + 20.0, y - 70.0, 26.0);
            fill(0x39485c);
            stroke(INK, 2.5);
            poly_s(&[(x + 10.0, y - 84.0), (x + 30.0, y - 84.0), (x + 20.0, y - 92.0)]);
            fill(if fl > 0.9 { 0xffe58a } else { 0xffd23f });
            rrect_s(x + 11.0, y - 84.0, 18.0, 24.0, 3.0);
            fill(0x39485c);
            rrect_s(x + 9.0, y - 61.0, 22.0, 5.0, 2.0);
            fill(0xffffff);
            rrect(x - 7.0, y - 104.0, 36.0, 5.0, 2.5);
        }
        CAMPFIRE => {
            let fl = (t * 9.0).sin();
            fill_a(0xffa83a, 0.16 + 0.04 * fl);
            ell(x, y - 2.0, 78.0, 22.0);
            // stones
            stroke(INK, 2.0);
            for i in 0..9 {
                let a = i as f32 / 9.0 * core::f32::consts::TAU;
                fill(if i % 2 == 0 { 0x9aa3b0 } else { 0x7d8796 });
                ell_s(x + a.cos() * 30.0, y - 4.0 + a.sin() * 9.0, 9.0, 6.0);
            }
            // crossed logs
            stroke(INK, 2.5);
            fill(0x8a5a3c);
            ell_rs(x, y - 8.0, 26.0, 6.0, 0.35);
            ell_rs(x, y - 8.0, 26.0, 6.0, -0.35);
            // flames
            let h = |k: f32| 1.0 + 0.18 * (t * 8.0 + k * 2.1).sin() + 0.08 * (t * 13.0 + k).sin();
            flame(x - 10.0, y - 10.0, 10.0, 34.0 * h(1.0), 0xe0483e);
            flame(x + 10.0, y - 10.0, 10.0, 30.0 * h(2.0), 0xe0483e);
            flame(x, y - 10.0, 14.0, 48.0 * h(0.0), 0xf59a23);
            flame(x - 2.0, y - 10.0, 8.0, 28.0 * h(3.0), 0xffd23f);
            // sparks
            for i in 0..4 {
                let k = (t * 0.7 + i as f32 * 0.25) % 1.0;
                fill_a(0xffd23f, 1.0 - k);
                circ(x + (i as f32 * 2.4 + t * 2.0).sin() * 12.0, y - 40.0 - k * 60.0, 2.0);
            }
        }
        LOG_SEAT => {
            fill(0x8a5a3c);
            rrect_s(x - 34.0, y - 22.0, 68.0, 22.0, 10.0);
            stroke_a(0x5c3a22, 0.6, 2.0);
            line(x - 22.0, y - 12.0, x + 14.0, y - 12.0);
            fill(0xd9a066);
            stroke(INK, 2.5);
            ell_s(x + 30.0, y - 11.0, 8.0, 11.0);
            stroke(0xb9814f, 1.5);
            ell(x + 30.0, y - 11.0, 3.5, 5.0);
            fill(0xffffff);
            rrect(x - 26.0, y - 26.0, 44.0, 6.0, 3.0);
        }
        CHAIR_RED | CHAIR_GREEN => {
            let (c, d) = if pr.kind == CHAIR_RED { (0xc0453b, 0x96302a) } else { (0x3f8a5a, 0x2d6a43) };
            fill(0x5c3a22);
            rect(x - 30.0, y - 8.0, 6.0, 8.0);
            rect(x + 24.0, y - 8.0, 6.0, 8.0);
            fill(c);
            rrect_s(x - 34.0, y - 86.0, 68.0, 60.0, 18.0);
            fill(d);
            rrect_s(x - 38.0, y - 40.0, 76.0, 34.0, 10.0);
            fill(c);
            rrect_s(x - 44.0, y - 56.0, 18.0, 50.0, 9.0);
            rrect_s(x + 26.0, y - 56.0, 18.0, 50.0, 9.0);
            fill_a(0xffffff, 0.25);
            ell(x - 12.0, y - 72.0, 10.0, 5.0);
            // little cushion
            fill(0xffd23f);
            stroke(INK, 2.0);
            rrect_s(x - 14.0, y - 56.0, 28.0, 18.0, 6.0);
        }
        LOG_PILE => {
            stroke(INK, 2.5);
            let ends = [(-24.0, -12.0), (0.0, -12.0), (24.0, -12.0), (-12.0, -32.0), (12.0, -32.0), (0.0, -52.0)];
            for (dx, dy) in ends {
                fill(0xd9a066);
                circ_s(x + dx, y + dy, 12.0);
                stroke(0xb9814f, 1.5);
                circ(x + dx, y + dy, 5.0);
                stroke(INK, 2.5);
            }
        }
        GAME_TABLE => {
            fill(0x6e4428);
            rrect_s(x - 40.0, y - 34.0, 8.0, 34.0, 2.0);
            rrect_s(x + 32.0, y - 34.0, 8.0, 34.0, 2.0);
            fill(0xb9814f);
            poly_s(&[(x - 60.0, y - 34.0), (x + 60.0, y - 34.0), (x + 44.0, y - 58.0), (x - 44.0, y - 58.0)]);
            // checkerboard in perspective
            for r in 0..3 {
                for c in 0..6 {
                    if (r + c) % 2 == 0 { continue; }
                    let y0 = y - 54.0 + r as f32 * 6.0;
                    let w0 = 34.0 + r as f32 * 3.0;
                    let cw = w0 * 2.0 / 6.0;
                    fill(0x2a3445);
                    rect(x - w0 + c as f32 * cw, y0, cw, 6.0);
                }
            }
            fill(0xe0483e);
            circ(x - 14.0, y - 49.0, 3.0);
            circ(x + 8.0, y - 43.0, 3.0);
            fill(0xffffff);
            circ(x + 20.0, y - 49.0, 3.0);
        }
        BENCH => {
            fill(0x6e4428);
            rect(x - 46.0, y - 22.0, 7.0, 22.0);
            rect(x + 39.0, y - 22.0, 7.0, 22.0);
            fill(0xb9814f);
            rrect_s(x - 56.0, y - 30.0, 112.0, 12.0, 4.0);
            fill(0x6e4428);
            rect(x - 44.0, y - 58.0, 6.0, 28.0);
            rect(x + 38.0, y - 58.0, 6.0, 28.0);
            fill(0xb9814f);
            rrect_s(x - 56.0, y - 64.0, 112.0, 12.0, 4.0);
            rrect_s(x - 56.0, y - 48.0, 112.0, 10.0, 4.0);
            fill(0xffffff);
            rrect(x - 54.0, y - 70.0, 108.0, 7.0, 3.5);
            rrect(x - 50.0, y - 34.0, 60.0, 5.0, 2.5);
        }
        REEDS => {
            for i in 0..5 {
                let f = i as f32 - 2.0;
                let sw = (t * 1.6 + ph + f).sin() * 2.5;
                let bx = x + f * 8.0;
                let h = 46.0 + ((i * 7) % 4) as f32 * 7.0;
                stroke(0x7d6a3a, 2.5);
                begin();
                move_to(bx, y);
                quad_to(bx, y - h * 0.6, bx + sw, y - h);
                paint(STROKE);
                if i % 2 == 0 {
                    fill(0x6e4428);
                    stroke(INK, 2.0);
                    rrect_s(bx + sw - 4.0, y - h - 4.0, 8.0, 18.0, 4.0);
                    fill(0xffffff);
                    circ(bx + sw, y - h - 4.0, 4.0);
                }
            }
        }
        ROCK => {
            fill(0x8d97a8);
            stroke(INK, 2.5);
            begin();
            move_to(x - 34.0, y);
            quad_to(x - 34.0, y - 34.0, x - 6.0, y - 36.0);
            quad_to(x + 30.0, y - 36.0, x + 34.0, y);
            close();
            paint(BOTH);
            fill(0xffffff);
            begin();
            move_to(x - 28.0, y - 22.0);
            quad_to(x - 20.0, y - 38.0, x - 4.0, y - 38.0);
            quad_to(x + 24.0, y - 38.0, x + 28.0, y - 22.0);
            quad_to(x + 10.0, y - 28.0, x, y - 24.0);
            quad_to(x - 14.0, y - 30.0, x - 28.0, y - 22.0);
            paint(FILL);
        }
        _ => {
            // BUOY_POST: mooring post with a ring buoy hanging on it
            fill(0x8a5a3c);
            rrect_s(x - 7.0, y - 64.0, 14.0, 64.0, 4.0);
            fill(0xffffff);
            rrect(x - 9.0, y - 70.0, 18.0, 8.0, 4.0);
            let sw = (t * 1.8 + ph).sin() * 0.06;
            fill(0xe0483e);
            stroke(INK, 2.5);
            ell_rs(x, y - 36.0, 18.0, 18.0, sw);
            fill(0xffffff);
            for k in 0..4 {
                let a = k as f32 * 1.5708 + 0.785 + sw;
                rrect(x + a.cos() * 13.0 - 4.0, y - 36.0 + a.sin() * 13.0 - 4.0, 8.0, 8.0, 3.0);
            }
            fill(0x3d8fd1);
            stroke(INK, 2.5);
            circ_s(x, y - 36.0, 8.0);
        }
    }
}

/// Teardrop flame rising from (x, base).
fn flame(x: f32, base: f32, w: f32, h: f32, col: u32) {
    fill(col);
    begin();
    move_to(x - w, base);
    quad_to(x - w * 1.1, base - h * 0.55, x, base - h);
    quad_to(x + w * 1.1, base - h * 0.55, x + w, base);
    close();
    paint(FILL);
}

/// Shared by the lodge fireplace.
pub(super) fn fire(x: f32, base: f32, s: f32, t: f32) {
    let h = |k: f32| 1.0 + 0.2 * (t * 8.0 + k * 2.1).sin() + 0.08 * (t * 13.0 + k).sin();
    flame(x - 18.0 * s, base, 14.0 * s, 40.0 * s * h(1.0), 0xe0483e);
    flame(x + 20.0 * s, base, 14.0 * s, 36.0 * s * h(2.0), 0xe0483e);
    flame(x, base, 20.0 * s, 60.0 * s * h(0.0), 0xf59a23);
    flame(x - 6.0 * s, base, 11.0 * s, 36.0 * s * h(3.0), 0xffd23f);
    flame(x + 10.0 * s, base, 8.0 * s, 26.0 * s * h(4.0), 0xffd23f);
}
