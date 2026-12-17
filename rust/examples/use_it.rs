// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! A centre voice in an Lt / Rt pair comes out of C alone. Run: `cargo run -p wbs-cinema --example use_it`.
use wbs_cinema::{channel_of, Cinema, Settings, N};

fn main() {
    let mut cinema = Cinema::new(Settings::default(), 48000); // STEERED into 5.1
    let voice: Vec<f64> = (0..48000).map(|i| (i as f64 * 0.13).sin() * 0.25).collect();
    let mut out: [Vec<f64>; N] = Default::default();
    for block in voice.chunks(480) {
        cinema.process(48000, &[block.to_vec(), block.to_vec()], block.len(), &mut out);
    }
    let (c, l) = (channel_of("C").unwrap(), channel_of("L").unwrap());
    assert!(cinema.peak[c] > 0.2 && cinema.peak[l] < cinema.peak[c] / 5.0);
}
