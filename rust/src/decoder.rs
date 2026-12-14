// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M419's signal: a matrixed stereo pair (Lt / Rt) decoded to 5.1 … 7.2.4, the B-chain equaliser on each of the six
//! channels, and the pink noise for aligning the room. No allocation in [`Cinema::process`] once the rate is known.
//!
//! The matrix it decodes (the 4:2:4 matrix every archive stereo surround mix was made with; here without the ±90°
//! shifts, which only spread a mono surround):
//!
//! ```text
//!   Lt = L + 0.707 C + 0.707 S        Rt = R + 0.707 C − 0.707 S
//! ```
//!
//! PASSIVE: L = Lt, R = Rt, C = 0.707 (Lt + Rt), S = 0.707 (Lt − Rt). Each source also leaks 3 dB down into its two
//! neighbours, so a centre voice comes out of L and R too.
//!
//! STEERED: the passive outputs, with what leaks cancelled. From the envelopes (rectified, 20 ms) of Lt, Rt, M =
//! (Lt + Rt) / 2 and D = (Lt − Rt) / 2, two dominances in −1 … 1: lr = (eLt − eRt) / (eLt + eRt) and
//! cs = (eM − eD) / (eM + eD). Their positive and negative halves are four steering gains aL, aR, aC, aS (0 … 1):
//!
//! ```text
//!   L = Lt − aC M − aS D            R = Rt − aC M + aS D
//!   C = √2 (M − aL Lt / 2 − aR Rt / 2)      S = √2 (D − aL Lt / 2 + aR Rt / 2)
//! ```
//!
//! A source alone in L makes aL = 1, aC = aS = 0: C and S cancel to nothing and R has none. Alone in C: aC = 1, and L and
//! R cancel. Alone in S: aS = 1. So each of the four arrives in its own channel and in no other (the done-when of
//! XTM.WBSps.ca#144: at least 15 dB). With mixed sources the gains fall towards 0 and the decoder towards PASSIVE.
//!
//! Then: S delayed SURROUND DELAY (0 … 30 ms, 15 to start: the precedence effect keeps the front in front) and low
//! passed at 7 kHz, shared with equal power by the surround outputs of the FORMAT on each side (side, rear, top front,
//! top rear: S / √m each); the LFE is M low passed at 120 Hz (4th order).
//!
//! 7.2.4 (user, 2026-12-13: "add the 4 height channels ... make it fully 7.2.4 capable"): thirteen outputs
//! L R C LFE1 LFE2 Lss Rss Lrs Rrs Ltf Rtf Ltr Rtr (in the flow LFE2 last: see CHANNELS); FORMAT 5.1 / 7.1 / 5.1.4 / 7.1.4 /
//! 7.2.4 says which of them play (the others are silent). THROUGH takes a 6 (5.1), 8 (7.1), 10 (5.1.4), 12 (7.1.4) or
//! 13 (7.2.4) channel input and fits it to the FORMAT:
//! - down: absent heights fold into the bed (Ltf → L, Ltr → Lrs, or Lss without rears, each −3 dB); absent rears
//!   into the sides (−3 dB); an absent LFE2 into LFE1 (−3 dB);
//! - up: sides without rears are shared with the rears (−3 dB each); one LFE feeds both subwoofers; a THROUGH input
//!   without heights leaves them silent (nothing is made up).
//! Last, each output's B-chain: 31 third-octave bells (±12 dB), DELAY (0 … 50 ms, the room's alignment), LEVEL, MUTE.

use wbs_filter_design::biquad::{Cascade, Coef};
use wbs_filter_design::proto::{self, Family, Kind};
use wbs_filter_design::rbj::{self, Shape};
use wbs_filter_design::THIRD_OCTAVES;

