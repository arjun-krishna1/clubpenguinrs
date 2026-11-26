//! Frostpine Lodge: a log-cabin sitting room with a crackling fireplace.
use super::*;

pub fn draw(t: f32) {
    // log wall
    let mut y = 0.0;
    let mut k = 0;
    while y < 320.0 {
        fill(if k % 2 == 0 { 0xb47a48 } else { 0xa66c3c });
        rect(0.0, y, 960.0, 30.0);
        fill_a(0xffffff, 0.08);
        rect(0.0, y + 3.0, 960.0, 6.0);
        stroke_a(0x6e4428, 0.6, 2.0);
        line(0.0, y + 30.0, 960.0, y + 30.0);
        y += 30.0;
        k += 1;
    }
    // floor
    fill(0x8f5a34);
    rect(0.0, 320.0, 960.0, 280.0);
    stroke_a(0x5c3a22, 0.4, 2.0);
    let mut y = 352.0;
    let mut row = 0;
    while y < 544.0 {
        line(0.0, y, 960.0, y);
        let off = if row % 2 == 0 { 0.0 } else { 90.0 };
        let mut x = off;
        while x < 960.0 {
            line(x, y - (if row == 0 { 32.0 } else { 44.0 }), x, y);
            x += 180.0;
        }
        y += 44.0;
        row += 1;
    }
    fill(0x5c3a22);
    rect(0.0, 314.0, 960.0, 10.0);

    lights((0.0, 52.0), (960.0, 52.0), 18.0, 22, t);
    skis(110.0, 190.0);
    fish_plaque(110.0, 92.0);
    window_view(700.0, t);
    bookshelf(820.0, 96.0);
    fireplace(330.0, t);

    // braided rug in front of the fire
    for (i, c) in [0xc0453b, 0xf2e2c4, 0x3f8a5a, 0xe8a33d, 0xc0453b].iter().enumerate() {
        let f = i as f32;
        fill(*c);
        ell(330.0, 425.0, 200.0 - f * 32.0, 56.0 - f * 9.0);
    }
    fill(0x4a2c17);
    rrect(420.0, 512.0, 120.0, 30.0, 8.0);
}

