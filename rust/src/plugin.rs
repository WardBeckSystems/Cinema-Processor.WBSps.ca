// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the M419: the /api/cinema route, the devices, the signal path of its output and the parameters.
//!
//! Why a separate file: the host sees the processor only through it (as the M826's plugin.rs).

use wbs_plugin::reply::loads_obj;
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The plugin. Why: wbs_plugin::register takes a static.
struct CinemaPlugin;

impl Plugin for CinemaPlugin {
    wbs_plugin::endpoints!();
    fn name(&self) -> &'static str {
        "cinema"
    }
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        (path == "/api/cinema").then(|| Ok(json_reply(&crate::status())))
    }
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        (path == "/api/cinema").then(|| loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v)))
    }
}

/// Registers the plugin, its signal path and its parameters, and starts the processor 3 s later (the MXL engine up).
///
/// Why: the Tap host calls it at its start.
pub fn plug() {
    wbs_plugin::register(&CinemaPlugin);
    wbs_plugin::path::provide(hop);
    wbs_plugin::params::declare(params());
    wbs_plugin::spawn_named("cinema-start", || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        crate::start();
    });
}

/// Gives the hop of the output flow: the input, the decoder and the B-chain. Why: the signal map traces it.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    if flow != crate::OUT_FLOW {
        return None;
    }
    let st = crate::status();
    let f = st["input"]["flow"].as_str().unwrap_or("").to_string();
    let mode = st["mode"].as_str().unwrap_or("").to_uppercase();
    let format = st["format"].as_str().unwrap_or("5.1").to_string();
    let noise = st["noise"].as_str().unwrap_or("off").to_string();
    let mut h = Hop::new();
    if f.is_empty() && noise == "off" {
        return Some(h.step("M419: no input").idle());
    }
    if !f.is_empty() {
        h = h.flow(f);
    }
    h = h.step(format!("M419 {mode} to {format}"));
    if noise != "off" {
        h = h.step(format!("PINK NOISE on {}", noise.to_uppercase()));
    }
    Some(h.step("M419 B-chain (31 bands per output), DELAY, LEVEL, MUTE"))
}

/// Gives the parameters: the input, MODE, SURROUND DELAY, NOISE and its level, each output's LEVEL, DELAY and MUTE, the FORMAT. Why:
/// IS-12, IS-07, RPC, the Stream Deck and LOGIC reach every control (the B-chain's 186 bands are the face's).
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use wbs_plugin::params::Param;
    const M: &str = "cinema";
    const A: &str = "/api/cinema";
    let mut v = vec![
        Param::text(M, "cinema/input", "M419 · INPUT").read(A, "/input/flow").write(A, r#"{"flow": $v}"#).on_air(),
        Param::options(M, "cinema/mode", "M419 · MODE", &["passive", "steered", "through"]).read(A, "/mode").write(A, r#"{"mode": $v}"#).on_air(),
        Param::number(M, "cinema/surround", "M419 · SURROUND DELAY", 0.0, crate::MAX_DELAY_MS, "ms", 0.5).read(A, "/surround_ms").write(A, r#"{"surround_ms": $v}"#),
        Param::options(M, "cinema/format", "M419 · FORMAT", &crate::Format::ALL.map(crate::Format::word)).read(A, "/format").write(A, r#"{"format": $v}"#).on_air(),
        Param::options(M, "cinema/noise", "M419 · PINK NOISE", &["off", "L", "R", "C", "LFE1", "LSS", "RSS", "LRS", "RRS", "LTF", "RTF", "LTR", "RTR", "LFE2", "cycle"]).read(A, "/noise").write(A, r#"{"noise": $v}"#).on_air(),
        Param::number(M, "cinema/noise_level", "M419 · NOISE LEVEL", -60.0, 0.0, "dBFS", 0.5).read(A, "/noise_db").write(A, r#"{"noise_db": $v}"#),
    ];
    for (c, n) in crate::CHANNELS.iter().enumerate() {
        v.push(Param::number(M, format!("cinema/{}/level", n.to_lowercase()), format!("M419 {n} · LEVEL"), -40.0, 12.0, "dB", 0.5).read(A, format!("/level_db/{c}")).write(A, format!(r#"{{"level_db": {{"{n}": $v}}}}"#)).on_air());
        v.push(Param::number(M, format!("cinema/{}/delay", n.to_lowercase()), format!("M419 {n} · DELAY"), 0.0, crate::MAX_OUT_DELAY_MS, "ms", 0.1).read(A, format!("/delay_ms/{c}")).write(A, format!(r#"{{"delay_ms": {{"{n}": $v}}}}"#)));
        v.push(Param::boolean(M, format!("cinema/{}/mute", n.to_lowercase()), format!("M419 {n} · MUTE")).read(A, format!("/mute/{c}")).write(A, format!(r#"{{"mute": {{"{n}": $v}}}}"#)).on_air());
    }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let st = crate::status();
        for p in super::params() {
            if let Some((_, ptr)) = p.get.as_ref() {
                assert!(st.pointer(ptr).is_some(), "{} reads nothing at {ptr}", p.path);
            }
            let probe = match &p.kind {
                wbs_plugin::params::Kind::Enum(o) => serde_json::json!(o[0]),
                wbs_plugin::params::Kind::Text => serde_json::json!(""),
                _ => serde_json::json!(0),
            };
            p.body(&probe).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