/// The number of outputs. Why: 7.2.4 = seven bed, two LFE, four heights.
pub const N: usize = 13;
/// The thirteen outputs, in the order of the flow. Why: the names on the face, the API and the meters.
///
/// The order keeps the usual layouts as its first channels: the first 6 are a 5.1 (L R C LFE Ls Rs), the first 8 a 7.1,
/// the first 12 a 7.1.4; LFE2 comes last. Why: the AMS-81's Lo/Ro, the insert racks and any 5.1 reader of the flow
/// read it right; the face shows the outputs in the room's order (L R C LFE1 LFE2 Lss Rss Lrs Rrs Ltf Rtf Ltr Rtr).
pub const CHANNELS: [&str; N] = ["L", "R", "C", "LFE1", "LSS", "RSS", "LRS", "RRS", "LTF", "RTF", "LTR", "RTR", "LFE2"];
/// The indices of the outputs. Why: the rules below name them.
const L: usize = 0;
const R: usize = 1;
const C: usize = 2;
const LFE1: usize = 3;
const LSS: usize = 4;
const RSS: usize = 5;
const LRS: usize = 6;
const RRS: usize = 7;
const LTF: usize = 8;
const RTF: usize = 9;
const LTR: usize = 10;
const RTR: usize = 11;
const LFE2: usize = 12;
/// −3 dB. Why: every fold and share keeps the power.
const K: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The bands of each channel's B-chain. Why: the GEQ-31, third octaves 20 Hz … 20 kHz.
pub const BANDS: usize = 31;
/// The B-chain gain range, dB. Why: a room correction, not a tone control.
pub const EQ_DB: f64 = 12.0;
/// The longest surround delay, ms.
pub const MAX_DELAY_MS: f64 = 30.0;
/// The longest output DELAY, ms. Why: about 17 m of room to align.
pub const MAX_OUT_DELAY_MS: f64 = 50.0;

/// Gives the output index of a name (any case; the 5.1 names LFE, LS, RS too). Why: the API, the store and the face.
pub fn channel_of(k: &str) -> Option<usize> {
    let k = k.to_ascii_uppercase();
    let k = match k.as_str() {
        "LFE" => "LFE1",
        "LS" => "LSS",
        "RS" => "RSS",
        o => o,
    };
    CHANNELS.iter().position(|c| *c == k)
}

/// The loudspeaker layouts. Why: a room has one; the outputs it lacks are silent and their sound folds into the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    F51,
    F71,
    F514,
    F714,
    F724,
}

impl Format {
    /// All, smallest first. Why: the face's keys and the parameter's options.
    pub const ALL: [Format; 5] = [Format::F51, Format::F71, Format::F514, Format::F714, Format::F724];
    /// The word of the API. Why: settings are JSON words.
    pub fn word(self) -> &'static str {
        match self {
            Format::F51 => "5.1",
            Format::F71 => "7.1",
            Format::F514 => "5.1.4",
            Format::F714 => "7.1.4",
            Format::F724 => "7.2.4",
        }
    }
    /// Reads a word. Why: the inverse of [`Format::word`].
    pub fn from_word(w: &str) -> Option<Format> {
        Format::ALL.into_iter().find(|f| f.word() == w)
    }
    /// True when the layout has rear surrounds. Why: the folds.
    pub fn rears(self) -> bool {
        matches!(self, Format::F71 | Format::F714 | Format::F724)
    }
    /// True when the layout has the four heights.
    pub fn heights(self) -> bool {
        matches!(self, Format::F514 | Format::F714 | Format::F724)
    }
    /// True when the layout has the second LFE.
    pub fn lfe2(self) -> bool {
        self == Format::F724
    }
    /// True when output `c` plays in this layout. Why: the others are silent, dim on the face.
    pub fn has(self, c: usize) -> bool {
        match c {
            LFE2 => self.lfe2(),
            LRS | RRS => self.rears(),
            LTF | RTF | LTR | RTR => self.heights(),
            _ => true,
        }
    }
    /// The layout of a THROUGH input of `n` channels (6, 8, 10, 12, 13). Why: a flow says its width, not its layout.
    pub fn of_width(n: usize) -> Option<Format> {
        match n {
            6 => Some(Format::F51),
            8 => Some(Format::F71),
            10 => Some(Format::F514),
            12 => Some(Format::F714),
            13.. => Some(Format::F724),
            _ => None,
        }
    }
    /// The output each input channel of this layout's flow is, in the usual channel order of each width. Why: THROUGH.
    fn order(self) -> &'static [usize] {
        match self {
            Format::F51 => &[L, R, C, LFE1, LSS, RSS],
            Format::F71 => &[L, R, C, LFE1, LSS, RSS, LRS, RRS],
            Format::F514 => &[L, R, C, LFE1, LSS, RSS, LTF, RTF, LTR, RTR],
            Format::F714 => &[L, R, C, LFE1, LSS, RSS, LRS, RRS, LTF, RTF, LTR, RTR],
            Format::F724 => &[L, R, C, LFE1, LSS, RSS, LRS, RRS, LTF, RTF, LTR, RTR, LFE2],
        }
    }
}