fn fireplace(x: f32, t: f32) {
    // chimney breast of rounded stones
    fill(0x8d97a8);
    stroke(INK, 2.5);
    rrect_s(x - 100.0, -10.0, 200.0, 340.0, 6.0);
    stroke(INK, 1.5);
    let mut r = 0;
    let mut y = 4.0;
    while y < 320.0 {
        let mut sx = x - 96.0 + if r % 2 == 0 { 0.0 } else { 18.0 };
        let mut j = 0;
        while sx < x + 90.0 {
            let w = 30.0 + ((r * 3 + j * 5) % 3) as f32 * 4.0;
            let w = w.min(x + 96.0 - sx);
            if w > 8.0 {
                fill([0x9aa3b0, 0xa9b1bd, 0x8a93a3][(r + j) % 3]);
                rrect_s(sx, y, w - 3.0, 20.0, 7.0);
            }
            sx += w;
            j += 1;
        }
        y += 23.0;
        r += 1;
    }
    // painting above the mantel
    fill(0xd9a066);
    stroke(INK, 2.5);
    rrect_s(x - 52.0, 76.0, 104.0, 74.0, 4.0);
    fill(0x5d7fc0);
    rect(x - 44.0, 84.0, 88.0, 58.0);
    fill(0xfff6c9);
    circ(x + 24.0, 100.0, 8.0);
    fill(0xffffff);
    poly(&[(x - 44.0, 142.0), (x - 14.0, 104.0), (x + 12.0, 132.0), (x + 24.0, 120.0), (x + 44.0, 142.0)]);
    // mantel
    fill(0x6e4428);
    stroke(INK, 2.5);
    rrect_s(x - 118.0, 170.0, 236.0, 18.0, 4.0);
    for (cx, h) in [(x - 90.0, 22.0f32), (x - 74.0, 16.0)] {
        fill(0xfff1d6);
        rrect_s(cx - 4.0, 170.0 - h, 8.0, h, 2.0);
        let fl = (t * 9.0 + cx).sin() * 1.5;
        fill(0xffd23f);
        ell(cx + fl * 0.3, 162.0 - h, 3.0, 5.0 + fl * 0.4);
    }
    // little clock
    fill(0xd9a066);
    stroke(INK, 2.5);
    rrect_s(x + 66.0, 140.0, 32.0, 30.0, 10.0);
    fill(0xffffff);
    circ_s(x + 82.0, 154.0, 10.0);
    stroke(INK, 1.5);
    let a = t * 0.5;
    line(x + 82.0, 154.0, x + 82.0 + a.cos() * 7.0, 154.0 + a.sin() * 7.0);
    line(x + 82.0, 154.0, x + 82.0, 148.0);
    // firebox
    fill(0x2b1d18);
    stroke(INK, 2.5);
    begin();
    move_to(x - 64.0, 322.0);
    line_to(x - 64.0, 250.0);
    quad_to(x - 64.0, 210.0, x, 210.0);
    quad_to(x + 64.0, 210.0, x + 64.0, 250.0);
    line_to(x + 64.0, 322.0);
    close();
    paint(BOTH);
    let glow = 0.25 + 0.06 * (t * 7.0).sin();
    fill_a(0xff8a2a, glow);
    ell(x, 300.0, 56.0, 30.0);
    // logs
    fill(0x6e4428);
    stroke(INK, 2.0);
    ell_rs(x - 14.0, 312.0, 30.0, 7.0, 0.12);
    ell_rs(x + 14.0, 312.0, 30.0, 7.0, -0.12);
    props::fire(x, 310.0, 1.0, t);
    // sparks
    for i in 0..3 {
        let k = (t * 0.8 + i as f32 * 0.33) % 1.0;
        fill_a(0xffd23f, 1.0 - k);
        circ(x + (t * 2.0 + i as f32 * 2.0).sin() * 14.0, 270.0 - k * 46.0, 2.0);
    }
    // hearth step and warm light on the floor
    fill(0x7d8796);
    stroke(INK, 2.5);
    rrect_s(x - 116.0, 318.0, 232.0, 18.0, 5.0);
    fill_a(0xffb347, 0.13 + 0.04 * (t * 6.0).sin());
    ell(x, 360.0, 200.0, 34.0);
    // fire screen posts
    stroke(INK, 2.0);
    fill(0x39485c);
    rrect_s(x - 70.0, 300.0, 6.0, 22.0, 2.0);
    rrect_s(x + 64.0, 300.0, 6.0, 22.0, 2.0);
}

