# Waddle Cove — design

A browser penguin hangout in the classic mid-2000s "snowy virtual world" genre:
click to waddle between rooms, chat in speech bubbles, emote, throw snowballs,
play minigames for coins, spend coins on your look. Written in Rust, compiled to
WebAssembly, drawn on a 2D canvas.

**Originality rule (applies to every contributor):** this is an original world.
Same genre and mechanics as the games that inspired it, but no names, characters,
rooms, art, music or minigame designs copied from Club Penguin or any other
existing game. Invent new ones.

## Pillars

1. **Instant and friendly** — one click to play, no account, everything readable by a child.
2. **A place, not a menu** — rooms are joined by doors and signposts; the map is a shortcut.
3. **Coins loop** — minigames pay coins, coins buy cosmetics, cosmetics get shown off in rooms.
4. **Other penguins** — rooms always feel inhabited: NPC residents offline, real players online.

## Look

Flat, bright vector cartoon. Thick dark-navy outlines (`gfx::INK`, 2.5px), rounded
shapes, pale blue snow shadows, warm wood and cocoa tones indoors. All art is drawn
in code with the `gfx` primitives — no image assets. Logical canvas is 960x600; the
bottom 56px (y >= 544) is the action bar, so rooms use y < 544.

## Architecture

```
web/index.html      JS host: canvas, input, localStorage, (WebSocket). No game logic.
src/gfx.rs          Safe wrappers over the JS canvas imports. Shared drawing helpers.
src/penguin.rs      Penguin avatar: walking, animations, bubbles, hats, drawing.
src/rooms/          Room data + scenery (one file per room): bounds, hotspots, props, residents, small talk.
src/minigames/      `Minigame` trait, `create(id)` registry, one file per game.
src/lib.rs          `Game` state machine (Title / World / Game), HUD, overlays, wasm exports.
server/             (workstream A) optional multiplayer relay, separate Cargo package.
```

The wasm crate has **zero dependencies** and must stay that way (no wasm-bindgen);
everything crosses the boundary through the `extern "C"` imports in `gfx.rs` and
the `#[no_mangle]` exports at the bottom of `lib.rs`.

Build: `./build.sh` → `web/game.wasm`. Run solo: `python3 -m http.server -d web 8080`.
Run multiplayer: `cd server && cargo run --release` (serves `web/` and `/ws` on :8080).
`server/` compiles `src/net.rs` via `#[path]`, so `net.rs` must not use `crate::` imports.

### Frozen contracts

**Rooms** (`src/rooms.rs`) — `lib.rs` only uses these:
`COUNT`, `NAMES[i]`, `SPAWN[i]`, `PLAZA`, `bounds(room)`, `outdoors(room)`,
`hotspots(room) -> Vec<Hotspot>`, `props(room) -> &[Prop]`, `residents(room)`,
`SMALL_TALK`, `room_talk(room)`, `draw_bg(room, t)`, `draw_prop(&Prop)`,
`snowfall(t)`, `pine(x, y, s)`, and
`enum Act { None, Goto(room, x, y), Wardrobe, Play(minigame_id) }`.
The map overlay lists rooms `0..COUNT` in a 2-column grid (max 8 rooms).

**Minigames** (`src/minigames/mod.rs`) — `trait Minigame { title, update(dt, rng, &Input), draw(Look, t), done, coins }`.
The host owns the Quit button (`minigames::QUIT` rect) and the result panel, and
pays out `coins()` when the player leaves. Games draw the full 960x600 frame and
call `hud(..)`. Minigame ids: `0` Fish Fling, `1` Sled Dash, `2` Cocoa Rush,
`3` Floe Hop. `create(id)` returning `None` shows a "Coming soon!" toast.

**Save** — one `localStorage` string `name|color|hat|coins|owned_bitmask`.

## Workstreams (all three merged; kept as a record of ownership boundaries)

### A. Multiplayer — owns `src/lib.rs`, `src/net.rs`, `web/index.html`, `server/`, `README.md`, `build.sh`
Real penguins in rooms. A small Rust WebSocket server (`server/`, its own Cargo
package, also serves `web/` statically) relays join / move / chat / emote /
animation / snowball / look-change events per room. Client side: JS opens the
socket and forwards lines into wasm; a new `src/net.rs` parses/serialises a
simple line-based text protocol; `lib.rs` keeps a list of remote `Penguin`s for
the current room and draws them with everyone else. The game must still work
fully offline (static hosting, no server) with NPC residents. Server must cap
name/chat length, strip control characters, rate-limit chat, cap connections and
never trust client-reported coins. Show an online/offline indicator in the HUD.

### B. Minigames — owns `src/minigames/**`
Add **Cocoa Rush** (id 2, cafe: customers queue with drink orders shown as
icons; click ingredients to build the matching cocoa before their patience runs
out) and **Floe Hop** (id 3, pond: hop across drifting ice floes toward the far
bank, timing jumps; falling in costs a heart). Each ~40-60s, 3 hearts, payouts in
line with the existing games (roughly 40-120 coins for a good run). Polish Fish
Fling and Sled Dash (juice, difficulty ramp, clear feedback).

### C. World — owns `src/rooms.rs` (may become `src/rooms/`)
Grow the world from 4 to 7 rooms: **Pinewood Trail** (forest), **Frostpine
Lodge** (cosy interior with fireplace), **Glimmer Pond** (frozen pond; hosts the
Floe Hop hotspot `Act::Play(3)`). Add a Cocoa Rush hotspot `Act::Play(2)` at the
cafe counter. Wire exits so the world is a connected loop, add residents, props
and small talk per room, and polish existing scenery (e.g. building signs are
currently duplicated by the hotspot label).

### Later (not started)
Player home with placeable furniture, more clothing slots (scarves, held items),
buddy list, sound.
