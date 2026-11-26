//! Summit Slopes: the big hill and the Sled Dash start gate.
use super::*;

pub fn draw(t: f32) {
    fill(0xa9d8ff);
    rect(0.0, 0.0, 960.0, 330.0);
    clouds(t + 40.0, 60.0);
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
    // a tiny sledder whizzing down the slope now and then
    let k = (t * 0.22) % 1.0;
    if k < 0.6 {
        let s = k / 0.6;
        let (x, y) = (40.0 + s * 340.0, 150.0 + s * s * 150.0 + s * 20.0);
        fill(0x39c5e8);
        stroke(INK, 2.0);
        rrect_s(x - 10.0, y - 2.0, 20.0, 5.0, 2.5);
        fill(0x2a3445);
        circ_s(x, y - 9.0, 6.0);
        fill(0xffffff);
        circ(x + 2.0, y - 9.0, 3.0);
    }
    ground();
    // start gate with a fluttering checkered banner
    fill(0xe0483e);
    stroke(INK, 2.5);
    rrect_s(232.0, 232.0, 14.0, 110.0, 4.0);
    rrect_s(374.0, 232.0, 14.0, 110.0, 4.0);
    fill(0xffffff);
    stroke(INK, 2.5);
    rrect_s(222.0, 214.0, 176.0, 40.0, 8.0);
    for c in 0..11 {
        for r in 0..2 {
            if (c + r) % 2 == 0 {
                let wave = (t * 4.0 + c as f32 * 0.6).sin() * 1.5;
                fill(INK);
                rect(226.0 + c as f32 * 15.3, 218.0 + r as f32 * 16.0 + wave, 15.3, 16.0);
            }
        }
    }
    fill(0xffd23f);
    stroke(INK, 2.5);
    rrect_s(272.0, 222.0, 76.0, 24.0, 6.0);
    fill(0x7a3b2a);
    text("START", 310.0, 235.0, 15.0, C, true);
    // pennants on the posts
    for (px, ph, d) in [(239.0f32, 0.0f32, -1.0f32), (381.0, 1.3, 1.0)] {
        stroke(INK, 2.0);
        line(px, 214.0, px, 192.0);
        let w = (t * 5.0 + ph).sin() * 4.0;
        fill(0xffd23f);
        poly_s(&[(px, 192.0), (px + d * 24.0, 197.0 + w), (px, 204.0)]);
    }
    // parked sled
    fill(0x39c5e8);
    rrect_s(280.0, 316.0, 60.0, 12.0, 6.0);
    stroke(INK, 3.0);
    line(276.0, 334.0, 344.0, 334.0);
    signpost(70.0, 352.0, "< Trail");
    signpost(890.0, 352.0, "Plaza >");
}