fn window_view(x: f32, t: f32) {
    let (x0, y0, w, h) = (x - 90.0, 74.0, 180.0, 150.0);
    fill(0x4f6fb6);
    rect(x0, y0, w, h);
    fill(0x7d9bd3);
    rect(x0, y0 + 70.0, w, 80.0);
    fill(0xfff6c9);
    circ(x0 + 140.0, y0 + 30.0, 11.0);
    fill(0x3f5f8f);
    for i in 0..6 {
        far_pine(x0 + 10.0 + i as f32 * 33.0, y0 + 124.0, 40.0 + (i % 3) as f32 * 10.0, 0x2f4f7a);
    }
    fill(0xf2f8ff);
    ell(x, y0 + h, w * 0.6, 26.0);
    fill(0xffffff);
    for i in 0..16 {
        let f = i as f32;
        let sx = x0 + 6.0 + (f * 47.0) % (w - 12.0) + (t * 0.9 + f).sin() * 4.0;
        let sy = y0 + 4.0 + (f * 31.0 + t * (18.0 + (i % 3) as f32 * 6.0)) % (h - 10.0);
        circ(sx, sy, 1.6 + (i % 2) as f32 * 0.6);
    }
    // frame, mullions, sill
    stroke(0x5c3a22, 8.0);
    begin();
    move_to(x0, y0);
    line_to(x0 + w, y0);
    line_to(x0 + w, y0 + h);
    line_to(x0, y0 + h);
    close();
    paint(STROKE);
    stroke(0x5c3a22, 5.0);
    line(x, y0, x, y0 + h);
    line(x0, y0 + h / 2.0, x0 + w, y0 + h / 2.0);
    fill(0x6e4428);
    stroke(INK, 2.5);
    rrect_s(x0 - 14.0, y0 + h + 2.0, w + 28.0, 14.0, 4.0);
    // snow piled on the outside sill corners
    fill(0xffffff);
    ell(x0 + 18.0, y0 + h - 6.0, 16.0, 5.0);
    ell(x0 + w - 16.0, y0 + h - 6.0, 14.0, 5.0);
    // curtains
    fill(0xc0453b);
    stroke(INK, 2.0);
    poly_s(&[(x0 - 24.0, y0 - 14.0), (x0 + 16.0, y0 - 14.0), (x0 + 2.0, y0 + 90.0), (x0 + 6.0, y0 + h + 2.0), (x0 - 24.0, y0 + h + 2.0)]);
    poly_s(&[(x0 + w + 24.0, y0 - 14.0), (x0 + w - 16.0, y0 - 14.0), (x0 + w - 2.0, y0 + 90.0), (x0 + w - 6.0, y0 + h + 2.0), (x0 + w + 24.0, y0 + h + 2.0)]);
    fill(0x6e4428);
    rrect_s(x0 - 34.0, y0 - 20.0, w + 68.0, 9.0, 4.5);
}

fn bookshelf(x: f32, y: f32) {
    let (w, h) = (120.0, 222.0);
    fill(0x6e4428);
    stroke(INK, 2.5);
    rrect_s(x, y, w, h, 4.0);
    fill(0x4a2c17);
    rect(x + 8.0, y + 8.0, w - 16.0, h - 16.0);
    const COLS: [u32; 6] = [0xe0483e, 0x3f8ae0, 0xffd23f, 0x3fae5a, 0x8e52c7, 0xf08a24];
    for s in 0..4 {
        let sy = y + 8.0 + s as f32 * 52.0;
        let mut bx = x + 10.0;
        let mut j = 0usize;
        while bx < x + w - 18.0 {
            let bw = 9.0 + ((s * 5 + j * 3) % 4) as f32 * 2.0;
            let bh = 34.0 + ((s * 7 + j * 11) % 4) as f32 * 4.0;
            fill(COLS[(s * 2 + j) % 6]);
            stroke(INK, 1.5);
            rrect_s(bx, sy + 48.0 - bh, bw, bh, 2.0);
            bx += bw + 1.0;
            j += 1;
        }
        fill(0x8a5a3c);
        stroke(INK, 2.0);
        rrect_s(x + 4.0, sy + 46.0, w - 8.0, 7.0, 2.0);
    }
}

fn skis(x: f32, y: f32) {
    for (rot, c) in [(0.35f32, 0xe0483e), (-0.35, 0x3f8ae0)] {
        save();
        translate(x, y);
        rotate(rot);
        fill(c);
        stroke(INK, 2.5);
        rrect_s(-7.0, -80.0, 14.0, 160.0, 7.0);
        fill(0x2a3445);
        rect(-7.0, -6.0, 14.0, 12.0);
        restore();
    }
}

fn fish_plaque(x: f32, y: f32) {
    fill(0xd9a066);
    stroke(INK, 2.5);
    rrect_s(x - 46.0, y - 22.0, 92.0, 44.0, 10.0);
    fill(0x6fb6d9);
    poly_s(&[(x + 18.0, y), (x + 34.0, y - 12.0), (x + 34.0, y + 12.0)]);
    ell_s(x - 4.0, y, 26.0, 12.0);
    fill(INK);
    circ(x - 18.0, y - 3.0, 2.5);
}
