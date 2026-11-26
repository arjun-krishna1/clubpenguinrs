//! Waddle Cove relay: serves `web/` over HTTP and relays room presence over a
//! WebSocket at `/ws`, all on one port. One thread per connection; small and
//! boring on purpose.
//!
//! Environment: `ADDR` (default `127.0.0.1:8080`), `WEB_DIR` (default `../web`
//! next to this package).
#[path = "../../src/net.rs"]
mod net;
mod hub;

use hub::{Bucket, Hub};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{Error as WsError, Message};

/// Simultaneous players.
const MAX_PLAYERS: usize = 200;
/// Simultaneous players from one address.
const MAX_PER_IP: usize = 8;
/// Simultaneous plain HTTP requests being served.
const MAX_HTTP: usize = 64;
/// Close a socket that sent nothing (not even the client's keep-alive) for this long.
const IDLE: Duration = Duration::from_secs(60);
/// How often a connection thread wakes to flush outgoing lines.
const TICK: Duration = Duration::from_millis(15);
const MAX_HEADER: usize = 8 * 1024;
/// Drop the connection after this many rate-limited or malformed messages.
const MAX_STRIKES: u32 = 150;

struct Shared {
    hub: Mutex<Hub>,
    per_ip: Mutex<HashMap<IpAddr, usize>>,
    http: AtomicUsize,
    web: PathBuf,
}

fn main() {
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let web = std::env::var("WEB_DIR").map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("../web"));
    let web = web.canonicalize().unwrap_or_else(|e| {
        eprintln!("web directory {} not found: {e}", web.display());
        std::process::exit(1);
    });
    if !web.join("game.wasm").is_file() {
        eprintln!("warning: {}/game.wasm is missing - run ./build.sh in the repo root first", web.display());
    }
    let listener = TcpListener::bind(&addr).unwrap_or_else(|e| {
        eprintln!("cannot listen on {addr}: {e}");
        std::process::exit(1);
    });
    println!("Waddle Cove server on http://{addr}  (serving {}, websocket at /ws)", web.display());
    let shared = Arc::new(Shared { hub: Mutex::new(Hub::default()), per_ip: Mutex::default(), http: AtomicUsize::new(0), web });
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let shared = shared.clone();
        let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || {
            let _ = serve(stream, &shared);
        });
    }
}

/// A stream that first replays bytes we already read while sniffing the request.
struct Replay { buf: Vec<u8>, pos: usize, s: TcpStream }

impl Read for Replay {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos < self.buf.len() {
            let n = out.len().min(self.buf.len() - self.pos);
            out[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
            self.pos += n;
            return Ok(n);
        }
        self.s.read(out)
    }
}
impl Write for Replay {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.s.write(b) }
    fn flush(&mut self) -> io::Result<()> { self.s.flush() }
}

fn serve(mut s: TcpStream, sh: &Shared) -> io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))?;
    let _ = s.set_nodelay(true);
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        if buf.len() > MAX_HEADER { return respond(&mut s, 431, "text/plain", b"headers too large", false); }
        let n = s.read(&mut chunk)?;
        if n == 0 { return Ok(()); }
        buf.extend_from_slice(&chunk[..n]);
    }
    let head = String::from_utf8_lossy(&buf).into_owned();
    let mut lines = head.split("\r\n");
    let mut req = lines.next().unwrap_or("").split(' ');
    let (method, target) = (req.next().unwrap_or(""), req.next().unwrap_or("/"));
    let path = target.split(['?', '#']).next().unwrap_or("/");
    let upgrade = lines.take_while(|l| !l.is_empty()).any(|l| {
        let l = l.to_ascii_lowercase();
        l.starts_with("upgrade:") && l.contains("websocket")
    });
    if upgrade {
        if path != "/ws" { return respond(&mut s, 404, "text/plain", b"not found", false); }
        return play(Replay { buf, pos: 0, s }, sh);
    }
    let head_only = method == "HEAD";
    if method != "GET" && !head_only { return respond(&mut s, 405, "text/plain", b"method not allowed", false); }
    if sh.http.fetch_add(1, Ordering::SeqCst) >= MAX_HTTP {
        sh.http.fetch_sub(1, Ordering::SeqCst);
        return respond(&mut s, 503, "text/plain", b"busy", false);
    }
    let r = static_file(&mut s, &sh.web, path, head_only);
    sh.http.fetch_sub(1, Ordering::SeqCst);
    r
}

fn static_file(s: &mut TcpStream, web: &Path, path: &str, head_only: bool) -> io::Result<()> {
    let rel = path.trim_start_matches('/');
    let rel = if rel.is_empty() { "index.html" } else { rel };
    let safe = rel.split('/').all(|seg| !seg.is_empty() && !seg.starts_with('.'))
        && rel.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b));
    let file = web.join(rel);
    let ok = safe && file.canonicalize().map(|f| f.starts_with(web) && f.is_file()).unwrap_or(false);
    if !ok { return respond(s, 404, "text/plain", b"not found", head_only); }
    let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
    let ctype = match ext {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    };
    let body = std::fs::read(&file)?;
    respond(s, 200, ctype, &body, head_only)
}

