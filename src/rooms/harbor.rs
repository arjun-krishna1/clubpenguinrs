//! Icicle Harbor: the waterfront, lighthouse and the Fish Fling stall.
use super::*;

pub fn draw(t: f32) {
    fill(0xbfe6ff);
    rect(0.0, 0.0, 960.0, 180.0);
    clouds(t, 60.0);
    gull(t, 0.0);
    gull(t, 4.5);
    fill(0x3d8fd1);
    rect(0.0, 170.0, 960.0, 160.0);
    fill(0x5aa6e0);
    rect(0.0, 170.0, 960.0, 10.0);
    stroke_a(0xffffff, 0.5, 2.5);
    for i in 0..14 {
        let x = (i as f32 * 139.0 + t * 18.0) % 1000.0 - 20.0;
        let y = 190.0 + (i % 5) as f32 * 26.0;
        begin();
        move_to(x, y);
        quad_to(x + 12.0, y - 7.0, x + 24.0, y);
        paint(STROKE);
    }
    // lighthouse, with a slowly sweeping beam
    let sweep = (t * 0.9).sin();
    fill_a(0xfff3a8, 0.22 * sweep.abs());
    let dir = if sweep > 0.0 { 1.0 } else { -1.0 };
    poly(&[(130.0, 98.0), (130.0 + dir * 300.0, 60.0), (130.0 + dir * 300.0, 140.0)]);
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
    fill_a(0xffe26b, 0.25 + 0.2 * sweep.abs());
    circ(130.0, 99.0, 26.0);
    // boat
    let bob = (t * 1.5).sin() * 4.0;
    fill(0xb5553a);
    stroke(INK, 2.5);
    poly_s(&[(380.0, 250.0 + bob), (520.0, 250.0 + bob), (496.0, 284.0 + bob), (400.0, 284.0 + bob)]);
    fill(0xffffff);
    rect(404.0, 258.0 + bob, 90.0, 6.0);
    fill(0x8a5a3c);
    rect(446.0, 170.0 + bob, 6.0, 80.0);
    fill(0xffffff);
    poly_s(&[(454.0, 174.0 + bob), (454.0, 240.0 + bob), (506.0, 240.0 + bob)]);
    let fl = (t * 5.0).sin() * 3.0;
    fill(0xffd23f);
    poly(&[(452.0, 170.0 + bob), (474.0, 175.0 + bob + fl), (452.0, 181.0 + bob)]);
    // bobbing buoy
    let bb = (t * 2.1 + 1.0).sin() * 3.0;
    fill(0xe0483e);
    stroke(INK, 2.5);
    poly_s(&[(262.0, 300.0 + bb), (278.0, 300.0 + bb), (272.0, 270.0 + bb), (268.0, 270.0 + bb)]);
    fill(0xffe26b);
    circ(270.0, 266.0 + bb, 4.0 + (t * 3.0).sin().max(0.0) * 2.0);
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
    // Fish Fling stall: the painted sign is a fish, the hotspot says "Play"
    fill(0xd9a066);
    stroke(INK, 2.5);
    rrect_s(650.0, 250.0, 140.0, 92.0, 6.0);
    for i in 0..7 {
        fill(if i % 2 == 0 { 0xe0483e } else { 0xffffff });
        let x = 636.0 + i as f32 * 24.0;
        poly_s(&[(x, 222.0), (x + 24.0, 222.0), (x + 24.0, 256.0), (x + 12.0, 266.0), (x, 256.0)]);
    }
    fill(0xfff1d6);
    stroke(INK, 2.5);
    rrect_s(672.0, 280.0, 96.0, 44.0, 8.0);
    let wig = (t * 4.0).sin() * 0.12;
    fish(720.0, 302.0, 1.0, wig);
    // bucket of fish by the stall
    fill(0x9aa3b0);
    stroke(INK, 2.5);
    poly_s(&[(800.0, 316.0), (836.0, 316.0), (832.0, 344.0), (804.0, 344.0)]);
    fish(810.0, 312.0, 0.5, -0.5);
    fish(826.0, 310.0, 0.5, 0.6);
    signpost(70.0, 352.0, "< Plaza");
}

fn fish(x: f32, y: f32, s: f32, rot: f32) {
    save();
    translate(x, y);
    rotate(rot);
    scale(s, s);
    fill(0xf59a23);
    stroke(INK, 2.5);
    poly_s(&[(18.0, 0.0), (34.0, -12.0), (34.0, 12.0)]);
    ell_s(0.0, 0.0, 24.0, 13.0);
    fill(INK);
    circ(-12.0, -3.0, 3.0);
    restore();
}

fn gull(t: f32, off: f32) {
    let x = ((t + off) * 38.0) % 1240.0 - 140.0;
    let y = 110.0 + ((t + off) * 0.7).sin() * 16.0 + off * 6.0;
    let flap = ((t + off) * 7.0).sin() * 6.0;
    stroke(INK, 2.5);
    begin();
    move_to(x - 16.0, y - flap);
    quad_to(x - 7.0, y - 9.0, x, y);
    quad_to(x + 7.0, y - 9.0, x + 16.0, y - flap);
    paint(STROKE);
}
