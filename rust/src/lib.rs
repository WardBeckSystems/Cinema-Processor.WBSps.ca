// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M419 Cinema Processor (MONITORING → CINEMA; DSP audit 2026-12-13, 2026|59, item 3.7, issue XTM.WBSps.ca#144;
//! was CIN-1): a screening room's processor, and the one part a broadcaster may use, the surround decoder that
//! up-mixes archive matrixed stereo to 5.1.
//!
//! One input, any MXL flow (2 channels: Lt / Rt; 6: a 5.1 for THROUGH; 1: mono into C); one output, the MXL flow
//! `wbs-cinema-out` (13 channels, 7.2.4). Between them (decoder.rs): the decoder (PASSIVE or STEERED), the surround
//! delay and the LFE, the pink noise per channel, the B-chain (31 third-octave bells per channel, as the M402G's
//! bands), each channel's LEVEL and MUTE. Built from the M826's engine (inputs read by wbs-rackio, the output written
//! as an MXL flow, the settings in a JSON beside the log). The flow goes around the RX lines (XTM.WBSps.ca#148,
//! 2026-12-14: an AMS-81 has 8 strips, the 7.2.4 has 13): the Tap's receivers refuse it, it leaves whole on its own
//! AES67 transmitter (13 channels at 125 µs), and the face's own bars meter it.
//!
//! Files: decoder.rs (the signal), worker.rs (the thread), store.rs (cinema.json), plugin.rs (the host: route, signal
//! path, parameters).
//!
//! API:
//! - GET  /api/cinema: {input: {flow, label, channels, dbfs}, output: {flow, channels: 13, names: [13], dbfs: [13], played: [13]}, mode,
//!   format, formats, surround_ms, noise: "off"|"L"…"RTR"|"cycle", noise_db, eq: {L: [31], …}, level_db: [13], delay_ms: [13], mute: [13],
//!   steer: [aL, aR, aC, aS], bands: [31 Hz], error}
//! - POST /api/cinema: any of {flow, mode, format (5.1 | 7.1 | 5.1.4 | 7.1.4 | 7.2.4), surround_ms, delay_ms: {<ch>: ms}, noise, noise_db, eq: {<ch>: [31] | {<band 1…31>: dB}},
//!   level_db: {<ch>: dB}, mute: {<ch>: bool}, flat: <ch>|"all"}
//!
//! Build with it (no Tap needed): a centre voice in an Lt / Rt pair comes out of C alone.
//!
//! ```
//! use wbs_cinema::{channel_of, Cinema, Settings, N};
//!
//! let mut cinema = Cinema::new(Settings::default(), 48000); // STEERED into 5.1
//! let voice: Vec<f64> = (0..48000).map(|i| (i as f64 * 0.13).sin() * 0.25).collect();
//! let mut out: [Vec<f64>; N] = Default::default();
//! for block in voice.chunks(480) {
//!     cinema.process(48000, &[block.to_vec(), block.to_vec()], block.len(), &mut out);
//! }
//! let (c, l) = (channel_of("C").unwrap(), channel_of("L").unwrap());
//! assert!(cinema.peak[c] > 0.2 && cinema.peak[l] < cinema.peak[c] / 5.0);
//! ```

pub mod decoder;
mod plugin;
mod store;
mod worker;
pub use decoder::{channel_of, Cinema, Format, Mode, Noise, Settings, BANDS, CHANNELS, EQ_DB, MAX_DELAY_MS, MAX_OUT_DELAY_MS, N};
pub use plugin::plug;

use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use wbs_rackio::lock;

/// The output flow. Why: the worker writes it; its AES67 transmitter, the DAs and the signal path find it by this id (the
/// RX lines refuse it: it goes around them).
pub const OUT_FLOW: &str = "wbs-cinema-out";
/// The rate the processor runs at. Why: the house rate of every rack.
pub const RATE: u32 = 48000;

/// The rack: the input, the settings, the meters and the last error.
pub(crate) struct Rack {
    pub flow: String,
    pub label: String,
    pub channels: usize,
    pub in_peak: f32,
    pub s: Settings,
    pub out_peak: [f64; N],
    pub steer: [f64; 4],
    pub error: String,
}

