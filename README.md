# M419 Cinema Processor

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

## How to use

- **An old stereo surround mix:** STEERED, and the FORMAT of the room. Speech goes to C, effects to the surrounds.
- **A mix that is already 5.1 or more:** THROUGH. The FORMAT folds it down, or shares it out, to the loudspeakers you have.
- **To align a room:** PINK NOISE on CYCLE goes round the loudspeakers. Set LEVEL until they are equally loud and DELAY
  until near and far arrive together. Then set the B-chain on the M419B.

With no INPUT the output carries silence, or the pink noise, and stays on the house clock. After a restart of the Tap
the pink noise is always off.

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

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| INPUT | any MXL flow | 2 channels: Lt / Rt; 6 / 8 / 10 / 12 / 13: a 5.1 / 7.1 / 5.1.4 / 7.1.4 / 7.2.4 (THROUGH); 1: mono into C |
| MODE | PASSIVE · STEERED · THROUGH | PASSIVE: L = Lt, R = Rt, C = their sum, S = their difference; STEERED: what leaks is cancelled, each source in its own channel; THROUGH: a multichannel input passes, fitted to the FORMAT |
| FORMAT | 5.1 · 7.1 · 5.1.4 · 7.1.4 · 7.2.4 | the room's loudspeakers: which outputs play |
| SURROUND DELAY | 0 … 30 ms | Ls / Rs late (15 to start), so the front stays in front |
| PINK NOISE | OFF, L … RTR, CYCLE | on one output, or round the FORMAT's outputs (4 s each) |
| NOISE LEVEL | −60 … 0 dBFS RMS | the noise's level |
| B-CHAIN | 31 third-octave bands, ±12 dB | per output, on the [M419B B-Chain EQ](https://github.com/WardBeckSystems/B-Chain-EQ.WBSps.ca) beside it (crate `wbs-bchain`) |
| DELAY | 0 … 50 ms | per output: the room's alignment |
| LEVEL, MUTE | −40 … +12 dB | per output |

The four steering lamps (L R C S) show where the decoder hears the sound.

The face: the M419 (two units: INPUT, MODE and the steering lamps, FORMAT, SURROUND DELAY, the PINK NOISE ring and
its big LEVEL knob), then the outputs in pairs, one unit each (L R · C · LFE1 LFE2 · Lss Rss · Lrs Rrs · Ltf Rtf ·
Ltr Rtr: the pair's bars, each output's LEVEL, DELAY, noise lamp and MUTE; dim when the FORMAT lacks it). The second
bucket holds the three M419Bs (FRONT, SURROUND, HEIGHTS).

## Reuse it

- **In a Rust program:** `Cinema` in the crate `wbs-cinema` is the whole signal path with no Tap and no thread: `new`,
  change `s`, `apply`, then `process` block by block. See [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **In the Tap:** `plug()` registers the processor; it reads any MXL flow and writes `wbs-cinema-out`.
- **In a page:** `CinemaView` in [web/index.ts](web/index.ts) draws the bucket; other modules join it as a `RackPart`.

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