/// Fits `y` (laid out as `from`) to the layout `to`: the folds down, then the shares up. Why: THROUGH of any width into
/// any room; the module doc gives the rules.
pub fn fit(y: &mut [f64; N], from: Format, to: Format) {
    if from.heights() && !to.heights() {
        y[L] += K * y[LTF];
        y[R] += K * y[RTF];
        let (l, r) = if from.rears() { (LRS, RRS) } else { (LSS, RSS) };
        y[l] += K * y[LTR];
        y[r] += K * y[RTR];
        for c in [LTF, RTF, LTR, RTR] {
            y[c] = 0.0;
        }
    }
    if from.rears() && !to.rears() {
        y[LSS] += K * y[LRS];
        y[RSS] += K * y[RRS];
        y[LRS] = 0.0;
        y[RRS] = 0.0;
    }
    if !from.rears() && to.rears() {
        y[LSS] *= K;
        y[RSS] *= K;
        y[LRS] = y[LSS];
        y[RRS] = y[RSS];
    }
    if from.lfe2() && !to.lfe2() {
        y[LFE1] += K * y[LFE2];
        y[LFE2] = 0.0;
    } else if !from.lfe2() && to.lfe2() {
        y[LFE2] = y[LFE1];
    }
}

/// How the input becomes the room's layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Passive,
    Steered,
    /// a 5.1 … 7.2.4 input passes, fitted to the FORMAT (only the B-chain and the levels)
    Through,
}

impl Mode {
    /// The word of the API. Why: settings are JSON words.
    pub fn word(self) -> &'static str {
        match self {
            Mode::Passive => "passive",
            Mode::Steered => "steered",
            Mode::Through => "through",
        }
    }
    /// Reads a word. Why: the inverse of [`Mode::word`].
    pub fn from_word(w: &str) -> Option<Mode> {
        match w {
            "passive" => Some(Mode::Passive),
            "steered" => Some(Mode::Steered),
            "through" => Some(Mode::Through),
            _ => None,
        }
    }
}

/// The pink noise: off, on one output, or stepping round the outputs the FORMAT plays (each NOISE_STEP_S). Why:
/// aligning a room, one loudspeaker at a time, as a cinema's B-chain is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise {
    Off,
    On(usize),
    Cycle,
}
/// How long the cycling noise stays on each output, s.
pub const NOISE_STEP_S: f64 = 4.0;

/// The settings of the processor. Why: the API, the store and the tests set it whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    pub format: Format,
    pub surround_ms: f64,
    pub noise: Noise,
    /// the noise's level, dBFS RMS (−20 is the reference: 85 dB SPL in a calibrated room)
    pub noise_db: f64,
    /// the B-chain: per output, 31 gains in dB
    pub eq: [[f64; BANDS]; N],
    pub level_db: [f64; N],
    pub delay_ms: [f64; N],
    pub mute: [bool; N],
}

impl Default for Settings {
    /// STEERED into 5.1, surround 15 ms, noise off at −20 dBFS, the B-chain flat, every level 0 dB, no delays. Why:
    /// archive stereo up-mixed at once, in the commonest room.
    fn default() -> Settings {
        Settings {
            mode: Mode::Steered, format: Format::F51, surround_ms: 15.0, noise: Noise::Off, noise_db: -20.0,
            eq: [[0.0; BANDS]; N], level_db: [0.0; N], delay_ms: [0.0; N], mute: [false; N],
        }
    }
}

/// One-pole envelope follower. Why: the steering reads the level of Lt, Rt, M and D.
#[derive(Clone, Copy, Default)]
struct Env(f64);
impl Env {
    #[inline]
    fn run(&mut self, x: f64, k: f64) -> f64 {
        self.0 = k * self.0 + (1.0 - k) * x.abs();
        self.0
    }
}
/// The pink noise generator (the generators' filter, Generators.WBSps.ca `spitter.rs`), unit RMS. Why: the alignment
/// signal; the same colour as the console's other pink noise.
#[derive(Clone)]
struct Pink {
    seed: u32,
    b: [f64; 7],
}
impl Pink {
    fn new() -> Pink {
        Pink { seed: 0x2545f491, b: [0.0; 7] }
    }
    #[inline]
    fn next(&mut self) -> f64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        let w = x as f64 / 4294967296.0 * 2.0 - 1.0;
        let b = &mut self.b;
        b[0] = 0.99886 * b[0] + w * 0.0555179;
        b[1] = 0.99332 * b[1] + w * 0.0750759;
        b[2] = 0.969 * b[2] + w * 0.153852;
        b[3] = 0.8665 * b[3] + w * 0.3104856;
        b[4] = 0.55 * b[4] + w * 0.5329522;
        b[5] = -0.7616 * b[5] - w * 0.016898;
        let v = b.iter().sum::<f64>() + w * 0.5362;
        b[6] = w * 0.115926;
        // the filter's RMS for uniform white in −1 … 1 is 1.764 (measured over 120 s at 48 kHz); scaled to 1
        v / 1.764
    }
}

