//! Multiplayer wire protocol: one UTF-8 text line per WebSocket message,
//! fields separated by `|`. This file is self-contained (no `crate::` imports)
//! so the relay server in `server/` compiles the very same parser.
//!
//! Client -> server ("up"):
//! ```text
//! J|name|color|hat|room|x|y   join the world (first message on a connection)
//! M|x|y                       waddle towards a target
//! C|text                      chat bubble
//! E|n                         emote (1 = smile, 2 = heart)
//! A|n                         animation (1 = wave, 2 = dance)
//! S|x|y                       throw a snowball at a point
//! L|color|hat                 look changed
//! R|room|x|y                  moved to another room, appearing at x, y
//! P                           keep-alive
//! ```
//! Server -> client ("down"):
//! ```text
//! W|id                        welcome, this is your id
//! O|count                     players online in the whole world
//! I|room                      you are now in `room`; its occupants follow as N lines
//! N|id|name|color|hat|x|y     a penguin is in / entered your room
//! M|id|x|y  C|id|text  E|id|n  A|id|n  S|id|x|y  L|id|color|hat
//! X|id                        a penguin left your room
//! ```
//! Coordinates are integers in 0..=960 x 0..=600. Anything malformed is dropped.
#![allow(dead_code)]

pub const MAX_NAME: usize = 14;
pub const MAX_CHAT: usize = 70;
/// Longest line either side will look at (bytes).
pub const MAX_LINE: usize = 512;
/// Room indices are validated against this (the map shows at most 8 rooms).
pub const MAX_ROOMS: u8 = 8;
/// Must match `penguin::COLORS.len()` / `penguin::HATS.len()`.
pub const COLOR_COUNT: u8 = 10;
pub const HAT_COUNT: u8 = 5;
pub const EMOTE_MAX: u8 = 2;
pub const ANIM_MAX: u8 = 2;
pub const MAX_X: i32 = 960;
pub const MAX_Y: i32 = 600;

#[derive(Clone, Debug, PartialEq)]
pub enum Up {
    Join { name: String, color: u8, hat: u8, room: u8, x: i32, y: i32 },
    Move(i32, i32),
    Chat(String),
    Emote(u8),
    Anim(u8),
    Snow(i32, i32),
    Look(u8, u8),
    Room(u8, i32, i32),
    Ping,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Down {
    Welcome(u32),
    Online(u32),
    Enter(u8),
    Here { id: u32, name: String, color: u8, hat: u8, x: i32, y: i32 },
    Move(u32, i32, i32),
    Chat(u32, String),
    Emote(u32, u8),
    Anim(u32, u8),
    Snow(u32, i32, i32),
    Look(u32, u8, u8),
    Gone(u32),
}

/// Invisible / direction-changing characters that could be used to spoof text.
fn sneaky(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}')
}

/// Strips control characters, the `|` delimiter and invisible formatting
/// characters, collapses the result's outer whitespace and caps it at `max` chars.
pub fn clean(s: &str, max: usize) -> String {
    let kept: String = s.chars().filter(|&c| !c.is_control() && c != '|' && !sneaky(c)).collect();
    kept.trim().chars().take(max).collect::<String>().trim_end().to_string()
}

fn int(s: Option<&str>, lo: i32, hi: i32) -> Option<i32> {
    let v: i32 = s?.trim().parse().ok()?;
    Some(v.clamp(lo, hi))
}
fn x(s: Option<&str>) -> Option<i32> { int(s, 0, MAX_X) }
fn y(s: Option<&str>) -> Option<i32> { int(s, 0, MAX_Y) }
/// Index strictly below `n`.
fn idx(s: Option<&str>, n: u8) -> Option<u8> {
    let v: u8 = s?.trim().parse().ok()?;
    (v < n).then_some(v)
}
/// Small code in 1..=max.
fn code(s: Option<&str>, max: u8) -> Option<u8> {
    let v: u8 = s?.trim().parse().ok()?;
    (1..=max).contains(&v).then_some(v)
}
fn id(s: Option<&str>) -> Option<u32> { s?.parse().ok() }
fn name(s: Option<&str>) -> Option<String> {
    let n = clean(s?, MAX_NAME);
    Some(if n.is_empty() { "Penguin".to_string() } else { n })
}
fn chat(s: Option<&str>) -> Option<String> {
    let c = clean(s?, MAX_CHAT);
    (!c.is_empty()).then_some(c)
}