/// Gives the one rack. Why: the API, the worker and the store share it.
pub(crate) fn rack() -> &'static Mutex<Rack> {
    static S: OnceLock<Mutex<Rack>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Rack { flow: String::new(), label: String::new(), channels: 0, in_peak: 0.0, s: Settings::default(), out_peak: [0.0; N], steer: [0.0; 4], error: String::new() }))
}

/// Goes up when the input changes (the worker opens it again), and when the settings change (the worker copies them).
pub(crate) static REV: AtomicU64 = AtomicU64::new(0);
pub(crate) static SET_REV: AtomicU64 = AtomicU64::new(0);

/// Gives a peak in dBFS, one decimal (−120 for silence). Why: the meters.
fn db(v: f64) -> f64 {
    if v > 1e-6 { (20.0 * v.log10() * 10.0).round() / 10.0 } else { -120.0 }
}

/// The word of a noise setting. Why: the API speaks words.
fn noise_word(n: Noise) -> String {
    match n {
        Noise::Off => "off".into(),
        Noise::On(c) => CHANNELS[c].into(),
        Noise::Cycle => "cycle".into(),
    }
}

/// Reads an output name (L R C LFE1 LFE2 LSS RSS LRS RRS LTF RTF LTR RTR, any case; LFE, LS, RS too) as its index. Why:
/// the API names outputs as the face does.
fn channel(k: &str) -> Result<usize, String> {
    channel_of(k).ok_or_else(|| format!("channel must be one of {}, not '{k}'", CHANNELS.join(" ")))
}

/// Gives the body of GET /api/cinema. Why: the face, the parameters and the signal path read it.
pub fn status() -> Value {
    let r = lock(rack());
    let eq: Map<String, Value> = CHANNELS.iter().enumerate().map(|(c, n)| (n.to_string(), json!(r.s.eq[c].to_vec()))).collect();
    json!({
        "input": {"flow": r.flow, "label": r.label, "channels": r.channels, "dbfs": db(r.in_peak as f64)},
        "output": {"flow": OUT_FLOW, "channels": N, "names": CHANNELS, "dbfs": r.out_peak.iter().map(|p| db(*p)).collect::<Vec<_>>(),
            "played": (0..N).map(|c| r.s.format.has(c)).collect::<Vec<_>>()},
        "mode": r.s.mode.word(),
        "format": r.s.format.word(),
        "formats": Format::ALL.map(Format::word),
        "surround_ms": r.s.surround_ms,
        "noise": noise_word(r.s.noise),
        "noise_db": r.s.noise_db,
        "eq": eq,
        "level_db": r.s.level_db.to_vec(),
        "delay_ms": r.s.delay_ms.to_vec(),
        "mute": r.s.mute.to_vec(),
        "steer": r.steer.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>(),
        "bands": wbs_filter_design::THIRD_OCTAVES.to_vec(),
        "error": r.error,
    })
}

/// Gives the devices: the input and the 13-channel output (the FORMAT's outputs play). Why: the DISCOVERY tab and the signal map list them.
pub fn devices() -> Vec<wbs_plugin::Device> {
    let r = lock(rack());
    vec![
        wbs_plugin::Device {
            id: "in".into(), label: "M419 INPUT".into(), kind: "cinema-input".into(), on: !r.flow.is_empty(),
            reads: (!r.flow.is_empty()).then(|| r.flow.clone()).into_iter().collect(), endpoints: vec!["/api/cinema#in".into()], ..Default::default()
        },
        wbs_plugin::Device {
            id: "out".into(), label: format!("M419 {}", r.s.format.word()), kind: "cinema-output".into(), on: !r.flow.is_empty() || r.s.noise != Noise::Off,
            writes: vec![OUT_FLOW.into()], endpoints: vec!["/api/cinema#out".into()], extra: json!({"channels": N, "names": CHANNELS, "format": r.s.format.word(), "mode": r.s.mode.word()}), ..Default::default()
        },
    ]
}