fn respond(s: &mut TcpStream, code: u16, ctype: &str, body: &[u8], head_only: bool) -> io::Result<()> {
    let reason = match code {
        200 => "OK", 404 => "Not Found", 405 => "Method Not Allowed", 431 => "Request Header Fields Too Large",
        _ => "Service Unavailable",
    };
    let head = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\n\
         X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes())?;
    if !head_only { s.write_all(body)?; }
    s.flush()
}

/// Releases a per-address slot when the connection ends, however it ends.
struct IpSlot<'a> { ip: IpAddr, map: &'a Mutex<HashMap<IpAddr, usize>> }
impl Drop for IpSlot<'_> {
    fn drop(&mut self) {
        let mut m = self.map.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = m.get_mut(&self.ip) {
            *n -= 1;
            if *n == 0 { m.remove(&self.ip); }
        }
    }
}

fn play(mut r: Replay, sh: &Shared) -> io::Result<()> {
    let ip = r.s.peer_addr()?.ip();
    {
        let full = sh.hub.lock().unwrap_or_else(|e| e.into_inner()).len() >= MAX_PLAYERS;
        let mut m = sh.per_ip.lock().unwrap_or_else(|e| e.into_inner());
        let n = m.entry(ip).or_insert(0);
        if full || *n >= MAX_PER_IP {
            if *n == 0 { m.remove(&ip); }
            drop(m);
            return respond(&mut r.s, 503, "text/plain", b"server full", false);
        }
        *n += 1;
    }
    let _slot = IpSlot { ip, map: &sh.per_ip };
    let cfg = WebSocketConfig::default().max_message_size(Some(net::MAX_LINE)).max_frame_size(Some(net::MAX_LINE));
    let mut ws = match tungstenite::accept_hdr_with_config(r, |_: &_, resp| Ok(resp), Some(cfg)) {
        Ok(ws) => ws,
        Err(_) => return Ok(()),
    };
    ws.get_mut().s.set_read_timeout(Some(TICK))?;

    let (tx, rx) = sync_channel(hub::QUEUE);
    let (id, kicked) = sh.hub.lock().unwrap_or_else(|e| e.into_inner()).connect(tx);
    let now = Instant::now();
    let mut all = Bucket::new(20.0, 40.0, now);
    let mut chat = Bucket::new(0.8, 5.0, now);
    let mut snow = Bucket::new(2.0, 3.0, now);
    let mut strikes = 0u32;
    let mut last_seen = now;
    let mut named = false;

    let result = loop {
        // flush whatever the hub queued for us
        let mut wrote = false;
        let mut err = None;
        for line in rx.try_iter() {
            if let Err(e) = ws.write(Message::text(line)) { err = Some(e); break; }
            wrote = true;
        }
        if err.is_none() && wrote { err = ws.flush().err(); }
        if let Some(e) = err { break Err(e); }
        if kicked.load(Ordering::Relaxed) || strikes > MAX_STRIKES { break Ok(()); }

        let now = Instant::now();
        if now.duration_since(last_seen) > IDLE { break Ok(()); }
        match ws.read() {
            Ok(Message::Text(t)) => {
                last_seen = now;
                let up = if all.take(now) { net::Up::parse(t.as_str()) } else { None };
                let allowed = match &up {
                    Some(net::Up::Chat(_)) => chat.take(now),
                    Some(net::Up::Snow(..)) => snow.take(now),
                    Some(_) => true,
                    None => false,
                };
                match up {
                    Some(m) if allowed => {
                        let mut hub = sh.hub.lock().unwrap_or_else(|e| e.into_inner());
                        hub.handle(id, m);
                        if !named {
                            if let Some(n) = hub.name(id) {
                                named = true;
                                println!("+ #{id} {n} ({})", hub.len());
                            }
                        }
                    }
                    _ => strikes += 1,
                }
            }
            Ok(Message::Close(_)) => break Ok(()),
            Ok(Message::Binary(_)) => strikes += 10,
            Ok(_) => last_seen = now, // ping / pong, answered by tungstenite
            Err(WsError::Io(e)) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                // a pong may be pending
                if let Err(e) = ws.flush() { break Err(e); }
            }
            Err(e) => break Err(e),
        }
    };
    let mut hub = sh.hub.lock().unwrap_or_else(|e| e.into_inner());
    if named { println!("- #{id} {} ({})", hub.name(id).unwrap_or("?"), hub.len() - 1); }
    hub.disconnect(id);
    drop(hub);
    let _ = ws.close(None);
    let _ = ws.flush();
    // A dropped or misbehaving socket is routine for a relay; nothing to report.
    let _ = result;
    Ok(())
}