/// Splits a line into its tag and fields. Text fields come last so a stray
/// `|` inside them can never shift other fields (`splitn` keeps it, `clean` drops it).
fn fields(line: &str, n: usize) -> Option<(&str, core::str::SplitN<'_, char>)> {
    if line.len() > MAX_LINE { return None; }
    let line = line.trim_end_matches(['\r', '\n']);
    let mut it = line.splitn(n + 1, '|');
    let tag = it.next()?;
    Some((tag, it))
}

impl Up {
    pub fn parse(line: &str) -> Option<Up> {
        let (tag, mut f) = fields(line, 6)?;
        let m = match tag {
            "J" => {
                let name = name(f.next())?;
                Up::Join { name, color: idx(f.next(), COLOR_COUNT)?, hat: idx(f.next(), HAT_COUNT)?,
                    room: idx(f.next(), MAX_ROOMS)?, x: x(f.next())?, y: y(f.next())? }
            }
            "M" => Up::Move(x(f.next())?, y(f.next())?),
            "C" => {
                let rest: Vec<&str> = f.collect();
                return chat(Some(&rest.join(""))).map(Up::Chat);
            }
            "E" => Up::Emote(code(f.next(), EMOTE_MAX)?),
            "A" => Up::Anim(code(f.next(), ANIM_MAX)?),
            "S" => Up::Snow(x(f.next())?, y(f.next())?),
            "L" => Up::Look(idx(f.next(), COLOR_COUNT)?, idx(f.next(), HAT_COUNT)?),
            "R" => Up::Room(idx(f.next(), MAX_ROOMS)?, x(f.next())?, y(f.next())?),
            "P" => Up::Ping,
            _ => return None,
        };
        // Trailing junk means the line is not one we sent.
        f.next().is_none().then_some(m)
    }

    pub fn to_line(&self) -> String {
        match self {
            Up::Join { name, color, hat, room, x, y } => {
                format!("J|{}|{}|{}|{}|{}|{}", clean(name, MAX_NAME), color, hat, room, x, y)
            }
            Up::Move(x, y) => format!("M|{}|{}", x, y),
            Up::Chat(s) => format!("C|{}", clean(s, MAX_CHAT)),
            Up::Emote(n) => format!("E|{}", n),
            Up::Anim(n) => format!("A|{}", n),
            Up::Snow(x, y) => format!("S|{}|{}", x, y),
            Up::Look(c, h) => format!("L|{}|{}", c, h),
            Up::Room(r, x, y) => format!("R|{}|{}|{}", r, x, y),
            Up::Ping => "P".to_string(),
        }
    }
}

impl Down {
    pub fn parse(line: &str) -> Option<Down> {
        let (tag, mut f) = fields(line, 6)?;
        let m = match tag {
            "W" => Down::Welcome(id(f.next())?),
            "O" => Down::Online(id(f.next())?),
            "I" => Down::Enter(idx(f.next(), MAX_ROOMS)?),
            "N" => {
                let i = id(f.next())?;
                Down::Here { id: i, name: name(f.next())?, color: idx(f.next(), COLOR_COUNT)?,
                    hat: idx(f.next(), HAT_COUNT)?, x: x(f.next())?, y: y(f.next())? }
            }
            "M" => Down::Move(id(f.next())?, x(f.next())?, y(f.next())?),
            "C" => {
                let i = id(f.next())?;
                let rest: Vec<&str> = f.collect();
                return chat(Some(&rest.join(""))).map(|s| Down::Chat(i, s));
            }
            "E" => Down::Emote(id(f.next())?, code(f.next(), EMOTE_MAX)?),
            "A" => Down::Anim(id(f.next())?, code(f.next(), ANIM_MAX)?),
            "S" => Down::Snow(id(f.next())?, x(f.next())?, y(f.next())?),
            "L" => Down::Look(id(f.next())?, idx(f.next(), COLOR_COUNT)?, idx(f.next(), HAT_COUNT)?),
            "X" => Down::Gone(id(f.next())?),
            _ => return None,
        };
        f.next().is_none().then_some(m)
    }

    pub fn to_line(&self) -> String {
        match self {
            Down::Welcome(i) => format!("W|{}", i),
            Down::Online(n) => format!("O|{}", n),
            Down::Enter(r) => format!("I|{}", r),
            Down::Here { id, name, color, hat, x, y } => {
                format!("N|{}|{}|{}|{}|{}|{}", id, clean(name, MAX_NAME), color, hat, x, y)
            }
            Down::Move(i, x, y) => format!("M|{}|{}|{}", i, x, y),
            Down::Chat(i, s) => format!("C|{}|{}", i, clean(s, MAX_CHAT)),
            Down::Emote(i, n) => format!("E|{}|{}", i, n),
            Down::Anim(i, n) => format!("A|{}|{}", i, n),
            Down::Snow(i, x, y) => format!("S|{}|{}|{}", i, x, y),
            Down::Look(i, c, h) => format!("L|{}|{}|{}", i, c, h),
            Down::Gone(i) => format!("X|{}", i),
        }
    }
}

