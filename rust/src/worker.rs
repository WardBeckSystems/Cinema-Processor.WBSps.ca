// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The thread of the M419: it reads the input, decodes and equalises it (decoder.rs) and writes the 13-channel output.
//!
//! Why a separate file: lib.rs holds the state and the API; this file is the loop (the M826's worker, one input and
//! one six-channel output).

use crate::{rack, Cinema, N, OUT_FLOW, RATE, REV, SET_REV};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, Reader, MAX_BLOCK, MAX_CHANNELS, RING_S};

/// Makes the 13-channel output flow (L R C LFE1 LFE2 Lss Rss Lrs Rrs Ltf Rtf Ltr Rtr; the FORMAT's outputs play). Why: its AES67 transmitter, the DAs and the monitors read it, around the RX lines.
fn make_out() -> Arc<MxlFlow> {
    let e = engine();
    let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), OUT_FLOW, "M419 CINEMA 7.2.4", RATE, N, RATE as usize * RING_S, 256, "rack"));
    wbs_mxl::register_flow(f.clone());
    wbs_log::info("cinema", &format!("writing {OUT_FLOW} (7.2.4, {N} channels)"));
    f
}

/// Runs the processor for ever: opens the input, takes a block at its pace (or the wall clock: the noise plays with
/// no input), processes it and writes the output. Why: plugin.rs starts it once the MXL engine is up.
pub(crate) fn worker() {
    let out = make_out();
    let mut cin = Cinema::new(lock(rack()).s.clone(), RATE);
    let (mut rev, mut set_rev) = (u64::MAX, u64::MAX);
    let mut src = String::new();
    let mut reader: Option<Reader> = None;
    let mut cursor = 0usize;
    let mut tries = Instant::now() - Duration::from_secs(10);
    let mut quiet = Instant::now();
    let mut buf: [Vec<f64>; N] = Default::default();
    loop {
        let r_now = REV.load(Ordering::Acquire);
        if r_now != rev {
            rev = r_now;
            src = lock(rack()).flow.clone();
            reader = None;
            tries = Instant::now() - Duration::from_secs(10);
        }
        let s_now = SET_REV.load(Ordering::Acquire);
        if s_now != set_rev {
            set_rev = s_now;
            cin.s = lock(rack()).s.clone();
            cin.apply();
        }
        // a flow made again under the same id: open it again
        if let Some(Reader::Own(f)) = &reader {
            if engine().flow(&src).is_none_or(|g| !Arc::ptr_eq(&g, f)) {
                reader = None;
            }
        }
        if !src.is_empty() && reader.is_none() && tries.elapsed() >= Duration::from_secs(1) {
            tries = Instant::now();
            let err = match Reader::open(&src) {
                Some(rd) if (1..=MAX_CHANNELS).contains(&rd.channels()) => {
                    cursor = rd.head().unwrap_or(0);
                    let mut r = lock(rack());
                    r.label = rd.label();
                    r.channels = rd.channels();
                    let e = if rd.rate() != RATE { format!("{}: {} Hz (the M419 runs at 48 kHz)", src, rd.rate()) } else { String::new() };
                    reader = Some(rd);
                    e
                }
                Some(rd) => format!("{src}: {} channels (1 … {MAX_CHANNELS})", rd.channels()),
                None => format!("{src} not found"),
            };
            lock(rack()).error = err;
        }
        // the clock: the input; without one, the wall clock (the noise and the ramps still run)
        let (n, input): (usize, Vec<Vec<f64>>) = match &reader {
            Some(rd) => {
                let Some(head) = rd.head() else {
                    reader = None;
                    continue;
                };
                let len = rd.len().max(1);
                let mut a = (head + len - cursor) % len;
                if a > MAX_BLOCK {
                    cursor = (head + len - MAX_BLOCK) % len;
                    a = MAX_BLOCK;
                }
                let c = rd.read(cursor, a);
                cursor = (cursor + a) % len;
                quiet = Instant::now();
                (a, c.into_iter().map(|ch| ch.into_iter().map(f64::from).collect()).collect())
            }
            None => {
                let n = (RATE as f64 * quiet.elapsed().as_secs_f64()) as usize;
                if n > 0 {
                    quiet = Instant::now();
                }
                (n.min(MAX_BLOCK), Vec::new())
            }
        };
        if n == 0 {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        let in_peak = input.iter().flat_map(|c| c.iter()).fold(0.0f64, |m, v| m.max(v.abs())) as f32;
        cin.process(RATE, &input, n, &mut buf);
        {
            let mut r = lock(rack());
            r.in_peak = in_peak;
            r.out_peak = cin.peak;
            r.steer = cin.steer;
        }
        wbs_mxl::write_planar(&out, &buf);
        std::thread::sleep(Duration::from_millis(2));
    }
}
