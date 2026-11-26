//! Snowdrift Plaza: the town square, with the cafe, the hat shop and the
//! gate north into the pines.
use super::*;

pub fn draw(t: f32) {
    fill(0xbfe6ff);
    rect(0.0, 0.0, 960.0, 330.0);
    fill(0xd3efff);
    rect(0.0, 230.0, 960.0, 100.0);
    fill_a(0xfff6c9, 0.35);
    circ(820.0, 80.0, 52.0);
    fill(0xfff6c9);
    circ(820.0, 80.0, 38.0);
    clouds(t, 70.0);
    mountains(0x9cc3e8);
    ground();

    // the path north and the pines beyond the gate
    for (i, x) in [398.0f32, 432.0, 500.0, 534.0].iter().enumerate() {
        far_pine(*x, 318.0, 58.0 + (i % 2) as f32 * 14.0, 0x7fb08f);
    }
    pine(466.0, 312.0, 0.62);
    fill(0xe1ecf8);
    poly(&[(420.0, 352.0), (512.0, 352.0), (490.0, 300.0), (444.0, 300.0)]);
    fill(0xd3e2f3);
    for i in 0..4 {
        let f = i as f32;
        ell(456.0 + (i % 2) as f32 * 18.0, 344.0 - f * 12.0, 4.0, 2.0);
    }
    gate(t);

    // Cocoa Cafe
    chimney(345.0, 112.0, 44.0, t);
    fill(0xc9744a);
    stroke(INK, 2.5);
    rrect_s(180.0, 180.0, 200.0, 162.0, 8.0);
    snow_roof(162.0, 398.0, 104.0, 186.0, 0x7a3b2a);
    board("Cocoa Cafe", 280.0, 160.0, 14.0, 0xfff1d6, 0x5a2d1c);
    // striped awning over the door
    for i in 0..5 {
        fill(if i % 2 == 0 { 0xfff1d6 } else { 0xe0483e });
        stroke(INK, 2.0);
        let x = 238.0 + i as f32 * 17.0;
        poly_s(&[(x, 228.0), (x + 17.0, 228.0), (x + 17.0, 244.0), (x + 8.5, 250.0), (x, 244.0)]);
    }
    door(280.0, 342.0, 0x5a2d1c);
    window(212.0, 280.0);
    window(348.0, 280.0);
    mug_sign(212.0, 222.0, t);

    // Hat Hut
    fill(0x6d8fd6);
    stroke(INK, 2.5);
    rrect_s(550.0, 200.0, 200.0, 142.0, 8.0);
    snow_roof(532.0, 768.0, 130.0, 206.0, 0x3d5aa8);
    board("Hat Hut", 650.0, 182.0, 14.0, 0xfff1d6, 0x2e4380);
    door(650.0, 342.0, 0x2e4380);
    hat_window(585.0, 284.0, 0);
    hat_window(715.0, 284.0, 1);

    signpost(70.0, 352.0, "< Summit");
    signpost(890.0, 352.0, "Harbor >");
}

/// Log archway marking the trail into the woods.
fn gate(t: f32) {
    fill(0x8a5a3c);
    stroke(INK, 2.5);
    rrect_s(414.0, 246.0, 14.0, 100.0, 4.0);
    rrect_s(502.0, 246.0, 14.0, 100.0, 4.0);
    rrect_s(404.0, 238.0, 122.0, 16.0, 6.0);
    fill(0xffffff);
    rrect(402.0, 232.0, 126.0, 8.0, 4.0);
    circ(421.0, 244.0, 7.0);
    circ(509.0, 244.0, 7.0);
    bunting((428.0, 256.0), (502.0, 256.0), 10.0, 5, t);
    // little carved pine plaque
    fill(0xd9a066);
    stroke(INK, 2.0);
    rrect_s(451.0, 214.0, 28.0, 22.0, 5.0);
    fill(0x2f8f57);
    poly(&[(458.0, 231.0), (472.0, 231.0), (465.0, 218.0)]);
}

/// Hanging mug sign by the cafe door, gently swinging.
fn mug_sign(x: f32, y: f32, t: f32) {
    let a = (t * 1.6).sin() * 0.08;
    stroke(INK, 2.0);
    line(x - 10.0, y - 14.0, x - 10.0 + a * 40.0, y - 4.0);
    line(x + 10.0, y - 14.0, x + 10.0 + a * 40.0, y - 4.0);
    let x = x + a * 40.0;
    fill(0xfff1d6);
    stroke(INK, 2.5);
    rrect_s(x - 16.0, y - 4.0, 28.0, 24.0, 5.0);
    ell_s(x + 14.0, y + 8.0, 6.0, 7.0);
    fill(0x7a3b2a);
    ell(x - 2.0, y, 10.0, 3.0);
    fill(0xffffff);
    circ(x - 6.0, y - 2.0, 3.0);
    circ(x + 1.0, y - 3.0, 3.0);
}

/// Shop window with a hat on display.
fn hat_window(x: f32, y: f32, kind: u8) {
    fill(0xffe9a3);
    stroke(INK, 2.5);
    rrect_s(x - 24.0, y - 22.0, 48.0, 44.0, 6.0);
    fill(0xc48a4f);
    rect(x - 22.0, y + 12.0, 44.0, 8.0);
    stroke(INK, 2.0);
    if kind == 0 {
        fill(0x2a3445);
        rrect_s(x - 11.0, y - 14.0, 22.0, 22.0, 3.0);
        rrect_s(x - 17.0, y + 6.0, 34.0, 6.0, 3.0);
        fill(0xe0483e);
        rect(x - 10.0, y + 1.0, 20.0, 4.0);
    } else {
        fill(0xe0483e);
        begin();
        move_to(x - 15.0, y + 10.0);
        quad_to(x - 15.0, y - 12.0, x, y - 12.0);
        quad_to(x + 15.0, y - 12.0, x + 15.0, y + 10.0);
        close();
        paint(BOTH);
        fill(0xffffff);
        rrect_s(x - 17.0, y + 4.0, 34.0, 8.0, 4.0);
        circ_s(x, y - 14.0, 5.0);
    }
}