/// Reads number `v` of `what` in `lo … hi`. Why: every POST field is checked before anything changes.
fn num(v: &Value, what: &str, lo: f64, hi: f64) -> Result<f64, String> {
    let x = v.as_f64().ok_or_else(|| format!("{what} must be a number"))?;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{what} {x} is outside {lo} … {hi}"));
    }
    Ok(x)
}

/// Applies a POST /api/cinema body to `r` (checked whole on a copy first: a bad field changes nothing). Gives true when
/// the input changed. Why: post() and the tests share it.
pub(crate) fn apply(r: &mut Rack, d: &Map<String, Value>) -> Result<bool, String> {
    let mut s = r.s.clone();
    let mut flow = None;
    for (k, v) in d {
        match k.as_str() {
            "flow" => {
                let f = v.as_str().ok_or("flow must be a flow id or \"\"")?;
                if f == OUT_FLOW {
                    return Err("the M419's own output cannot be its input (a loop)".into());
                }
                flow = Some(f.to_string());
            }
            "mode" => s.mode = v.as_str().and_then(Mode::from_word).ok_or("mode must be passive, steered or through")?,
            "format" => s.format = v.as_str().and_then(Format::from_word).ok_or("format must be 5.1, 7.1, 5.1.4, 7.1.4 or 7.2.4")?,
            "delay_ms" => {
                for (ch, x) in v.as_object().ok_or("delay_ms must be {channel: ms}")? {
                    s.delay_ms[channel(ch)?] = num(x, "delay_ms", 0.0, MAX_OUT_DELAY_MS)?;
                }
            }
            "surround_ms" => s.surround_ms = num(v, k, 0.0, MAX_DELAY_MS)?,
            "noise" => {
                let w = v.as_str().ok_or("noise must be off, cycle or a channel")?;
                s.noise = match w.to_ascii_lowercase().as_str() {
                    "off" => Noise::Off,
                    "cycle" => Noise::Cycle,
                    _ => Noise::On(channel(w)?),
                };
            }
            "noise_db" => s.noise_db = num(v, k, -60.0, 0.0)?,
            "eq" => {
                for (ch, g) in v.as_object().ok_or("eq must be {channel: [31 dB] or {band: dB}}")? {
                    let c = channel(ch)?;
                    match g {
                        Value::Array(a) if a.len() == BANDS => {
                            for (b, x) in a.iter().enumerate() {
                                s.eq[c][b] = num(x, "eq", -EQ_DB, EQ_DB)?;
                            }
                        }
                        Value::Object(m) => {
                            for (b, x) in m {
                                let b: usize = b.parse().ok().filter(|b| (1..=BANDS).contains(b)).ok_or_else(|| format!("eq band must be 1 … {BANDS}"))?;
                                s.eq[c][b - 1] = num(x, "eq", -EQ_DB, EQ_DB)?;
                            }
                        }
                        _ => return Err(format!("eq {ch} must be [{BANDS} dB] or {{band: dB}}")),
                    }
                }
            }
            "level_db" => {
                for (ch, x) in v.as_object().ok_or("level_db must be {channel: dB}")? {
                    s.level_db[channel(ch)?] = num(x, "level_db", -40.0, 12.0)?;
                }
            }
            "mute" => {
                for (ch, x) in v.as_object().ok_or("mute must be {channel: bool}")? {
                    s.mute[channel(ch)?] = x.as_bool().ok_or("mute must be true or false")?;
                }
            }
            "flat" => {
                let w = v.as_str().ok_or("flat must be a channel or \"all\"")?;
                if w.eq_ignore_ascii_case("all") {
                    s.eq = [[0.0; BANDS]; N];
                } else {
                    s.eq[channel(w)?] = [0.0; BANDS];
                }
            }
            _ => return Err(format!("the M419 has no setting '{k}'")),
        }
    }
    r.s = s;
    if let Some(f) = flow {
        if f != r.flow {
            r.flow = f;
            r.label.clear();
            r.channels = 0;
            return Ok(true);
        }
    }
    Ok(false)
}

