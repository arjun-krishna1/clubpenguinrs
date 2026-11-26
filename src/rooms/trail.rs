//! Pinewood Trail: a forest crossroads. The lodge sits at the back, the
//! Summit is west, Glimmer Pond east, and the Plaza back down the path south.
use super::*;

pub fn draw(t: f32) {
    fill(0xb4dcf3);
    rect(0.0, 0.0, 960.0, 330.0);
    fill(0xcde9f8);
    rect(0.0, 200.0, 960.0, 130.0);
    clouds(t + 17.0, 64.0);
    // two layers of distant forest
    for i in 0..27 {
        let f = i as f32;
        far_pine(f * 37.0 - 6.0, 304.0, 74.0 + ((i * 7) % 5) as f32 * 11.0, 0xa7c6e0);
    }
    for i in 0..22 {
        let f = i as f32;
        far_pine(f * 46.0 + 14.0, 322.0, 54.0 + ((i * 5) % 4) as f32 * 10.0, 0x86b09f);
    }
    // snowy forest floor with a soft drifted edge
    fill(0xf2f8ff);
    rect(0.0, 318.0, 960.0, 290.0);
    for i in 0..9 {
        ell(i as f32 * 120.0 + 40.0, 318.0, 80.0, 12.0);
    }
    fill(0xe3eefb);
    ell(170.0, 500.0, 130.0, 14.0);
    ell(820.0, 470.0, 110.0, 12.0);

    // trodden paths
    let path = |a: (f32, f32), c: (f32, f32), b: (f32, f32), w: f32| {
        stroke(0xdbe6f4, w);
        begin();
        move_to(a.0, a.1);
        quad_to(c.0, c.1, b.0, b.1);
        paint(STROKE);
    };
    path((480.0, 580.0), (470.0, 420.0), (276.0, 346.0), 70.0);
    path((470.0, 430.0), (650.0, 380.0), (980.0, 425.0), 56.0);
    path((330.0, 368.0), (150.0, 420.0), (-20.0, 440.0), 52.0);
    fill(0xcfdcee);
    for i in 0..7 {
        let f = i as f32;
        ell(468.0 + (i % 2) as f32 * 16.0 - f * 4.0, 528.0 - f * 22.0, 4.0, 2.2);
    }

    // mid-ground pines (props stand in front of these)
    pine(505.0, 322.0, 0.8);
    pine(700.0, 318.0, 0.85);
    pine(812.0, 320.0, 0.7);
    pine(934.0, 322.0, 0.8);
    pine(40.0, 322.0, 0.75);

    lodge(t);
    signpost(70.0, 352.0, "< Summit");
    signpost(890.0, 352.0, "Pond >");
}

fn lodge(t: f32) {
    chimney_stone(350.0, 128.0, t);
    fill(0x9a6236);
    stroke(INK, 2.5);
    rrect_s(150.0, 200.0, 240.0, 142.0, 6.0);
    stroke_a(0x5c3a22, 0.7, 2.0);
    let mut y = 216.0;
    while y < 342.0 {
        line(152.0, y, 388.0, y);
        y += 17.0;
    }
    stroke(INK, 2.0);
    let mut y = 208.0;
    while y < 340.0 {
        fill(0xd9a066);
        circ_s(150.0, y, 6.5);
        circ_s(390.0, y, 6.5);
        y += 17.0;
    }
    snow_roof(132.0, 408.0, 120.0, 206.0, 0x3f6e4e);
    board("Frostpine Lodge", 270.0, 186.0, 13.0, 0xfff1d6, 0x2d5a3c);
    lights((156.0, 210.0), (384.0, 210.0), 10.0, 10, t);
    // glowing windows
    for wx in [195.0f32, 352.0] {
        fill_a(0xffc94a, 0.22 + 0.05 * (t * 2.0 + wx).sin());
        circ(wx, 276.0, 34.0);
        window(wx, 276.0);
        fill(0xffffff);
        rrect(wx - 26.0, 294.0, 52.0, 7.0, 3.5);
    }
    door(275.0, 342.0, 0x5a3a22);
    // wreath
    stroke(0x2f8f57, 6.0);
    begin();
    move_to(275.0 + 11.0, 290.0);
    quad_to(275.0 + 11.0, 279.0, 275.0, 279.0);
    quad_to(264.0, 279.0, 264.0, 290.0);
    quad_to(264.0, 301.0, 275.0, 301.0);
    quad_to(286.0, 301.0, 286.0, 290.0);
    paint(STROKE);
    fill(0xe0483e);
    poly(&[(275.0, 300.0), (268.0, 296.0), (268.0, 306.0)]);
    poly(&[(275.0, 300.0), (282.0, 296.0), (282.0, 306.0)]);
}

fn chimney_stone(x: f32, top: f32, t: f32) {
    fill(0x9aa3b0);
    stroke(INK, 2.5);
    rrect_s(x - 14.0, top, 28.0, 50.0, 3.0);
    stroke_a(0x6b7484, 0.8, 1.5);
    line(x - 14.0, top + 14.0, x + 14.0, top + 14.0);
    line(x - 14.0, top + 28.0, x + 14.0, top + 28.0);
    line(x, top, x, top + 14.0);
    line(x - 6.0, top + 14.0, x - 6.0, top + 28.0);
    fill(0xffffff);
    rrect(x - 17.0, top - 6.0, 34.0, 9.0, 4.5);
    smoke(x, top - 8.0, t);
}
