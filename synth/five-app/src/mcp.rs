//! An MCP server (Streamable HTTP, JSON responses) so agents can drive Five: read and set
//! parameters, load and save patches, play notes in the running app, and render to WAV with a
//! short analysis. One POST /mcp endpoint, bearer-token auth (token in `~/.config/five/mcp-token`,
//! made on first run), renders served from GET /renders/<file>.
//!
//! The server thread never touches app state: it sends a [`Request`] to the UI thread, which
//! applies it in `poll` (so knobs and keys on screen follow) and answers with a [`Snapshot`].

use crate::display;
use five_dsp::analysis::analyze;
use five_dsp::score::{Score, note_name, note_number};
use five_dsp::{Kind, P, Patch, REFERENCE_IDS, Section};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

pub const PORT: u16 = 7355;
const PROTOCOL: &str = "2025-06-18";

/// What the server asks the UI thread to do.
pub enum Cmd {
    Snapshot,
    Set(Vec<(P, f32)>),
    Load(Patch),
    Play { notes: Vec<u8>, vel: u8, secs: f32 },
    StopAll,
}

pub struct Request {
    pub cmd: Cmd,
    pub reply: mpsc::Sender<Snapshot>,
}

/// The app's state as the server sees it.
#[derive(Clone)]
pub struct Snapshot {
    pub patch: Patch,
    pub dirty: bool,
    pub status: String,
    pub sounding: Vec<u8>,
    pub factory: Vec<String>,
    pub factory_patches: Vec<Patch>,
}

