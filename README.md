# M419 Cinema Processor

A screening room's processor for the Ward-Beck XTM and the Ward-Beck Audio Tap, and the part of it a broadcaster
uses: the surround decoder that up-mixes archive matrixed stereo (Lt / Rt) to 5.1. Then a B-chain equaliser on each
of the six loudspeakers and pink noise to align the room.

From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.7
([XTM.WBSps.ca#144](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/144)). It stands in the XTM's
MONITORING ▸ CINEMA rack. Meter its output on an AMS-81 (5.1).

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| INPUT | any MXL flow | 2 channels: Lt / Rt; 6: a 5.1 (THROUGH); 1: mono into C |
| MODE | PASSIVE · STEERED · THROUGH | PASSIVE: L = Lt, R = Rt, C = their sum, S = their difference; STEERED: what leaks is cancelled, each source in its own channel; THROUGH: a 5.1 passes |
| SURROUND DELAY | 0 … 30 ms | Ls / Rs late (15 to start), so the front stays in front |
| PINK NOISE | OFF, L … RS, CYCLE | on one channel, or round the six (4 s each) |
| NOISE LEVEL | −60 … 0 dBFS RMS | the noise's level |
| B-CHAIN | 31 third-octave bands, ±12 dB | per channel |
| LEVEL, MUTE | −40 … +12 dB | per channel |

The four steering lamps (L R C S) show where the decoder hears the sound.

## How it works

`rust/src/decoder.rs`: the matrix Lt = L + 0.707 C + 0.707 S, Rt = R + 0.707 C − 0.707 S, decoded passively, then
steered from the envelopes of Lt, Rt, their sum and their difference (two dominances, four steering gains). Ls and Rs
from S (−3 dB each), delayed and low passed at 7 kHz; the LFE from the sum low passed at 120 Hz (4th order). Then the
B-chain (bells from Ward-Beck-Plugin-Core's filter-design, the M402G's bands), LEVEL and MUTE.

## Layout

- `rust/`: the Tap plugin, crate `wbs-cinema` (in the Audio Tap's workspace; its own process `cinema`):
  `GET` / `POST /api/cinema`, the output flow `wbs-cinema-out` (5.1), the settings in `cinema.json`.
- `web/`: the face (index.ts, cinema.ts, cinema.css), for the XTM.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
