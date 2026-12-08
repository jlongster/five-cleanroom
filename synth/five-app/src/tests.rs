use super::*;
use rune::{Env, Runtime};

fn rt() -> Runtime<App> {
    let env = Env { system_dark: true, scale: 2.0 };
    let mut rt = Runtime::new(App::new(), ui::view, (1350.0, 680.0), env);
    rt.frame(0.0);
    rt
}

fn step(rt: &mut Runtime<App>) {
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn dragging_a_knob_up_turns_it_up() {
    let mut rt = rt();
    let (x, y) = rt.find("filter.resonance").unwrap();
    rt.pointer_down(x, y);
    for i in 1..=10 {
        rt.pointer_move(x, y - 9.0 * i as f32);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x, y - 90.0);
    step(&mut rt);
    let v = rt.state.patch.params.get(P::FilterRes);
    assert!((v - 0.5).abs() < 0.02, "resonance {v}");
    assert!(rt.state.dirty);
}

#[test]
fn switches_toggle() {
    let mut rt = rt();
    assert!(!rt.state.patch.params.on(P::OscASync));
    let (x, y) = rt.find("osc_a.sync").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    step(&mut rt);
    assert!(rt.state.patch.params.on(P::OscASync));
}

#[test]
fn the_on_screen_keyboard_plays_and_glides_between_keys() {
    let mut rt = rt();
    let (x, y) = rt.find("key/60").unwrap();
    let y = y + 40.0; // below the black keys
    rt.pointer_down(x, y);
    step(&mut rt);
    assert_eq!(rt.state.lit[60], 1);
    rt.pointer_move(x + 33.0, y);
    step(&mut rt);
    assert_eq!(rt.state.lit[60], 0);
    assert_eq!(rt.state.lit[62], 1);
    rt.pointer_up(x + 33.0, y);
    step(&mut rt);
    assert!(rt.state.lit.iter().all(|&n| n == 0));
}

#[test]
fn presets_step_and_wrap() {
    let mut s = App::new();
    s.step_preset(-1);
    assert_eq!(s.preset, s.presets.len() - 1);
    s.step_preset(1);
    assert_eq!(s.patch.name, "Init");
}

#[test]
fn computer_keys_map_like_a_piano() {
    assert_eq!(key_semitone('a'), Some(0));
    assert_eq!(key_semitone('w'), Some(1));
    assert_eq!(key_semitone('k'), Some(12));
    assert_eq!(key_semitone('q'), None);
}

#[test]
fn mcp_server_lists_tools_sets_params_plays_and_renders() {
    use std::io::{Read, Write};
    let home = std::env::temp_dir().join(format!("five-mcp-test-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    // SAFETY: this test is the only one that reads these variables.
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("FIVE_MCP_ADDRS", "127.0.0.1:47355");
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let wake: rune::Waker = std::sync::Arc::new(|| {});
    mcp::start(tx, wake).unwrap();
    let token = std::fs::read_to_string(home.join(".config/five/mcp-token")).unwrap().trim().to_string();
    // The "UI thread": an App answering requests.
    let state = std::sync::Arc::new(std::sync::Mutex::new(App::new()));
    {
        let state = state.clone();
        std::thread::spawn(move || {
            let mut rx = Some(rx);
            loop {
                let mut s = state.lock().unwrap();
                if s.mcp_rx.is_none() {
                    s.mcp_rx = rx.take();
                }
                s.serve_mcp();
                drop(s);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        });
    }
    let post = |body: serde_json::Value, auth: bool| -> (String, serde_json::Value) {
        let mut c = std::net::TcpStream::connect("127.0.0.1:47355").unwrap();
        let b = body.to_string();
        let auth = if auth { format!("Authorization: Bearer {token}\r\n") } else { String::new() };
        write!(
            c,
            "POST /mcp HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n{auth}Content-Length: {}\r\n\r\n{b}",
            b.len()
        )
        .unwrap();
        let mut out = String::new();
        c.read_to_string(&mut out).unwrap();
        let (head, body) = out.split_once("\r\n\r\n").unwrap();
        (head.lines().next().unwrap().to_string(), serde_json::from_str(body).unwrap_or(serde_json::Value::Null))
    };
    let call = |name: &str, args: serde_json::Value| {
        let (_, r) = post(
            serde_json::json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": name, "arguments": args}}),
            true,
        );
        assert!(r["result"]["isError"].is_null(), "{name}: {r}");
        r["result"]["structuredContent"].clone()
    };

    let (status, _) = post(serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}), false);
    assert!(status.contains("401"), "{status}");
    let (_, init) = post(
        serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}),
        true,
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "five");
    let (status, _) = post(serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"}), true);
    assert!(status.contains("202"), "{status}");
    let (_, tools) = post(serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}), true);
    assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 10);

    let set = call(
        "set_parameters",
        serde_json::json!({"params": {"filter.cutoff": {"display": 800}, "filter_resonance": 0.4, "osc_a.sync": "on"}}),
    );
    assert!(set["set"]["filter.cutoff"]["display"].as_str().unwrap().starts_with("80"), "{set}");
    let s = state.lock().unwrap();
    assert!((five_dsp::curves::cutoff_hz(s.patch.params.get(P::FilterCutoff)) - 800.0).abs() < 1.0);
    assert!(s.patch.params.on(P::OscASync));
    drop(s);

    let played = call("play", serde_json::json!({"notes": ["C4", 64], "duration": 0.5}));
    assert_eq!(played["playing"], serde_json::json!(["C4", "E4"]));
    assert_eq!(state.lock().unwrap().lit[60], 1);
    call("stop_all", serde_json::json!({}));
    assert_eq!(state.lock().unwrap().lit[60], 0);

    let r = call(
        "render",
        serde_json::json!({"notes": ["A4"], "duration": 0.5, "tail": 0.2, "params": {"filter.cutoff": 1.0, "osc_a.sync": "off"}, "name": "test"}),
    );
    let hz = r["analysis"]["pitch"]["hz"].as_f64().unwrap();
    assert!((hz - 441.5).abs() < 2.0, "{r}");
    assert!(std::path::Path::new(r["path"].as_str().unwrap()).exists());

    call("save_patch", serde_json::json!({"name": "Agent Test"}));
    let list = call("list_patches", serde_json::json!({}));
    assert!(list["saved"].as_array().unwrap().iter().any(|n| n == "Agent Test"));
    call("load_patch", serde_json::json!({"name": "Warm Brass"}));
    assert_eq!(state.lock().unwrap().patch.name, "Warm Brass");
    let p = call("get_patch", serde_json::json!({}));
    assert_eq!(p["name"], "Warm Brass");
    let params = call("list_parameters", serde_json::json!({"section": "filter"}));
    assert_eq!(params["parameters"].as_array().unwrap().len(), 4);
    let _ = std::fs::remove_dir_all(&home);
}
