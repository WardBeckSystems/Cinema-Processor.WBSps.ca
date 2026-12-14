# Test: M419 Cinema Processor

## Automated

`cargo test -p wbs-cinema` in the Audio Tap (where this repo is `modules/Cinema-Processor.WBSps.ca`). Known answers:

- **a_matrixed_test_signal_decodes_to_its_channel_with_15_db_separation**: the done-when of XTM.WBSps.ca#144. Four
  tones, each matrixed alone into L, R, C or S, decode STEERED into their own channel, every other channel more
  than 15 dB down; with a noise bed under the centre voice C still leads L and R by at least 15 dB. PASSIVE: C leaks
  3 dB down into L and R.
- **levels_lfe_surround_delay_and_through**: the LFE is the sum below 120 Hz; the surround delay (15 ms) peaks at
  720 samples; THROUGH passes a 5.1.
- **b_chain_noise_and_mute**: a +6 dB band at 1 kHz reads +6 dB; the pink noise on RS reads −20 ± 1 dBFS RMS there
  and nowhere else; MUTE.
- **the_api_sets_mode_noise_eq_levels**, **bad_posts_change_nothing**, **status_and_devices**: the API.
- **every_parameter_reads_a_value_and_its_body_parses**: the registry parameters.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Cinema-Processor.WBSps.ca
```

## By hand

Start the Audio Tap and open the XTM, MONITORING ▸ CINEMA.

1. INPUT: an archive stereo surround programme. STEERED: dialogue in C, effects in Ls / Rs; the steering lamps follow.
2. PASSIVE: the image wider and softer.
3. PINK NOISE CYCLE: the noise walks round the six; on an AMS-81 each reads the same. Set each channel's LEVEL.
4. B-CHAIN: pick a channel key, pull a band; FLAT puts it back.
5. MUTE a channel: its name turns red, its bar falls.
