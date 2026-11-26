# Waddle Cove

An original snowy penguin hangout for the browser, written in Rust and compiled
to WebAssembly: waddle between rooms, chat, emote, throw snowballs, play
minigames for coins and spend them on hats. Play solo with the resident
penguins, or run the small relay server to meet other players.

## Build

```bash
./build.sh          # -> web/game.wasm (needs the wasm32-unknown-unknown target)
```

## Play solo (static hosting)

Any static file server works; the game runs fully offline with NPC residents.

```bash
python3 -m http.server -d web 8080
```

Open http://localhost:8080. The HUD shows **offline** next to the room name (the
page tries the multiplayer socket once, quietly, and stays solo if there is none).

## Play together (multiplayer server)

`server/` is a separate Cargo package (the game crate itself stays
dependency-free). It serves `web/` and relays room presence over a WebSocket at
`/ws`, on the same port:

```bash
./build.sh
cd server && cargo run --release
```

Open http://localhost:8080 in two windows (or on two machines). The HUD dot
turns green and shows how many penguins are online; everyone in the same room
sees each other waddle, chat, emote, wave, dance, throw snowballs and change
their look. If the server restarts, pages reconnect on their own.

Settings (environment variables):

| Variable  | Default            | Meaning                                         |
|-----------|--------------------|-------------------------------------------------|
| `ADDR`    | `127.0.0.1:8080`   | Listen address; use `0.0.0.0:8080` for your LAN |
| `WEB_DIR` | `../web` (repo)    | Directory served over HTTP                      |

For HTTPS put it behind any reverse proxy that forwards WebSocket upgrades on
`/ws`; the page uses `wss://` automatically when loaded over HTTPS. Add `?offline`
to the page URL to force solo play.

The server is deliberately small and strict: names are capped at 14 characters
and chat at 70, control/invisible characters and the `|` delimiter are stripped,
coordinates are clamped to the 960x600 world, colour/hat/room indices are
validated, chat, snowballs and overall messages are rate-limited per
connection, connections are capped (200 total, 8 per address), idle sockets
are closed after 60 s, and malformed lines are dropped. Coins and purchases
never leave the browser, so the server never trusts or relays them.

The wire protocol (one `|`-separated text line per message) is documented and
implemented in [`src/net.rs`](src/net.rs), which the server compiles too.
Protocol and relay tests: `cd server && cargo test`.

See [DESIGN.md](DESIGN.md) for the design and code layout.
