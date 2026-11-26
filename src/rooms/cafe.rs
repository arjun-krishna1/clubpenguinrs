//! Cocoa Cafe: warm interior with the counter where Cocoa Rush is played.
use super::*;

pub fn draw(t: f32) {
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
    // windows with a snowy view (snow drifts past inside the frame)
    for wx in [140.0, 820.0] {
        fill(0xbfe6ff);
        stroke(0x5c3a22, 5.0);
        rrect_s(wx - 60.0, 70.0, 120.0, 110.0, 10.0);
        fill(0xffffff);
        ell(wx, 180.0, 56.0, 22.0);
        for i in 0..7 {
            let f = i as f32;
            let sx = wx - 50.0 + (f * 37.0) % 100.0 + (t + f).sin() * 4.0;
            let sy = 78.0 + (f * 23.0 + t * 22.0) % 80.0;
            circ(sx, sy, 2.0);
        }
        stroke(0x5c3a22, 4.0);
        line(wx, 70.0, wx, 180.0);
        fill(0xc0453b);
        stroke(INK, 2.0);
        poly_s(&[(wx - 66.0, 62.0), (wx - 40.0, 62.0), (wx - 54.0, 150.0), (wx - 66.0, 150.0)]);
        poly_s(&[(wx + 66.0, 62.0), (wx + 40.0, 62.0), (wx + 54.0, 150.0), (wx + 66.0, 150.0)]);
    }
    lights((0.0, 42.0), (360.0, 42.0), 16.0, 9, t);
    lights((600.0, 42.0), (960.0, 42.0), 16.0, 9, t + 1.0);
    // menu board
    fill(0x2f3b33);
    stroke(0x5c3a22, 5.0);
    rrect_s(380.0, 50.0, 200.0, 110.0, 8.0);
    fill(0xf2f8ff);
    text("TODAY", 480.0, 76.0, 16.0, C, true);
    text("Hot cocoa .... 2", 480.0, 104.0, 14.0, C, false);
    text("Fish muffin .. 3", 480.0, 126.0, 14.0, C, false);
    fill(0xffd23f);
    text("Helpers wanted!", 480.0, 146.0, 12.0, C, true);
    // counter
    fill(0x6e4428);
    stroke(INK, 2.5);
    rrect_s(300.0, 232.0, 360.0, 92.0, 8.0);
    fill(0xd9a066);
    rrect_s(290.0, 222.0, 380.0, 22.0, 8.0);
    // mug emblem on the counter front
    fill(0xfff1d6);
    stroke(INK, 2.5);
    rrect_s(462.0, 262.0, 30.0, 32.0, 6.0);
    ell_s(494.0, 278.0, 7.0, 9.0);
    fill(0x7a3b2a);
    ell(477.0, 268.0, 11.0, 3.5);
    stroke_a(0xfff1d6, 0.8, 2.0);
    for k in 0..2 {
        let kx = 471.0 + k as f32 * 12.0;
        let w = (t * 2.5 + k as f32).sin() * 3.0;
        begin();
        move_to(kx, 258.0);
        quad_to(kx + w, 250.0, kx, 242.0 + 6.0);
        paint(STROKE);
    }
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