pub struct Config {
    pub token: String,
    pub data_dir: PathBuf,
    pub base_urls: Vec<String>,
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// The token file's contents, making one from /dev/urandom if there is none.
pub fn token() -> std::io::Result<String> {
    let path = home().join(".config/five/mcp-token");
    if let Ok(t) = std::fs::read_to_string(&path) {
        let t = t.trim().to_string();
        if !t.is_empty() {
            return Ok(t);
        }
    }
    let mut bytes = [0u8; 24];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    let t: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(&path, format!("{t}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(t)
}

/// Where to listen: `FIVE_MCP_ADDRS` (comma-separated), else localhost plus the Tailscale address.
fn addresses() -> Vec<String> {
    if let Ok(a) = std::env::var("FIVE_MCP_ADDRS") {
        return a.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    }
    let mut v = vec![format!("127.0.0.1:{PORT}")];
    for cmd in ["tailscale", "/Applications/Tailscale.app/Contents/MacOS/Tailscale"] {
        if let Ok(o) = std::process::Command::new(cmd).args(["ip", "-4"]).output() {
            if let Some(ip) = String::from_utf8_lossy(&o.stdout).lines().next().map(str::trim).filter(|s| !s.is_empty())
            {
                v.push(format!("{ip}:{PORT}"));
                break;
            }
        }
    }
    v
}

/// Starts listening on a background thread. Returns the addresses it bound.
pub fn start(tx: mpsc::Sender<Request>, wake: rune::Waker) -> Result<Vec<String>, String> {
    let token = token().map_err(|e| format!("token: {e}"))?;
    let data_dir = home().join("Music/Five");
    let _ = std::fs::create_dir_all(data_dir.join("Renders"));
    let _ = std::fs::create_dir_all(data_dir.join("Patches"));
    let mut bound = Vec::new();
    let mut listeners = Vec::new();
    for a in addresses() {
        match TcpListener::bind(&a) {
            Ok(l) => {
                bound.push(a);
                listeners.push(l);
            }
            Err(e) => eprintln!("five: MCP can't listen on {a}: {e}"),
        }
    }
    if listeners.is_empty() {
        return Err("no address to listen on".into());
    }
    let base_urls = bound.iter().map(|a| format!("http://{a}")).collect();
    let cfg = std::sync::Arc::new(Config { token, data_dir, base_urls });
    for l in listeners {
        let (tx, wake, cfg) = (tx.clone(), wake.clone(), cfg.clone());
        std::thread::Builder::new()
            .name("five-mcp".into())
            .spawn(move || {
                for stream in l.incoming().flatten() {
                    let (tx, wake, cfg) = (tx.clone(), wake.clone(), cfg.clone());
                    std::thread::spawn(move || {
                        let _ = handle(stream, &tx, &wake, &cfg);
                    });
                }
            })
            .map_err(|e| e.to_string())?;
    }
    Ok(bound)
}

struct HttpRequest {
    method: String,
    path: String,
    query: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

fn read_request(s: &mut TcpStream) -> std::io::Result<HttpRequest> {
    s.set_read_timeout(Some(Duration::from_secs(30)))?;
    let mut r = BufReader::new(s.try_clone()?);
    let mut line = String::new();
    r.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("/").to_string();
    let (path, query) =
        target.split_once('?').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((target, String::new()));
    let mut headers = Vec::new();
    loop {
        let mut h = String::new();
        if r.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let len: usize = headers.iter().find(|(k, _)| k == "content-length").and_then(|(_, v)| v.parse().ok()).unwrap_or(0);
    let mut body = vec![0; len.min(8 << 20)];
    r.read_exact(&mut body)?;
    Ok(HttpRequest { method, path, query, headers, body })
}

fn respond(s: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        s,
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    s.write_all(body)?;
    s.flush()
}

fn handle(mut s: TcpStream, tx: &mpsc::Sender<Request>, wake: &rune::Waker, cfg: &Config) -> std::io::Result<()> {
    let req = read_request(&mut s)?;
    let bearer =
        req.headers.iter().find(|(k, _)| k == "authorization").map(|(_, v)| v.trim_start_matches("Bearer ").trim());
    let query_token = req.query.split('&').find_map(|kv| kv.strip_prefix("token="));
    if bearer.or(query_token) != Some(cfg.token.as_str()) {
        return respond(&mut s, "401 Unauthorized", "text/plain", b"missing or wrong bearer token\n");
    }
    match (req.method.as_str(), req.path.as_str()) {
        ("POST", "/mcp") => {
            let Ok(msg) = serde_json::from_slice::<Value>(&req.body) else {
                let e = json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "parse error"}});
                return respond(&mut s, "400 Bad Request", "application/json", e.to_string().as_bytes());
            };
            let replies: Vec<Value> = match &msg {
                Value::Array(batch) => batch.iter().filter_map(|m| rpc(m, tx, wake, cfg)).collect(),
                m => rpc(m, tx, wake, cfg).into_iter().collect(),
            };
            if replies.is_empty() {
                return respond(&mut s, "202 Accepted", "application/json", b"");
            }
            let body = if msg.is_array() { Value::Array(replies) } else { replies.into_iter().next().unwrap() };
            respond(&mut s, "200 OK", "application/json", body.to_string().as_bytes())
        }
        ("GET", "/mcp") | ("DELETE", "/mcp") => respond(&mut s, "405 Method Not Allowed", "text/plain", b"POST only\n"),
        ("GET", p) if p.starts_with("/renders/") => {
            let name = &p["/renders/".len()..];
            if name.contains('/') || name.contains("..") {
                return respond(&mut s, "400 Bad Request", "text/plain", b"bad name\n");
            }
            match std::fs::read(cfg.data_dir.join("Renders").join(name)) {
                Ok(b) => respond(&mut s, "200 OK", "audio/wav", &b),
                Err(_) => respond(&mut s, "404 Not Found", "text/plain", b"no such render\n"),
            }
        }
        _ => respond(&mut s, "404 Not Found", "text/plain", b"not found\n"),
    }
}

fn rpc(m: &Value, tx: &mpsc::Sender<Request>, wake: &rune::Waker, cfg: &Config) -> Option<Value> {
    let id = m.get("id").cloned();
    let method = m.get("method").and_then(Value::as_str).unwrap_or("");
    let id = id?; // notifications get no answer
    let result = match method {
        "initialize" => {
            let v = m.pointer("/params/protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL);
            Ok(json!({
                "protocolVersion": v,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "five", "title": "Five synthesizer", "version": env!("CARGO_PKG_VERSION")},
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tool_list()})),
        "tools/call" => {
            let name = m.pointer("/params/name").and_then(Value::as_str).unwrap_or("");
            let args = m.pointer("/params/arguments").cloned().unwrap_or(json!({}));
            Ok(match call(name, &args, tx, wake, cfg) {
                Ok(v) => {
                    json!({"content": [{"type": "text", "text": serde_json::to_string_pretty(&v).unwrap()}], "structuredContent": v})
                }
                Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
            })
        }
        _ => Err(json!({"code": -32601, "message": format!("no method {method}")})),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
    })
}

const INSTRUCTIONS: &str = "Five is a five-voice analog-style polysynth running on James's Mac. \
Parameters are knob positions 0..1 (switches 0/1, stepped knobs snap); set_parameters also takes \
display units ({\"display\": 1200} for 1.2 kHz cutoff) and the reference's host ids. play sounds \
notes live in the running app so James hears them; render makes a WAV of a patch (the current one \
by default) and describes it (level, pitch, brightness, octave bands, envelope) so you can judge \
a sound without hearing it. Changes show on the app's panel at once.";

fn tool_list() -> Value {
    let notes = json!({"type": "array", "items": {"type": ["integer", "string"]}, "description": "MIDI numbers or names (C4 = 60, F#3, Bb2)"});
    json!([
        {"name": "list_parameters", "title": "List parameters",
         "description": "Every control: id, reference host id, name, section, kind, range, default, current knob value and its display (units).",
         "inputSchema": {"type": "object", "properties": {"section": {"type": "string", "description": "Only this section (e.g. Filter, Osc A)"}}}},
        {"name": "get_patch", "title": "Get the current patch",
         "description": "The patch in the app now: name, unsaved changes, each parameter's value and display, and the patch JSON.",
         "inputSchema": {"type": "object", "properties": {}}},
        {"name": "set_parameters", "title": "Set parameters",
         "description": "Set one or many parameters in the running app. Map id → knob value 0..1, or {\"display\": number} in display units, or \"on\"/\"off\" for switches.",
         "inputSchema": {"type": "object", "properties": {"params": {"type": "object", "additionalProperties": true,
            "description": "e.g. {\"filter.cutoff\": {\"display\": 800}, \"filter.resonance\": 0.4, \"osc_a.sync\": \"on\"}"}}, "required": ["params"]}},
        {"name": "init_patch", "title": "Reset to Init", "description": "Load the Init patch.", "inputSchema": {"type": "object", "properties": {}}},
        {"name": "list_patches", "title": "List patches", "description": "Factory patches and patches saved in ~/Music/Five/Patches.",
         "inputSchema": {"type": "object", "properties": {}}},
        {"name": "load_patch", "title": "Load a patch",
         "description": "Load a factory or saved patch by name, or a patch JSON object (Five's patch format).",
         "inputSchema": {"type": "object", "properties": {"name": {"type": "string"}, "patch": {"type": "object"}}}},
        {"name": "save_patch", "title": "Save the patch",
         "description": "Save the current patch as ~/Music/Five/Patches/<name>.json; returns its path and JSON.",
         "inputSchema": {"type": "object", "properties": {"name": {"type": "string"}}, "required": ["name"]}},
        {"name": "play", "title": "Play notes",
         "description": "Play a note or chord live in the app (James hears it) for a duration in seconds (max 30).",
         "inputSchema": {"type": "object", "properties": {"notes": notes, "velocity": {"type": "integer", "minimum": 1, "maximum": 127},
            "duration": {"type": "number", "description": "seconds, default 1"}}, "required": ["notes"]}},
        {"name": "stop_all", "title": "Stop all notes", "description": "Release every note.", "inputSchema": {"type": "object", "properties": {}}},
        {"name": "render", "title": "Render to WAV",
         "description": "Render a note/chord (or a score) offline with the current patch (or a named/JSON patch) to a WAV in ~/Music/Five/Renders; returns the path, a URL and an analysis: peak/RMS, pitch, spectral centroid, octave bands, an RMS envelope every 0.1 s.",
         "inputSchema": {"type": "object", "properties": {
            "notes": notes, "duration": {"type": "number", "description": "note length, seconds (default 1)"},
            "tail": {"type": "number", "description": "seconds after the notes end (default 1)"},
            "velocity": {"type": "integer"},
            "score": {"type": "string", "description": "instead of notes: lines 'time note velocity duration', 'time param <id> <value>', 'time wheel v' (or the JSON score format)"},
            "patch": {"description": "patch name or patch JSON object; default the app's current patch"},
            "params": {"type": "object", "description": "parameter overrides for this render only (same forms as set_parameters)"},
            "sample_rate": {"type": "integer"}, "name": {"type": "string", "description": "file name stem"}}}},
    ])
}

fn ask(tx: &mpsc::Sender<Request>, wake: &rune::Waker, cmd: Cmd) -> Result<Snapshot, String> {
    let (rtx, rrx) = mpsc::channel();
    tx.send(Request { cmd, reply: rtx }).map_err(|_| "the app is not running".to_string())?;
    wake();
    rrx.recv_timeout(Duration::from_secs(5)).map_err(|_| "the app didn't answer".to_string())
}

fn section_name(s: Section) -> &'static str {
    s.title()
}

fn param_json(p: P, v: f32) -> Value {
    let (n, unit) = display::number(p, v);
    json!({"value": round(v, 4), "display": display::value(p, v), "display_value": round(n, 4), "unit": unit})
}

fn round(x: f32, d: i32) -> f64 {
    let m = 10f64.powi(d);
    (x as f64 * m).round() / m
}

/// A parameter value from JSON: a number (knob 0..1), true/false or "on"/"off", or
/// {"display": number}.
fn value_for(p: P, v: &Value) -> Result<f32, String> {
    let id = p.info().id;
    match v {
        Value::Number(n) => Ok(n.as_f64().unwrap_or(0.0) as f32),
        Value::Bool(b) => Ok(*b as u8 as f32),
        Value::String(s) => match s.to_ascii_lowercase().as_str() {
            "on" | "true" => Ok(1.0),
            "off" | "false" => Ok(0.0),
            other => other.parse::<f32>().map_err(|_| format!("{id}: can't read {s}")),
        },
        Value::Object(o) => {
            let d = o.get("display").and_then(Value::as_f64).ok_or(format!("{id}: use {{\"display\": number}}"))?;
            Ok(display::knob_for(p, d as f32))
        }
        _ => Err(format!("{id}: can't read {v}")),
    }
}

fn parse_params(v: &Value) -> Result<Vec<(P, f32)>, String> {
    let o = v.as_object().ok_or("params must be an object of id → value")?;
    o.iter()
        .map(|(id, val)| {
            let p = P::from_id(id).ok_or(format!("unknown parameter {id}"))?;
            Ok((p, p.info().sanitize(value_for(p, val)?)))
        })
        .collect()
}

fn parse_notes(v: Option<&Value>) -> Result<Vec<u8>, String> {
    let Some(v) = v else { return Ok(vec![60]) };
    let list: Vec<Value> = match v {
        Value::Array(a) => a.clone(),
        x => vec![x.clone()],
    };
    list.iter()
        .map(|n| match n {
            Value::Number(x) => Ok(x.as_f64().unwrap_or(60.0).clamp(0.0, 127.0) as u8),
            Value::String(s) => note_number(s).ok_or(format!("not a note: {s}")),
            _ => Err(format!("not a note: {n}")),
        })
        .collect()
}

fn saved_dir(cfg: &Config) -> PathBuf {
    cfg.data_dir.join("Patches")
}

fn safe_stem(name: &str) -> String {
    let s: String =
        name.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' }).collect();
    let s = s.trim().to_string();
    if s.is_empty() { "untitled".into() } else { s }
}

fn find_patch(name: &str, snap: &Snapshot, cfg: &Config) -> Result<Patch, String> {
    if let Some(p) = snap.factory_patches.iter().find(|p| p.name.eq_ignore_ascii_case(name)) {
        return Ok(p.clone());
    }
    let path = saved_dir(cfg).join(format!("{}.json", safe_stem(name)));
    let s = std::fs::read_to_string(&path).map_err(|_| format!("no patch named {name}"))?;
    Patch::from_json(&s)
}

fn snapshot_json(s: &Snapshot) -> Value {
    json!({
        "name": s.patch.name,
        "unsaved_changes": s.dirty,
        "status": s.status,
        "sounding": s.sounding.iter().map(|&n| note_name(n)).collect::<Vec<_>>(),
    })
}

fn call(name: &str, a: &Value, tx: &mpsc::Sender<Request>, wake: &rune::Waker, cfg: &Config) -> Result<Value, String> {
    match name {
        "list_parameters" => {
            let snap = ask(tx, wake, Cmd::Snapshot)?;
            let only = a.get("section").and_then(Value::as_str).map(str::to_ascii_lowercase);
            let list: Vec<Value> = P::ALL
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    only.as_deref().is_none_or(|s| section_name(p.info().section).to_ascii_lowercase() == s)
                })
                .map(|(i, &p)| {
                    let info = p.info();
                    let (kind, steps) = match info.kind {
                        Kind::Knob => ("knob", None),
                        Kind::Bipolar => ("bipolar knob", None),
                        Kind::Switch => ("switch", Some(2)),
                        Kind::Stepped(n) => ("stepped knob", Some(n)),
                    };
                    let v = snap.patch.params.get(p);
                    json!({
                        "id": info.id, "reference_id": REFERENCE_IDS[i], "name": info.name,
                        "section": section_name(info.section), "kind": kind, "steps": steps,
                        "default": round(info.default, 4),
                        "range": [display::value(p, 0.0), display::value(p, 1.0)],
                        "unit": display::number(p, 0.0).1,
                        "value": round(v, 4), "display": display::value(p, v),
                    })
                })
                .collect();
            Ok(json!({"parameters": list}))
        }
        "get_patch" => {
            let snap = ask(tx, wake, Cmd::Snapshot)?;
            let mut params = serde_json::Map::new();
            for &p in P::ALL {
                params.insert(p.info().id.into(), param_json(p, snap.patch.params.get(p)));
            }
            let mut v = snapshot_json(&snap);
            v["params"] = Value::Object(params);
            v["patch_json"] = serde_json::from_str(&snap.patch.to_json()).unwrap_or(Value::Null);
            Ok(v)
        }
        "set_parameters" => {
            let set = parse_params(a.get("params").unwrap_or(&json!({})))?;
            if set.is_empty() {
                return Err("no parameters given".into());
            }
            let snap = ask(tx, wake, Cmd::Set(set.clone()))?;
            let mut changed = serde_json::Map::new();
            for (p, _) in &set {
                changed.insert(p.info().id.into(), param_json(*p, snap.patch.params.get(*p)));
            }
            Ok(json!({"set": changed, "patch": snap.patch.name}))
        }
        "init_patch" => Ok(snapshot_json(&ask(tx, wake, Cmd::Load(Patch::default()))?)),
        "list_patches" => {
            let snap = ask(tx, wake, Cmd::Snapshot)?;
            let mut saved: Vec<String> = std::fs::read_dir(saved_dir(cfg))
                .map(|d| {
                    d.flatten().filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().to_string())).collect()
                })
                .unwrap_or_default();
            saved.sort();
            Ok(json!({"factory": snap.factory, "saved": saved, "saved_dir": saved_dir(cfg)}))
        }
        "load_patch" => {
            let patch = if let Some(o) = a.get("patch").filter(|v| v.is_object()) {
                Patch::from_json(&o.to_string())?
            } else if let Some(n) = a.get("name").and_then(Value::as_str) {
                let snap = ask(tx, wake, Cmd::Snapshot)?;
                find_patch(n, &snap, cfg)?
            } else {
                return Err("give a name or a patch object".into());
            };
            Ok(snapshot_json(&ask(tx, wake, Cmd::Load(patch))?))
        }
        "save_patch" => {
            let name = a.get("name").and_then(Value::as_str).ok_or("name is required")?;
            let snap = ask(tx, wake, Cmd::Snapshot)?;
            let mut patch = snap.patch.clone();
            patch.name = name.to_string();
            let path = saved_dir(cfg).join(format!("{}.json", safe_stem(name)));
            std::fs::write(&path, patch.to_json()).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(
                json!({"path": path, "patch_json": serde_json::from_str::<Value>(&patch.to_json()).unwrap_or(Value::Null)}),
            )
        }
        "play" => {
            let notes = parse_notes(a.get("notes"))?;
            let vel = a.get("velocity").and_then(Value::as_u64).unwrap_or(100).clamp(1, 127) as u8;
            let secs = a.get("duration").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.01, 30.0) as f32;
            let snap = ask(tx, wake, Cmd::Play { notes: notes.clone(), vel, secs })?;
            let mut v = snapshot_json(&snap);
            v["playing"] = json!(notes.iter().map(|&n| note_name(n)).collect::<Vec<_>>());
            v["for_seconds"] = json!(secs);
            Ok(v)
        }
        "stop_all" => Ok(snapshot_json(&ask(tx, wake, Cmd::StopAll)?)),
        "render" => render(a, tx, wake, cfg),
        _ => Err(format!("no tool {name}")),
    }
}