/// The processor: the settings, the filters, the surround line, the output lines and the steering state.
pub struct Cinema {
    pub s: Settings,
    rate: u32,
    env: [Env; 4],
    k_env: f64,
    lfe: Cascade,
    surround_lp: Cascade,
    line: Vec<f64>,
    w: usize,
    /// each output's DELAY line, and its write position
    out_line: Vec<Vec<f64>>,
    ow: usize,
    bchain: Vec<Cascade>,
    pink: Pink,
    t: u64,
    /// the steering gains now (aL, aR, aC, aS), for the face
    pub steer: [f64; 4],
    /// each output's peak in the last block
    pub peak: [f64; N],
}

impl Cinema {
    /// Makes a processor with `s` at `rate`. Why: the worker makes one, the tests many.
    pub fn new(s: Settings, rate: u32) -> Cinema {
        let mut c = Cinema {
            s, rate: 0, env: [Env::default(); 4], k_env: 0.0, lfe: Cascade::new(2), surround_lp: Cascade::new(1), line: Vec::new(), w: 0,
            out_line: Vec::new(), ow: 0, bchain: (0..N).map(|_| Cascade::new(BANDS)).collect(), pink: Pink::new(), t: 0, steer: [0.0; 4],
            peak: [0.0; N],
        };
        c.set_rate(rate);
        c
    }

    /// Designs every filter for `rate`. Why: a new rate; new settings call [`Cinema::apply`].
    fn set_rate(&mut self, rate: u32) {
        self.rate = rate.max(8000);
        let fs = self.rate as f64;
        self.k_env = (-1.0 / (0.020 * fs)).exp();
        self.lfe.set(&proto::design(Family::LinkwitzRiley, 4, Kind::LowPass, 120.0, fs));
        self.surround_lp.set(&proto::design(Family::Butterworth, 2, Kind::LowPass, 7000.0, fs));
        self.line = vec![0.0; (MAX_DELAY_MS * 1e-3 * fs) as usize + 2];
        self.w = 0;
        self.out_line = vec![vec![0.0; (MAX_OUT_DELAY_MS * 1e-3 * fs) as usize + 2]; N];
        self.ow = 0;
        self.apply();
    }

    /// Takes new settings into the B-chain. Why: the API changes the gains while audio runs (Cascade keeps its state).
    pub fn apply(&mut self) {
        let fs = self.rate as f64;
        let q = rbj::q_of_width(1.0 / 3.0);
        for (ch, cas) in self.bchain.iter_mut().enumerate() {
            let secs: Vec<Coef> = (0..BANDS)
                .filter(|&b| self.s.eq[ch][b].abs() > 1e-6 && THIRD_OCTAVES[b] < fs * 0.45)
                .map(|b| rbj::section_matched(Shape::Bell, THIRD_OCTAVES[b], q, self.s.eq[ch][b], fs))
                .collect();
            cas.set(&secs);
        }
    }

    /// Gives the B-chain's response of output `ch` at `hz`, dB. Why: the face draws it; the tests check it.
    pub fn eq_db(&self, ch: usize, hz: f64) -> f64 {
        wbs_filter_design::biquad::db(self.bchain[ch].coefs(), hz, self.rate as f64)
    }