/// POST /api/cinema: applies the change, saves and gives the status.
pub fn post(d: &Map<String, Value>) -> Result<Value, String> {
    let moved = apply(&mut lock(rack()), d)?;
    if moved {
        REV.fetch_add(1, Ordering::AcqRel);
    }
    SET_REV.fetch_add(1, Ordering::AcqRel);
    store::save();
    Ok(status())
}

/// Starts the processor once: restores cinema.json, starts the worker. Why: plugin.rs calls it when the MXL engine is up.
pub fn start() {
    static STARTED: OnceLock<()> = OnceLock::new();
    if STARTED.set(()).is_err() {
        return;
    }
    store::restore();
    REV.fetch_add(1, Ordering::AcqRel);
    SET_REV.fetch_add(1, Ordering::AcqRel);
    std::thread::Builder::new().name("cinema".into()).spawn(worker::worker).ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Rack {
        Rack { flow: String::new(), label: String::new(), channels: 0, in_peak: 0.0, s: Settings::default(), out_peak: [0.0; N], steer: [0.0; 4], error: String::new() }
    }

    #[test]
    fn the_api_sets_mode_noise_eq_levels() {
        let mut r = fresh();
        assert!(apply(&mut r, json!({"flow": "wbs-router-out1"}).as_object().unwrap()).unwrap());
        apply(&mut r, json!({"mode": "passive", "noise": "ls", "noise_db": -30, "surround_ms": 20,
            "eq": {"C": {"18": 6.0}, "L": vec![1.0; 31]}, "level_db": {"LFE": 10.0}, "mute": {"RS": true}}).as_object().unwrap()).unwrap();
        assert_eq!((r.s.mode, r.s.noise, r.s.noise_db, r.s.surround_ms), (Mode::Passive, Noise::On(4), -30.0, 20.0));
        assert_eq!((r.s.eq[2][17], r.s.eq[0][30], r.s.level_db[3], r.s.mute[5]), (6.0, 1.0, 10.0, true));
        apply(&mut r, json!({"format": "7.2.4", "noise": "LTR", "delay_ms": {"LTF": 12.5}, "level_db": {"LFE2": -3.0}}).as_object().unwrap()).unwrap();
        assert_eq!((r.s.format, r.s.noise, r.s.delay_ms[8], r.s.level_db[12]), (Format::F724, Noise::On(10), 12.5, -3.0));
        apply(&mut r, json!({"flat": "all"}).as_object().unwrap()).unwrap();
        assert_eq!(r.s.eq, [[0.0; BANDS]; N]);
    }

    #[test]
    fn bad_posts_change_nothing() {
        let mut r = fresh();
        assert!(apply(&mut r, json!({"mode": "passive", "surround_ms": 31}).as_object().unwrap()).is_err());
        assert_eq!(r.s.mode, Mode::Steered, "the whole body is checked first");
        assert!(apply(&mut r, json!({"eq": {"C": {"32": 1.0}}}).as_object().unwrap()).is_err());
        assert!(apply(&mut r, json!({"eq": {"X": {"1": 1.0}}}).as_object().unwrap()).is_err());
        assert!(apply(&mut r, json!({"eq": {"C": {"1": 13.0}}}).as_object().unwrap()).is_err());
        assert!(apply(&mut r, json!({"flow": OUT_FLOW}).as_object().unwrap()).is_err(), "no loop");
        assert!(apply(&mut r, json!({"what": 1}).as_object().unwrap()).is_err());
        assert!(apply(&mut r, json!({"format": "9.1.6"}).as_object().unwrap()).is_err());
        assert!(apply(&mut r, json!({"delay_ms": {"L": 51}}).as_object().unwrap()).is_err());
    }

    #[test]
    fn status_and_devices() {
        let st = status();
        assert_eq!(st["output"]["flow"], OUT_FLOW);
        assert_eq!(st["bands"].as_array().unwrap().len(), BANDS);
        assert_eq!(st["eq"]["LFE1"].as_array().unwrap().len(), BANDS);
        assert_eq!((st["output"]["channels"].as_u64(), st["output"]["dbfs"].as_array().unwrap().len()), (Some(13), 13));
        assert_eq!(st["format"], "5.1");
        assert_eq!(devices()[1].writes, [OUT_FLOW]);
    }
}