fn render(a: &Value, tx: &mpsc::Sender<Request>, wake: &rune::Waker, cfg: &Config) -> Result<Value, String> {
    let snap = ask(tx, wake, Cmd::Snapshot)?;
    let mut patch = match a.get("patch") {
        Some(Value::String(n)) => find_patch(n, &snap, cfg)?,
        Some(o @ Value::Object(_)) => Patch::from_json(&o.to_string())?,
        _ => snap.patch.clone(),
    };
    if let Some(p) = a.get("params") {
        for (p, v) in parse_params(p)? {
            patch.params.set(p, v);
        }
    }
    let sr = a.get("sample_rate").and_then(Value::as_u64).unwrap_or(48000).clamp(8000, 192000) as u32;
    let tail = a.get("tail").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 30.0);
    let score = match a.get("score").and_then(Value::as_str) {
        Some(s) => Score::parse(s)?,
        None => {
            let notes = parse_notes(a.get("notes"))?;
            let vel = a.get("velocity").and_then(Value::as_u64).unwrap_or(100).clamp(1, 127) as u8;
            let dur = a.get("duration").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.01, 60.0);
            Score::chord(&notes, vel, dur)
        }
    };
    let out = score.render(&patch.params, sr, tail)?;
    let stem = a.get("name").and_then(Value::as_str).map(safe_stem).unwrap_or_else(|| {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        format!("{}-{ms}", safe_stem(&patch.name))
    });
    let file = format!("{}.wav", stem.replace(' ', "_"));
    let path = cfg.data_dir.join("Renders").join(&file);
    write_wav(&path, &out, sr)?;
    let an = analyze(&out, sr);
    let pitch = an.pitch_hz.map(|f| {
        let n = 69.0 + 12.0 * (f / 440.0).log2();
        let r = n.round();
        json!({"hz": round(f, 2), "note": note_name(r.clamp(0.0, 127.0) as u8), "cents": round((n - r) * 100.0, 1)})
    });
    let urls: Vec<String> = cfg.base_urls.iter().map(|b| format!("{b}/renders/{file}?token={}", cfg.token)).collect();
    Ok(json!({
        "path": path,
        "urls": urls,
        "patch": patch.name,
        "analysis": {
            "seconds": round(an.seconds, 3),
            "peak_dbfs": round(an.peak_dbfs, 1),
            "rms_dbfs": round(an.rms_dbfs, 1),
            "loudest_half_second_rms_dbfs": round(an.loudest_rms_dbfs, 1),
            "pitch": pitch,
            "spectral_centroid_hz": round(an.centroid_hz, 0),
            "octave_bands_db": an.octave_bands.iter().map(|(c, d)| json!({"hz": c, "db": round(*d, 1)})).collect::<Vec<_>>(),
            "rms_envelope_dbfs_every_0_1s": an.envelope_dbfs.iter().map(|d| round(d.max(-120.0), 1)).collect::<Vec<_>>(),
            "note": "pitch is the strongest common fundamental: for a chord that can be far below its notes",
        }
    }))
}

fn write_wav(path: &Path, x: &[f32], sr: u32) -> Result<(), String> {
    let spec =
        hound::WavSpec { channels: 1, sample_rate: sr, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let err = |e: hound::Error| format!("{}: {e}", path.display());
    let mut w = hound::WavWriter::create(path, spec).map_err(err)?;
    for s in x {
        w.write_sample((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).map_err(err)?;
    }
    w.finalize().map_err(err)
}