// ---------------------------------------------------------------- JS import

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn js_net_send(ptr: *const u8, len: usize);
}

/// Sends one protocol line over the host's WebSocket (dropped if it is closed).
pub fn send(m: &Up) {
    let line = m.to_line();
    #[cfg(target_arch = "wasm32")]
    unsafe { js_net_send(line.as_ptr(), line.len()) }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = line;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_strips_and_caps() {
        assert_eq!(clean("  hi|there\u{7}\n ", 70), "hithere");
        assert_eq!(clean("a\u{202E}b\u{200B}c", 70), "abc");
        assert_eq!(clean("abcdefghijklmnopqrstuvwxyz", MAX_NAME), "abcdefghijklmn");
        assert_eq!(clean("ab        cd", 4), "ab");
        assert_eq!(clean("\u{1}\u{2}", 10), "");
        assert_eq!(clean("ñandú 🐧", 10), "ñandú 🐧");
    }

    #[test]
    fn up_roundtrip() {
        let all = [
            Up::Join { name: "Pip".into(), color: 3, hat: 2, room: 1, x: 480, y: 440 },
            Up::Move(10, 20), Up::Chat("hello there".into()), Up::Emote(2), Up::Anim(1),
            Up::Snow(900, 100), Up::Look(9, 4), Up::Room(3, 700, 440), Up::Ping,
        ];
        for m in all { assert_eq!(Up::parse(&m.to_line()), Some(m)); }
    }

    #[test]
    fn down_roundtrip() {
        let all = [
            Down::Welcome(7), Down::Online(12), Down::Enter(2),
            Down::Here { id: 4, name: "Sleet".into(), color: 0, hat: 0, x: 0, y: 600 },
            Down::Move(4, 1, 2), Down::Chat(4, "yo".into()), Down::Emote(4, 1), Down::Anim(4, 2),
            Down::Snow(4, 3, 4), Down::Look(4, 1, 1), Down::Gone(4),
        ];
        for m in all { assert_eq!(Down::parse(&m.to_line()), Some(m)); }
    }

    #[test]
    fn up_validates() {
        assert_eq!(Up::parse("M|-50|9999"), Some(Up::Move(0, 600)));
        assert_eq!(Up::parse("M|1.5|2"), None);
        assert_eq!(Up::parse("M|1"), None);
        assert_eq!(Up::parse("M|1|2|3"), None);
        assert_eq!(Up::parse("E|0"), None);
        assert_eq!(Up::parse("E|3"), None);
        assert_eq!(Up::parse("A|2"), Some(Up::Anim(2)));
        assert_eq!(Up::parse("L|10|0"), None);
        assert_eq!(Up::parse("L|0|5"), None);
        assert_eq!(Up::parse("R|8|1|1"), None);
        assert_eq!(Up::parse("C|"), None);
        assert_eq!(Up::parse("C|  \u{7} "), None);
        assert_eq!(Up::parse("C|a|b|c"), Some(Up::Chat("abc".into())));
        assert_eq!(Up::parse(&format!("C|{}", "x".repeat(200))), Some(Up::Chat("x".repeat(MAX_CHAT))));
        assert_eq!(Up::parse(&"C|".repeat(400)), None);
        assert_eq!(Up::parse("Q|1"), None);
        assert_eq!(Up::parse(""), None);
        assert_eq!(Up::parse("P\r\n"), Some(Up::Ping));
        assert_eq!(
            Up::parse("J||0|0|0|5|5"),
            Some(Up::Join { name: "Penguin".into(), color: 0, hat: 0, room: 0, x: 5, y: 5 })
        );
        assert_eq!(Up::parse("J|Waddlesworth the Great|0|0|0|5|5").map(|m| match m {
            Up::Join { name, .. } => name,
            _ => String::new(),
        }), Some("Waddlesworth t".into()));
        assert_eq!(Up::parse("J|a|0|0|0|5"), None);
    }

    #[test]
    fn down_validates() {
        assert_eq!(Down::parse("M|x|1|2"), None);
        assert_eq!(Down::parse("C|3|hi|there"), Some(Down::Chat(3, "hithere".into())));
        assert_eq!(Down::parse("N|1|Bob|0|9|1|1"), None);
        assert_eq!(Down::parse("X|-1"), None);
    }
}