    /// The outputs the noise steps round: those the FORMAT plays. Why: CYCLE walks the room's loudspeakers only.
    fn played(&self) -> impl Iterator<Item = usize> + '_ {
        (0..N).filter(|&c| self.s.format.has(c))
    }

    /// Processes one block: `input` planar (2 channels: Lt Rt; 1: mono into C; 6 / 8 / 10 / 12 / 13: a 5.1 … 7.2.4 for
    /// THROUGH), `out` thirteen planar channels of `n` frames (resized here once). Why: the worker's block.
    pub fn process(&mut self, rate: u32, input: &[Vec<f64>], n: usize, out: &mut [Vec<f64>; N]) {
        if rate != self.rate && rate > 0 {
            self.set_rate(rate);
        }
        for o in out.iter_mut() {
            o.resize(n, 0.0);
        }
        let fs = self.rate as f64;
        let fmt = self.s.format;
        let get = |c: usize, i: usize| input.get(c).and_then(|v| v.get(i)).copied().unwrap_or(0.0);
        let wide = Format::of_width(input.len());
        let mode = match (self.s.mode, wide) {
            (Mode::Through, None) => Mode::Steered,
            (m, _) => m,
        };
        let len = self.line.len();
        let d = ((self.s.surround_ms * 1e-3 * fs).round() as usize).min(len - 1);
        let k = self.k_env;
        let mut steer = self.steer;
        // the decoded surround is shared by m outputs a side: side, rear, top front, top rear
        let m = 1 + fmt.rears() as usize + 2 * fmt.heights() as usize;
        let share = 1.0 / (m as f64).sqrt();
        let played: Vec<usize> = self.played().collect();
        for i in 0..n {
            let mut y = [0.0f64; N];
            if let (Mode::Through, Some(from)) = (mode, wide) {
                for (k, &c) in from.order().iter().enumerate() {
                    y[c] = get(k, i);
                }
                fit(&mut y, from, fmt);
            } else {
                let (lt, rt) = if input.len() == 1 { (get(0, i), get(0, i)) } else { (get(0, i), get(1, i)) };
                let mm = 0.5 * (lt + rt);
                let dd = 0.5 * (lt - rt);
                let (mut l, mut r, mut c, mut s) = (lt, rt, std::f64::consts::SQRT_2 * mm, std::f64::consts::SQRT_2 * dd);
                if mode == Mode::Steered {
                    let (el, er, em, ed) = (self.env[0].run(lt, k), self.env[1].run(rt, k), self.env[2].run(mm, k), self.env[3].run(dd, k));
                    let lr = if el + er > 1e-9 { (el - er) / (el + er) } else { 0.0 };
                    let cs = if em + ed > 1e-9 { (em - ed) / (em + ed) } else { 0.0 };
                    let (al, ar, ac, as_) = (lr.max(0.0), (-lr).max(0.0), cs.max(0.0), (-cs).max(0.0));
                    steer = [al, ar, ac, as_];
                    l = lt - ac * mm - as_ * dd;
                    r = rt - ac * mm + as_ * dd;
                    c = std::f64::consts::SQRT_2 * (mm - 0.5 * al * lt - 0.5 * ar * rt);
                    s = std::f64::consts::SQRT_2 * (dd - 0.5 * al * lt + 0.5 * ar * rt);
                }
                // the surround: delayed, 7 kHz, −3 dB to each side, shared by the side's surround outputs
                self.line[self.w] = s;
                let sd = self.line[(self.w + len - d) % len];
                self.w = (self.w + 1) % len;
                let sd = self.surround_lp.run(0, sd) * K * share;
                let lfe = self.lfe.run(0, mm);
                y[L] = l;
                y[R] = r;
                y[C] = c;
                y[LFE1] = lfe;
                if fmt.lfe2() {
                    y[LFE2] = lfe;
                }
                for o in [LSS, RSS, LRS, RRS, LTF, RTF, LTR, RTR] {
                    if fmt.has(o) {
                        y[o] = sd;
                    }
                }
            }
            // the pink noise replaces the programme on its output (the others silent), as a room is aligned
            let on = match self.s.noise {
                Noise::Off => None,
                Noise::On(ch) => Some(ch),
                Noise::Cycle => Some(played[((self.t as f64 / fs / NOISE_STEP_S) as usize) % played.len()]),
            };
            if let Some(ch) = on {
                let p = self.pink.next() * 10f64.powf(self.s.noise_db / 20.0);
                y = [0.0; N];
                y[ch] = p;
            }
            self.t += 1;
            for (c, o) in out.iter_mut().enumerate() {
                o[i] = y[c];
            }
        }
        self.steer = steer;
        let ol = self.out_line.first().map_or(1, Vec::len);
        let ow = self.ow;
        for c in 0..N {
            let g = if self.s.mute[c] || !fmt.has(c) { 0.0 } else { 10f64.powf(self.s.level_db[c] / 20.0) };
            let dl = ((self.s.delay_ms[c] * 1e-3 * fs).round() as usize).min(ol - 1);
            let line = &mut self.out_line[c];
            let o = &mut out[c];
            let mut w = ow;
            for x in o.iter_mut() {
                line[w] = self.bchain[c].run(0, *x);
                *x = line[(w + ol - dl) % ol] * g;
                w = (w + 1) % ol;
            }
            self.peak[c] = o.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        }
        self.ow = (ow + n) % ol;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Encodes `src` (L, R, C, S: which one carries a 1 kHz tone at −10 dBFS) with the 4:2:4 matrix, two seconds.
    fn encoded(src: usize) -> Vec<Vec<f64>> {
        let n = 96000;
        let a = 10f64.powf(-10.0 / 20.0);
        let k = std::f64::consts::FRAC_1_SQRT_2;
        let (mut lt, mut rt) = (vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            let x = a * (std::f64::consts::TAU * 1000.0 * i as f64 / 48000.0).sin();
            match src {
                0 => lt[i] = x,
                1 => rt[i] = x,
                2 => {
                    lt[i] = k * x;
                    rt[i] = k * x;
                }
                _ => {
                    lt[i] = k * x;
                    rt[i] = -k * x;
                }
            }
        }
        vec![lt, rt]
    }

    /// Decodes `input` in 256-frame blocks with `s`; gives the six channels' RMS (dB) over the last second.
    fn decode(s: Settings, input: &[Vec<f64>]) -> [f64; N] {
        let mut c = Cinema::new(s, 48000);
        let n = input[0].len();
        let mut all: [Vec<f64>; N] = Default::default();
        let mut out: [Vec<f64>; N] = Default::default();
        let mut at = 0;
        while at < n {
            let e = (at + 256).min(n);
            let blk: Vec<Vec<f64>> = input.iter().map(|v| v[at..e].to_vec()).collect();
            c.process(48000, &blk, e - at, &mut out);
            for k in 0..N {
                all[k].extend_from_slice(&out[k]);
            }
            at = e;
        }
        std::array::from_fn(|k| {
            let t = &all[k][n / 2..];
            10.0 * (t.iter().map(|v| v * v).sum::<f64>() / t.len() as f64 + 1e-30).log10()
        })
    }

    /// Decodes `input` with `s`; gives each channel's 1 kHz level (dB, a single-bin DFT over the last second).
    fn tone_levels(s: Settings, input: &[Vec<f64>]) -> [f64; N] {
        let mut c = Cinema::new(s, 48000);
        let n = input[0].len();
        let mut all: [Vec<f64>; N] = Default::default();
        let mut out: [Vec<f64>; N] = Default::default();
        for at in (0..n).step_by(256) {
            let e = (at + 256).min(n);
            let blk: Vec<Vec<f64>> = input.iter().map(|v| v[at..e].to_vec()).collect();
            c.process(48000, &blk, e - at, &mut out);
            for k in 0..N {
                all[k].extend_from_slice(&out[k]);
            }
        }
        std::array::from_fn(|k| {
            let t = &all[k][n / 2..];
            let (mut re, mut im) = (0.0, 0.0);
            for (i, v) in t.iter().enumerate() {
                let ph = std::f64::consts::TAU * 1000.0 * i as f64 / 48000.0;
                re += v * ph.cos();
                im += v * ph.sin();
            }
            20.0 * (2.0 * (re * re + im * im).sqrt() / t.len() as f64 + 1e-30).log10()
        })
    }

    #[test]
    fn a_matrixed_test_signal_decodes_to_its_channel_with_15_db_separation() {
        // The done-when of XTM.WBSps.ca#144: L, R, C and S each encoded alone; STEERED, each decodes to its own
        // channel(s) (S: Ls and Rs) at least 15 dB over every other of L, R, C, Ls, Rs. PASSIVE, for contrast, leaks
        // 3 dB into the neighbours (C into L and R).
        let own: [&[usize]; 4] = [&[0], &[1], &[2], &[4, 5]];
        for src in 0..4 {
            let lv = decode(Settings::default(), &encoded(src));
            let mine = own[src].iter().map(|&k| lv[k]).fold(f64::MIN, f64::max);
            for k in [0usize, 1, 2, 4, 5] {
                if own[src].contains(&k) {
                    continue;
                }
                assert!(mine - lv[k] >= 15.0, "source {} → {}: {:.1} dB over {} ({:.1})", ["L", "R", "C", "S"][src], CHANNELS[own[src][0]], mine - lv[k], CHANNELS[k], lv[k]);
            }
        }
        // with a bed under it: the centre tone at −10 dBFS and independent noise in L and R 20 dB down; the tone's
        // 1 kHz in L, R and S stays at least 15 dB under its level in C
        let mut bed = encoded(2);
        let mut seed = 0x1234_5678u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f64 / 4294967296.0 * 2.0 - 1.0
        };
        for i in 0..bed[0].len() {
            bed[0][i] += 0.05 * rnd();
            bed[1][i] += 0.05 * rnd();
        }
        let t = tone_levels(Settings::default(), &bed);
        for k in [0usize, 1, 4] {
            assert!(t[2] - t[k] >= 15.0, "C over a bed → {}: {:.1} dB", CHANNELS[k], t[2] - t[k]);
        }
        let p = decode(Settings { mode: Mode::Passive, ..Settings::default() }, &encoded(2));
        assert!((p[2] - p[0] - 3.0).abs() < 0.1, "PASSIVE: C leaks into L 3 dB down ({:.2} {:.2})", p[2], p[0]);
    }

    #[test]
    fn levels_lfe_surround_delay_and_through() {
        // the centre arrives at its own level (−10 dBFS peak = −13 dB RMS); the LFE carries a 50 Hz mono but not 1 kHz
        let lv = decode(Settings::default(), &encoded(2));
        assert!((lv[2] + 13.01).abs() < 0.1, "C {:.2}", lv[2]);
        assert!(lv[3] < lv[2] - 40.0, "1 kHz is out of the LFE");
        let n = 96000;
        let lo: Vec<f64> = (0..n).map(|i| 0.3 * (std::f64::consts::TAU * 50.0 * i as f64 / 48000.0).sin()).collect();
        let lv = decode(Settings::default(), &[lo.clone(), lo]);
        assert!(lv[3] > -14.0, "50 Hz in the LFE: {:.1}", lv[3]);
        // the surround is late by SURROUND DELAY: a click in S leaves Ls 15 ms later
        let mut c = Cinema::new(Settings::default(), 48000);
        let mut lt = vec![0.0; 2048];
        let mut rt = vec![0.0; 2048];
        lt[0] = 0.5;
        rt[0] = -0.5;
        let mut out: [Vec<f64>; N] = Default::default();
        c.process(48000, &[lt, rt], 2048, &mut out);
        let at = out[4].iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap().0;
        assert!((720..730).contains(&at), "Ls peaks at {at} (720 = 15 ms, plus the 7 kHz filter's delay)");
        // THROUGH: a 5.1 passes untouched
        let six: Vec<Vec<f64>> = (0..6).map(|k| vec![0.1 * (k + 1) as f64; 64]).collect();
        let mut c = Cinema::new(Settings { mode: Mode::Through, ..Settings::default() }, 48000);
        c.process(48000, &six, 64, &mut out);
        for (k, o) in [L, R, C, LFE1, LSS, RSS].into_iter().enumerate() {
            assert!((out[o][63] - 0.1 * (k + 1) as f64).abs() < 1e-12);
        }
    }

    #[test]
    fn b_chain_noise_and_mute() {
        // the B-chain: +6 dB at 1 kHz on C reads +6 at 1 kHz and about 0 two octaves away; other channels flat
        let mut s = Settings::default();
        s.eq[2][17] = 6.0;
        let c = Cinema::new(s.clone(), 48000);
        assert!((c.eq_db(2, 1000.0) - 6.0).abs() < 0.05 && c.eq_db(2, 250.0).abs() < 0.3 && c.eq_db(0, 1000.0).abs() < 1e-9);
        // the noise: on Rs alone, at −20 dBFS RMS (± 1 dB over two seconds), every other channel silent
        let n = 96000;
        let z = vec![vec![0.0; n], vec![0.0; n]];
        let lv = decode(Settings { noise: Noise::On(RSS), ..Settings::default() }, &z);
        assert!((lv[RSS] + 20.0).abs() < 1.0, "pink on Rs at {:.2}", lv[RSS]);
        assert!(lv.iter().enumerate().all(|(c, v)| c == RSS || *v < -200.0));
        // MUTE and LEVEL
        let mut s = Settings::default();
        s.mute[2] = true;
        s.level_db[0] = -6.0;
        let lv = decode(s, &encoded(2));
        assert!(lv[2] < -200.0);
        let mut s = Settings::default();
        s.level_db[L] = -6.0;
        let lv = decode(s, &encoded(0));
        assert!((lv[0] + 19.03).abs() < 0.1, "L at −6 dB: {:.2}", lv[0]);
    }

    #[test]
    fn formats_fold_down_and_share_up() {
        // 7.2.4 THROUGH into 5.1: heights fold into the bed at −3 dB, rears into the sides, LFE2 into LFE1
        let mut y = [0.0; N];
        for (c, v) in y.iter_mut().enumerate() {
            *v = 1.0 + c as f64;
        }
        let mut d = y;
        fit(&mut d, Format::F724, Format::F51);
        assert!((d[L] - (y[L] + K * y[LTF])).abs() < 1e-12, "L + Ltf");
        assert!((d[LSS] - (y[LSS] + K * (y[LRS] + K * y[LTR]))).abs() < 1e-12, "Lss + Lrs (+ Ltr through the rear)");
        assert!((d[LFE1] - (y[LFE1] + K * y[LFE2])).abs() < 1e-12, "LFE1 + LFE2");
        assert!([LFE2, LRS, RRS, LTF, RTF, LTR, RTR].iter().all(|&c| d[c] == 0.0));
        // 5.1.4 into 7.1: Ltr folds into the side (no rear in the source), then the sides share with the rears
        let mut e = [0.0; N];
        e[LSS] = 1.0;
        e[LTR] = 1.0;
        fit(&mut e, Format::F514, Format::F71);
        assert!((e[LSS] - K * (1.0 + K)).abs() < 1e-12 && (e[LRS] - e[LSS]).abs() < 1e-12);
        // 5.1 into 7.2.4: one LFE feeds both subwoofers; no heights made up
        let mut u = [0.0; N];
        u[LFE1] = 0.5;
        fit(&mut u, Format::F51, Format::F724);
        assert_eq!((u[LFE2], u[LTF]), (0.5, 0.0));
        // the same layout passes untouched
        let mut same = y;
        fit(&mut same, Format::F714, Format::F714);
        assert_eq!(same, y);
        // width → layout, and which outputs each plays
        assert_eq!([6, 8, 10, 12, 13].map(Format::of_width), Format::ALL.map(Some));
        assert_eq!(Format::ALL.map(|f| (0..N).filter(|&c| f.has(c)).count()), [6, 8, 10, 12, 13]);
    }

    #[test]
    fn a_decoded_surround_fills_7_2_4_with_equal_power() {
        // S alone, decoded STEERED into 7.2.4: the side, rear and two heights of each side share it (−6 dB each, the
        // same power as 5.1's one side), both LFE outputs carry the low end, the front stays quiet
        let s51 = decode(Settings::default(), &encoded(3));
        let s724 = decode(Settings { format: Format::F724, ..Settings::default() }, &encoded(3));
        for c in [LSS, RSS, LRS, RRS, LTF, RTF, LTR, RTR] {
            assert!((s724[c] - (s51[LSS] - 6.02)).abs() < 0.1, "{} {:.2} vs 5.1 Ls {:.2}", CHANNELS[c], s724[c], s51[LSS]);
        }
        assert!(s724[C] < s724[LSS] - 15.0);
        let lo: Vec<f64> = (0..96000).map(|i| 0.3 * (std::f64::consts::TAU * 50.0 * i as f64 / 48000.0).sin()).collect();
        let l = decode(Settings { format: Format::F724, ..Settings::default() }, &[lo.clone(), lo]);
        assert!((l[LFE1] - l[LFE2]).abs() < 1e-9 && l[LFE1] > -14.0);
        // 5.1: the outputs it lacks are silent
        assert!([LFE2, LRS, RRS, LTF, RTF, LTR, RTR].iter().all(|&c| s51[c] < -200.0));
    }

    #[test]
    fn each_output_has_its_delay() {
        // a 7.1.4 THROUGH click: Ltf delayed 10 ms leaves 480 samples late, the others at once
        let mut s = Settings { mode: Mode::Through, format: Format::F714, ..Settings::default() };
        s.delay_ms[LTF] = 10.0;
        let mut c = Cinema::new(s, 48000);
        let mut inp = vec![vec![0.0; 1024]; 12];
        inp[0][0] = 1.0;
        inp[8][0] = 1.0; // Ltf in a 7.1.4 flow
        let mut out: [Vec<f64>; N] = Default::default();
        c.process(48000, &inp, 1024, &mut out);
        let at = |c: usize| out[c].iter().position(|v| v.abs() > 0.5);
        assert_eq!((at(L), at(LTF)), (Some(0), Some(480)));
    }
}
