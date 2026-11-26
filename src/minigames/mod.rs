//! Coin-earning minigames. Each game lives in its own file and implements
//! [`Minigame`]; register new games in [`create`].
use crate::gfx::*;
use crate::Rng;

mod fish;
mod sled;

pub const FISH: usize = 0;
pub const SLED: usize = 1;

/// Per-frame input handed to the running minigame (logical 960x600 coords).
#[allow(dead_code)]
pub struct Input {
    /// -1, 0 or 1 from the arrow / A-D keys.
    pub dir: f32,
    /// -1 (up), 0 or 1 (down) from the arrow / W-S keys.
    pub dir_y: f32,
    pub mouse: (f32, f32),
    /// True if the pointer moved since the last frame.
    pub mouse_moved: bool,
    /// A click that happened since the last frame (Quit is handled by the host).
    pub click: Option<(f32, f32)>,
}

/// The player's current look, so games can draw their penguin.
#[derive(Clone, Copy)]
pub struct Look { pub color: u32, pub hat: u8 }

pub trait Minigame {
    fn title(&self) -> &'static str;
    fn update(&mut self, dt: f32, rng: &mut Rng, inp: &Input);
    /// Draw the whole 960x600 frame, including the HUD (see [`hud`]).
    fn draw(&self, look: Look, t: f32);
    /// Once true the host shows the result panel and pays out `coins()`.
    fn done(&self) -> bool;
    fn coins(&self) -> u32;
}

pub fn create(id: usize) -> Option<Box<dyn Minigame>> {
    match id {
        FISH => Some(Box::new(fish::FishGame::new())),
        SLED => Some(Box::new(sled::SledGame::new())),
        _ => None,
    }
}

/// Standard HUD: two text slots, up to three hearts and the Quit button.
pub fn hud(left: &str, mid: &str, lives: i32) {
    fill_a(0x16263a, 0.55);
    rrect(10.0, 10.0, 330.0, 36.0, 18.0);
    fill(0xffffff);
    text(left, 26.0, 29.0, 16.0, L, true);
    text(mid, 190.0, 29.0, 16.0, L, true);
    for i in 0..3 {
        if i < lives { fill(0xe8456b) } else { fill_a(0xffffff, 0.3) }
        heart(374.0 + i as f32 * 30.0, 27.0, 9.0);
    }
    button("Quit", 868.0, 10.0, 80.0, 34.0, 0xe0483e, false);
}

pub const QUIT: (f32, f32, f32, f32) = (868.0, 10.0, 80.0, 38.0);

