# Test: M419 Cinema Processor

## Automated

`cargo test -p wbs-cinema` in the Audio Tap (where this repo is `modules/Cinema-Processor.WBSps.ca`). Known answers:

- **a_matrixed_test_signal_decodes_to_its_channel_with_15_db_separation**: the done-when of XTM.WBSps.ca#144. Four
  tones, each matrixed alone into L, R, C or S, decode STEERED into their own channel, every other channel more
  than 15 dB down; with a noise bed under the centre voice C still leads L and R by at least 15 dB. PASSIVE: C leaks
  3 dB down into L and R.
- **levels_lfe_surround_delay_and_through**: the LFE is the sum below 120 Hz; the surround delay (15 ms) peaks at
  720 samples; THROUGH passes a 5.1.
- **formats_fold_down_and_share_up**: 7.2.4 into 5.1 folds the heights, rears and LFE2 at −3 dB; 5.1.4 into 7.1 folds
  the top rear into the side, then shares the side with the rear; 5.1 into 7.2.4 feeds both LFEs, no heights; each
  width (6 8 10 12 13) is its layout.
- **a_decoded_surround_fills_7_2_4_with_equal_power**: S decoded into 7.2.4 reads 6 dB under 5.1's Ls on each of the
  eight surround outputs (the same power); LFE1 = LFE2; in 5.1 the outputs it lacks are silent.
- **each_output_has_its_delay**: Ltf at 10 ms leaves 480 samples after L.
- **b_chain_noise_and_mute**: a +6 dB band at 1 kHz reads +6 dB; the pink noise on RS reads −20 ± 1 dBFS RMS there
  and nowhere else; MUTE.
- **without_an_input_no_part_of_a_sample_is_lost**: with no input the worker's wall clock gives 60 s of samples in 60 s,
  never one whole sample late (else the output flow slips 50 ms behind the clock and counts an underrun).
- **a_stop_gives_one_longest_block**: a worker that stood still for 3 s gives one block of 4800 samples.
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
3. FORMAT: pick the room's (5.1 … 7.2.4); the outputs it lacks go dim. PINK NOISE CYCLE: the noise walks round
   the outputs it plays; on the face's bars each reads the same. Set each output's LEVEL and DELAY.
4. B-CHAIN (the M419B, the second bucket): pick an output key, pull a band; FLAT puts it back.
5. MUTE a channel: its name turns red, its bar falls.
