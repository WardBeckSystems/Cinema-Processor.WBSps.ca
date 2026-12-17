# M419 Cinema Processor

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M419 Cinema Processor** | STEREO SURROUND TO 5.1 … 7.2.4 | [#cinema](https://xtm.wbsps.ca/#cinema) | new module | [wbs-cinema](https://github.com/WardBeckSystems/M419-Cinema-Processor.WBSps.ca/tree/main/rust/src) |
| **M419 Cinema Processor Outputs** | LEVEL, DELAY AND MUTE OF EACH OUTPUT | [#cinema](https://xtm.wbsps.ca/#cinema) | new module | [wbs-cinema](https://github.com/WardBeckSystems/M419-Cinema-Processor.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A screening room's processor for the Ward-Beck XTM and the Ward-Beck Audio Tap, and the part of it a broadcaster
uses: the surround decoder that up-mixes archive matrixed stereo (Lt / Rt) to 5.1 … 7.2.4. Then a B-chain (EQ, delay,
level) on each of the thirteen outputs and pink noise to align the room.

From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.7
([XTM.WBSps.ca#144](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/144)). It stands in the XTM's
MONITORING ▸ CINEMA bucket. Its output meters on the face's own bars (one per output).

7.2.4 (2026-12-13, 2026|59): thirteen outputs, L R C LFE1 LFE2 Lss Rss Lrs Rrs Ltf Rtf Ltr Rtr. The flow
`wbs-cinema-out` always carries all thirteen, in the order L R C LFE1 Lss Rss Lrs Rrs Ltf Rtf Ltr Rtr LFE2: its
first 6 channels are a 5.1, its first 8 a 7.1, its first 12 a 7.1.4, so any 5.1 or 7.1 reader reads it right. The
FORMAT says which outputs play; the others are silent.

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M419 Cinema Processor" height="420">
<img src="docs/front-m419-l-r.png" alt="The front of the M419 Cinema Processor Outputs" height="420">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: CINEMA in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M419 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#cinema](https://xtm.wbsps.ca/#cinema). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

**M419 Cinema Processor**

1. PICK the source at INPUT.
2. PICK the loudspeakers of the room at FORMAT.
3. PUSH STEERED when the source is stereo.
4. PUSH THROUGH when the source is already surround.
5. TURN DELAY to make the surrounds late.
6. WATCH the lamps show where the sound is.

**M419 Cinema Processor Outputs**

1. TURN LEVEL to match the other loudspeakers.
2. TURN DELAY to make a near loudspeaker late.
3. PUSH MUTE to silence one output.
4. WATCH the bars move with the sound.
<!-- /made:use -->

- **An old stereo surround mix:** STEERED, and the FORMAT of the room. Speech goes to C, effects to the surrounds.
- **A mix that is already 5.1 or more:** THROUGH. The FORMAT folds it down, or shares it out, to the loudspeakers you have.
- **To align a room:** PINK NOISE on CYCLE goes round the loudspeakers. Set LEVEL until they are equally loud and DELAY
  until near and far arrive together. Then set the B-chain on the M419B.

With no INPUT the output carries silence, or the pink noise, and stays on the house clock. After a restart of the Tap
the pink noise is always off.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| INPUT | any MXL flow | 2 channels: Lt / Rt; 6 / 8 / 10 / 12 / 13: a 5.1 / 7.1 / 5.1.4 / 7.1.4 / 7.2.4 (THROUGH); 1: mono into C |
| MODE | PASSIVE · STEERED · THROUGH | PASSIVE: L = Lt, R = Rt, C = their sum, S = their difference; STEERED: what leaks is cancelled, each source in its own channel; THROUGH: a multichannel input passes, fitted to the FORMAT |
| FORMAT | 5.1 · 7.1 · 5.1.4 · 7.1.4 · 7.2.4 | the room's loudspeakers: which outputs play |
| SURROUND DELAY | 0 … 30 ms | Ls / Rs late (15 to start), so the front stays in front |
| PINK NOISE | OFF, L … RTR, CYCLE | on one output, or round the FORMAT's outputs (4 s each) |
| NOISE LEVEL | −60 … 0 dBFS RMS | the noise's level |
| B-CHAIN | 31 third-octave bands, ±12 dB | per output, on the [M419B B-Chain EQ](https://github.com/WardBeckSystems/M419B-B-Chain-EQ.WBSps.ca) beside it (crate `wbs-bchain`) |
| DELAY | 0 … 50 ms | per output: the room's alignment |
| LEVEL, MUTE | −40 … +12 dB | per output |

The four steering lamps (L R C S) show where the decoder hears the sound.

The face: the M419 (two units: INPUT, MODE and the steering lamps, FORMAT, SURROUND DELAY, the PINK NOISE ring and
its big LEVEL knob), then the outputs in pairs, one unit each (L R · C · LFE1 LFE2 · Lss Rss · Lrs Rrs · Ltf Rtf ·
Ltr Rtr: the pair's bars, each output's LEVEL, DELAY, noise lamp and MUTE; dim when the FORMAT lacks it). The second
bucket holds the three M419Bs (FRONT, SURROUND, HEIGHTS).

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M419 | in | the MXL flow that you pick | 13 | – |
| M419 | out | `wbs-cinema-out` | 13 | – |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `cinema/surround` is `GetCinemaSurround` and `SetCinemaSurround`; by OSC, the address `/cinema/surround`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/cinema`**

```json
{
  "input": { "flow": "", "label": "", "channels": 0, "dbfs": -120 },
  "output": {
    "flow": "wbs-cinema-out",
    "channels": 13,
    "names": ["L", "R", "… 11 more"],
    "dbfs": [-120, -120, "… 11 more"],
    "played": [true, true, "… 11 more"]
  },
  "mode": "steered",
  "format": "5.1",
  "formats": ["5.1", "7.1", "… 3 more"],
  "surround_ms": 15,
  "noise": "off",
  "noise_db": -20,
  "eq": {
    "L": [0, 0, "… 29 more"],
    "R": [0, 0, "… 29 more"],
    "C": [0, 0, "… 29 more"],
    "LFE1": [0, 0, "… 29 more"],
    "LSS": [0, 0, "… 29 more"],
    "RSS": [0, 0, "… 29 more"],
    "LRS": [0, 0, "… 29 more"],
    "RRS": [0, 0, "… 29 more"],
    "…": "5 more keys"
  },
  "level_db": [0, 0, "… 11 more"],
  "delay_ms": [0, 0, "… 11 more"],
  "mute": [false, false, "… 11 more"],
  "steer": [0, 0, 0, 0],
  "bands": [20, 25, "… 29 more"],
  "…": "1 more key"
}
```

**`POST /api/cinema`**. The answer is the new state, as `GET` gives it.

```jsonc
{"flow":"wbs-flow-ref-tone"}
{"mode":"steered"}
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
<details>
<summary><code>cinema</code>: 42 kinds of parameter</summary>

| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `cinema/input` | M419 · INPUT | text | – | – | – | get, set |
| `cinema/mode` | M419 · MODE | enum | passive, steered, through | – | – | get, set |
| `cinema/surround` | M419 · SURROUND DELAY | number | 0 … 30 | ms | 0.5 | get, set |
| `cinema/format` | M419 · FORMAT | enum | 5.1, 7.1, 5.1.4, 7.1.4, 7.2.4 | – | – | get, set |
| `cinema/noise` | M419 · PINK NOISE | enum | off, L, R, C, LFE1, LSS, RSS, LRS … (15) | – | – | get, set |
| `cinema/noise_level` | M419 · NOISE LEVEL | number | −60 … 0 | dBFS | 0.5 | get, set |
| `cinema/l/level` | M419 L · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/l/delay` | M419 L · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/l/mute` | M419 L · MUTE | bool | true, false | – | – | get, set |
| `cinema/r/level` | M419 R · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/r/delay` | M419 R · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/r/mute` | M419 R · MUTE | bool | true, false | – | – | get, set |
| `cinema/c/level` | M419 C · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/c/delay` | M419 C · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/c/mute` | M419 C · MUTE | bool | true, false | – | – | get, set |
| `cinema/lfe<n>/level`, n = 1, 2 | M419 LFE1 · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/lfe<n>/delay`, n = 1, 2 | M419 LFE1 · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/lfe<n>/mute`, n = 1, 2 | M419 LFE1 · MUTE | bool | true, false | – | – | get, set |
| `cinema/lss/level` | M419 LSS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/lss/delay` | M419 LSS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/lss/mute` | M419 LSS · MUTE | bool | true, false | – | – | get, set |
| `cinema/rss/level` | M419 RSS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rss/delay` | M419 RSS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rss/mute` | M419 RSS · MUTE | bool | true, false | – | – | get, set |
| `cinema/lrs/level` | M419 LRS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/lrs/delay` | M419 LRS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/lrs/mute` | M419 LRS · MUTE | bool | true, false | – | – | get, set |
| `cinema/rrs/level` | M419 RRS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rrs/delay` | M419 RRS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rrs/mute` | M419 RRS · MUTE | bool | true, false | – | – | get, set |
| `cinema/ltf/level` | M419 LTF · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/ltf/delay` | M419 LTF · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/ltf/mute` | M419 LTF · MUTE | bool | true, false | – | – | get, set |
| `cinema/rtf/level` | M419 RTF · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rtf/delay` | M419 RTF · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rtf/mute` | M419 RTF · MUTE | bool | true, false | – | – | get, set |
| `cinema/ltr/level` | M419 LTR · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/ltr/delay` | M419 LTR · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/ltr/mute` | M419 LTR · MUTE | bool | true, false | – | – | get, set |
| `cinema/rtr/level` | M419 RTR · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rtr/delay` | M419 RTR · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rtr/mute` | M419 RTR · MUTE | bool | true, false | – | – | get, set |

</details>

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-cinema`](https://github.com/WardBeckSystems/M419-Cinema-Processor.WBSps.ca/tree/main/rust/src)

<details>
<summary>33 public items</summary>

| Public item | What it does |
|---|---|
| `const N: usize = 13` (`decoder`) | The number of outputs. |
| `const CHANNELS: [&str; N] = ["L", "R", "C", "LFE1", "LSS", "RSS", "LRS" …` (`decoder`) | The thirteen outputs, in the order of the flow. |
| `const MAX_DELAY_MS: f64 = 30.0` (`decoder`) | The longest surround delay, ms. |
| `const MAX_OUT_DELAY_MS: f64 = 50.0` (`decoder`) | The longest output DELAY, ms. |
| `fn channel_of(k: &str) -> Option<usize>` (`decoder`) | Gives the output index of a name (any case; the 5.1 names LFE, LS, RS too). |
| `enum Format` (`decoder`) | The loudspeaker layouts. |
| `const ALL: [Format; 5] = [Format::F51, Format::F71, Format::F514, Format::F714 …` (`decoder`, `Format`) | All, smallest first. |
| `fn word(self) -> &'static str` (`decoder`, `Format`) | The word of the API. |
| `fn from_word(w: &str) -> Option<Format>` (`decoder`, `Format`) | Reads a word. |
| `fn rears(self) -> bool` (`decoder`, `Format`) | True when the layout has rear surrounds. |
| `fn heights(self) -> bool` (`decoder`, `Format`) | True when the layout has the four heights. |
| `fn lfe2(self) -> bool` (`decoder`, `Format`) | True when the layout has the second LFE. |
| `fn has(self, c: usize) -> bool` (`decoder`, `Format`) | True when output `c` plays in this layout. |
| `fn of_width(n: usize) -> Option<Format>` (`decoder`, `Format`) | The layout of a THROUGH input of `n` channels (6, 8, 10, 12, 13). |
| `fn fit(y: &mut [f64; N], from: Format, to: Format)` (`decoder`) | Fits `y` (laid out as `from`) to the layout `to`: the folds down, then the shares up. |
| `enum Mode` (`decoder`) | How the input becomes the room's layout. |
| `fn word(self) -> &'static str` (`decoder`, `Mode`) | The word of the API. |
| `fn from_word(w: &str) -> Option<Mode>` (`decoder`, `Mode`) | Reads a word. |
| `enum Noise` (`decoder`) | The pink noise: off, on one output, or stepping round the outputs the FORMAT plays (each NOISE_STEP_S). |
| `const NOISE_STEP_S: f64 = 4.0` (`decoder`) | How long the cycling noise stays on each output, s. |
| `struct Settings` (`decoder`) | The settings of the processor. |
| `struct Cinema` (`decoder`) | The processor: the settings, the filters, the surround line, the output lines and the steering state. |
| `fn new(s: Settings, rate: u32) -> Cinema` (`decoder`, `Cinema`) | Makes a processor with `s` at `rate`. |
| `fn apply(&mut self)` (`decoder`, `Cinema`) | Takes new settings into the B-chain. |
| `fn eq_db(&self, ch: usize, hz: f64) -> f64` (`decoder`, `Cinema`) | Gives the B-chain's response of output `ch` at `hz`, dB. |
| `fn process(&mut self, rate: u32, input: &[Vec<f64>], n: usize, out: &mut [Vec<f64>; N])` (`decoder`, `Cinema`) | Processes one block: `input` planar (2 channels: Lt Rt; 1: mono into C; 6 / 8 / 10 / 12 / 13: a 5.1 … 7.2.4 for THROUGH), `out` thirteen planar channels of `n` … |
| `fn plug()` | Registers the plugin, its signal path and its parameters, and starts the processor 3 s later (the MXL engine up). |
| `const OUT_FLOW: &str = "wbs-cinema-out"` | The output flow. |
| `const RATE: u32 = 48000` | The rate the processor runs at. |
| `fn status() -> Value` | Gives the body of GET /api/cinema. |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the devices: the input and the 13-channel output (the FORMAT's outputs play). |
| `fn post(d: &Map<String, Value>) -> Result<Value, String>` | POST /api/cinema: applies the change, saves and gives the status. |
| `fn start()` | Starts the processor once: restores cinema.json, starts the worker. |

</details>

### Face

| Export | File | What it is |
|---|---|---|
| `const CHANNELS` | [web/cinema.ts](web/cinema.ts) | The thirteen outputs, in the order of the flow (rust/src/decoder.rs CHANNELS): the first 6 a 5.1, the first 8 a 7.1, the first 12 a 7.1.4, LFE2 last. |
| `const N` | [web/cinema.ts](web/cinema.ts) | The number of outputs. |
| `const PAIRS` | [web/cinema.ts](web/cinema.ts) | The output modules, in the room's order, in pairs as the meters are (meters in pairs). |
| `const chIndex` | [web/cinema.ts](web/cinema.ts) | The index of output `n` in the flow. |
| `const FORMATS` | [web/cinema.ts](web/cinema.ts) | The room layouts (rust Format), smallest first. |
| `const plays` | [web/cinema.ts](web/cinema.ts) | True when layout `f` plays output `n`. |
| `const BANDS` | [web/cinema.ts](web/cinema.ts) | The B-chain's bands, gain range, the surround delay's top, the output delay's top. |
| `const CENTRES` | [web/cinema.ts](web/cinema.ts) | The third-octave centres (the Tap sends them too). |
| `const fresh` | [web/cinema.ts](web/cinema.ts) | Gives the bucket before the first reply. |
| `const cinema` | [web/cinema.ts](web/cinema.ts) | The one client of the CINEMA bucket. |
| `class CinemaView` | [web/index.ts](web/index.ts) | The CINEMA bucket view. |

`data-*` handles (the code looks for them): `data-cin-bar`, `data-cin-bars`, `data-cin-format`, `data-cin-in`, `data-cin-knob`, `data-cin-mode`, `data-cin-mute`, `data-cin-noise`, `data-ir-mod`, `data-step`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-meter-ch`, `data-rack-units`, `data-title`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-cinema` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/Cinema-Processor.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-cinema = { path = "../../Cinema-Processor.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-cinema
cargo run -p wbs-cinema --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-cinema` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a face**: the XTM mounts this repo as `Cinema-Processor.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/cinema-view.ts`):

  ```ts
  import { CinemaView, cinema, plays, BANDS, type RackPart } from '../../Cinema-Processor.WBSps.ca/web';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **In a Rust program:** `Cinema` in the crate `wbs-cinema` is the whole signal path with no Tap and no thread: `new`,
  change `s`, `apply`, then `process` block by block. See [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **In the Tap:** `plug()` registers the processor; it reads any MXL flow and writes `wbs-cinema-out`.
- **In a page:** `CinemaView` in [web/index.ts](web/index.ts) draws the bucket; other modules join it as a `RackPart`.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Cinema-Processor.WBSps.ca
```
<!-- /made:test -->

## Where the 7.2.4 goes: around the RX lines

The owner's decision of 2026-12-14 ([XTM.WBSps.ca#148](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/148)):
the 7.2.4 goes **around** the RX lines, not through a 13-channel AMS-81. An RX line's AMS-81 has 8 strips, so
channels 9 to 13 (the four heights and LFE2) would drop on it.

```
                                                     ┌────────────────────────────┐
                                                     │ RX 1 … 16 · AMS-81 (8 ch)  │  (not through)
                                                     └────────────────────────────┘
INPUT ──► M419 ──► wbs-cinema-out (13 ch) ──┐
                                            └──── around, under the RX lines ────► its own AES67 transmitter,
                                                                                    13 ch at 125 µs ──► DISTRIBUTION DA
```

- The Tap's receivers refuse it (`wbs-receivers` `AROUND_RX`): `POST /api/receiver {kind: "mxl", ref:
  "wbs-cinema-out"}` answers with the reason. The XTM's RX pickers do not list it (WebRouter `AROUND_RX`).
- It leaves whole on its own AES67 transmitter (`wbs-aes67` `on_demand`), which a DA of the DISTRIBUTION bucket can
  give eight more names; any reader of the MXL flow takes it too.
- The M419's own bars (one per output, in pairs) meter it.
- The SCHEMATIC's SIGNAL FLOW sheet draws it so: the M419, its wire around the RX LINES block, to the 7.2.4 OUT.

## How it works

`rust/src/decoder.rs`: the matrix Lt = L + 0.707 C + 0.707 S, Rt = R + 0.707 C − 0.707 S, decoded passively, then
steered from the envelopes of Lt, Rt, their sum and their difference (two dominances, four steering gains). Ls and Rs
from S (−3 dB each), delayed and low passed at 7 kHz, shared with equal power by the side's surround outputs of the
FORMAT (side, rear, top front, top rear); the LFE from the sum low passed at 120 Hz (4th order), on LFE2 too in 7.2.4.

THROUGH fits the input's layout to the FORMAT. Down: absent heights fold into the bed (top front into L / R, top rear
into the rears, or the sides without rears, each −3 dB); absent rears into the sides (−3 dB); an absent LFE2 into
LFE1 (−3 dB). Up: sides without rears are shared with the rears (−3 dB each); one LFE feeds both subwoofers; no
heights are made up from a bed. Then each output's B-chain (bells from Ward-Beck-Plugin-Core's filter-design, the
M402G's bands), DELAY, LEVEL and MUTE.

## Layout

- `rust/`: the Tap plugin, crate `wbs-cinema` (in the Audio Tap's workspace; its own process `cinema`):
  `GET` / `POST /api/cinema`, the output flow `wbs-cinema-out` (13 channels), the settings in `cinema.json`.
- `web/`: the face (index.ts, cinema.ts, cinema.css), for the XTM.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
