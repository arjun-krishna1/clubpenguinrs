//! Thin safe wrappers over the canvas functions provided by the JS host.
#![allow(dead_code)]

#[link(wasm_import_module = "env")]
extern "C" {
    fn js_set_fill(rgb: u32, a: f32);
    fn js_set_stroke(rgb: u32, a: f32, w: f32);
    fn js_fill_rect(x: f32, y: f32, w: f32, h: f32);
    fn js_round_rect(x: f32, y: f32, w: f32, h: f32, r: f32, mode: u32);
    fn js_ellipse(x: f32, y: f32, rx: f32, ry: f32, rot: f32, mode: u32);
    fn js_begin();
    fn js_move(x: f32, y: f32);
    fn js_line(x: f32, y: f32);
    fn js_quad(cx: f32, cy: f32, x: f32, y: f32);
    fn js_close();
    fn js_paint(mode: u32);
    fn js_text(ptr: *const u8, len: usize, x: f32, y: f32, size: f32, align: u32, bold: u32);
    fn js_text_width(ptr: *const u8, len: usize, size: f32, bold: u32) -> f32;
    fn js_save();
    fn js_restore();
    fn js_translate(x: f32, y: f32);
    fn js_scale(x: f32, y: f32);
    fn js_rotate(a: f32);
    fn js_alpha(a: f32);
    fn js_storage_set(ptr: *const u8, len: usize);
    fn js_storage_get(ptr: *mut u8, cap: usize) -> usize;
    fn js_now() -> f64;
}

pub const FILL: u32 = 1;
pub const STROKE: u32 = 2;
pub const BOTH: u32 = 3;
pub const L: u32 = 0;
pub const C: u32 = 1;
pub const R: u32 = 2;
pub const INK: u32 = 0x16263a;

pub fn fill(rgb: u32) { unsafe { js_set_fill(rgb, 1.0) } }
pub fn fill_a(rgb: u32, a: f32) { unsafe { js_set_fill(rgb, a) } }
pub fn stroke(rgb: u32, w: f32) { unsafe { js_set_stroke(rgb, 1.0, w) } }
pub fn stroke_a(rgb: u32, a: f32, w: f32) { unsafe { js_set_stroke(rgb, a, w) } }
pub fn rect(x: f32, y: f32, w: f32, h: f32) { unsafe { js_fill_rect(x, y, w, h) } }
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) { unsafe { js_round_rect(x, y, w, h, r, FILL) } }
pub fn rrect_s(x: f32, y: f32, w: f32, h: f32, r: f32) { unsafe { js_round_rect(x, y, w, h, r, BOTH) } }
pub fn ell(x: f32, y: f32, rx: f32, ry: f32) { unsafe { js_ellipse(x, y, rx, ry, 0.0, FILL) } }
pub fn ell_s(x: f32, y: f32, rx: f32, ry: f32) { unsafe { js_ellipse(x, y, rx, ry, 0.0, BOTH) } }
pub fn ell_rs(x: f32, y: f32, rx: f32, ry: f32, rot: f32) { unsafe { js_ellipse(x, y, rx, ry, rot, BOTH) } }
pub fn ell_r(x: f32, y: f32, rx: f32, ry: f32, rot: f32) { unsafe { js_ellipse(x, y, rx, ry, rot, FILL) } }
pub fn circ(x: f32, y: f32, r: f32) { ell(x, y, r, r) }
pub fn circ_s(x: f32, y: f32, r: f32) { ell_s(x, y, r, r) }
pub fn begin() { unsafe { js_begin() } }
pub fn move_to(x: f32, y: f32) { unsafe { js_move(x, y) } }
pub fn line_to(x: f32, y: f32) { unsafe { js_line(x, y) } }
pub fn quad_to(cx: f32, cy: f32, x: f32, y: f32) { unsafe { js_quad(cx, cy, x, y) } }
pub fn close() { unsafe { js_close() } }
pub fn paint(mode: u32) { unsafe { js_paint(mode) } }

fn poly_mode(pts: &[(f32, f32)], mode: u32) {
    if pts.is_empty() { return; }
    begin();
    move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] { line_to(p.0, p.1); }
    close();
    paint(mode);
}
pub fn poly(pts: &[(f32, f32)]) { poly_mode(pts, FILL) }
pub fn poly_s(pts: &[(f32, f32)]) { poly_mode(pts, BOTH) }
pub fn line(x0: f32, y0: f32, x1: f32, y1: f32) {
    begin();
    move_to(x0, y0);
    line_to(x1, y1);
    paint(STROKE);
}

pub fn text(s: &str, x: f32, y: f32, size: f32, align: u32, bold: bool) {
    unsafe { js_text(s.as_ptr(), s.len(), x, y, size, align, bold as u32) }
}
pub fn text_w(s: &str, size: f32, bold: bool) -> f32 {
    unsafe { js_text_width(s.as_ptr(), s.len(), size, bold as u32) }
}
pub fn save() { unsafe { js_save() } }
pub fn restore() { unsafe { js_restore() } }
pub fn translate(x: f32, y: f32) { unsafe { js_translate(x, y) } }
pub fn scale(x: f32, y: f32) { unsafe { js_scale(x, y) } }
pub fn rotate(a: f32) { unsafe { js_rotate(a) } }
pub fn alpha(a: f32) { unsafe { js_alpha(a) } }
pub fn now() -> f64 { unsafe { js_now() } }

pub fn storage_set(s: &str) { unsafe { js_storage_set(s.as_ptr(), s.len()) } }
pub fn storage_get() -> String {
    let mut buf = [0u8; 256];
    let n = unsafe { js_storage_get(buf.as_mut_ptr(), buf.len()) }.min(buf.len());
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// Darken (f < 1) a 0xRRGGBB colour.
pub fn shade(c: u32, f: f32) -> u32 {
    let ch = |s: u32| (((c >> s) & 255) as f32 * f).min(255.0) as u32;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Heart centred on (x, y); uses the current fill.
pub fn heart(x: f32, y: f32, s: f32) {
    circ(x - s * 0.5, y - s * 0.25, s * 0.55);
    circ(x + s * 0.5, y - s * 0.25, s * 0.55);
    poly(&[(x - s * 1.02, y), (x + s * 1.02, y), (x, y + s * 1.15)]);
}

/// Rounded label with centred text.
pub fn pill(s: &str, x: f32, y: f32, size: f32, bg: u32, fg: u32, a: f32) {
    let w = text_w(s, size, true) + size * 1.4;
    let h = size * 1.8;
    fill_a(bg, a);
    rrect(x - w / 2.0, y - h / 2.0, w, h, h / 2.0);
    fill(fg);
    text(s, x, y + 1.0, size, C, true);
}

/// Button; returns nothing, hit-testing is done by the caller.
pub fn button(s: &str, x: f32, y: f32, w: f32, h: f32, bg: u32, hot: bool) {
    fill(shade(bg, 0.7));
    rrect(x, y + 3.0, w, h, 10.0);
    fill(if hot { shade(bg, 1.15) } else { bg });
    rrect(x, y, w, h, 10.0);
    fill(0xffffff);
    text(s, x + w / 2.0, y + h / 2.0 + 1.0, 16.0, C, true);
}

pub fn inside(p: (f32, f32), r: (f32, f32, f32, f32)) -> bool {
    p.0 >= r.0 && p.0 <= r.0 + r.2 && p.1 >= r.1 && p.1 <= r.1 + r.3
}
