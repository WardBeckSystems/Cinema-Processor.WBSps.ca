/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The state of the CINEMA rack in the XTM: a copy of GET /api/cinema, and the POSTs that change it.
 *
 * Why a separate file: the face (index.ts) draws the rack; this file talks to the Tap, which decodes and equalises
 * (this repo's rust/, the output wbs-cinema-out).
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';

/** The Tap's address. Why: the Tap serves /api/cinema on this machine. */
const DAEMON = tapBase();

/**
 * The thirteen outputs, in the order of the flow (rust/src/decoder.rs CHANNELS): the first 6 a 5.1, the first 8 a
 * 7.1, the first 12 a 7.1.4, LFE2 last. Why: the meters and the API index by it.
 */
export const CHANNELS = ['L', 'R', 'C', 'LFE1', 'LSS', 'RSS', 'LRS', 'RRS', 'LTF', 'RTF', 'LTR', 'RTR', 'LFE2'] as const;
/** The number of outputs. */
export const N = CHANNELS.length;
/**
 * The output modules, in the room's order (user, 2026-12-13: "L R C LFE1 LFE2 Lss Rss Lrs Rrs Ltf Rtf Ltr Rtr"), in
 * pairs as the meters are (meters in pairs). Why: the face draws one module for each.
 */
export const PAIRS: readonly (readonly string[])[] = [['L', 'R'], ['C'], ['LFE1', 'LFE2'], ['LSS', 'RSS'], ['LRS', 'RRS'], ['LTF', 'RTF'], ['LTR', 'RTR']];
/** The index of output `n` in the flow. */
export const chIndex = (n: string): number => (CHANNELS as readonly string[]).indexOf(n);
/** The room layouts (rust Format), smallest first. */
export const FORMATS = ['5.1', '7.1', '5.1.4', '7.1.4', '7.2.4'] as const;
export type Format = (typeof FORMATS)[number];
/** True when layout `f` plays output `n`. Why: the face dims the others (rust Format::has). */
export const plays = (f: string, n: string): boolean =>
  n === 'LFE2' ? f === '7.2.4' : n === 'LRS' || n === 'RRS' ? ['7.1', '7.1.4', '7.2.4'].includes(f) : /^.T[FR]$/.test(n) ? f.includes('.4') : true;
/** The B-chain's bands, gain range, the surround delay's top, the output delay's top. Why: the same as the Tap's. */
export const BANDS = 31, EQ_DB = 12, MAX_DELAY_MS = 30, MAX_OUT_DELAY_MS = 50;
/** The third-octave centres (the Tap sends them too). */
export const CENTRES = [20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000, 10000, 12500, 16000, 20000];

/** GET /api/cinema. */
export interface CinemaState {
  input: { flow: string; label: string; channels: number; dbfs: number };
  output: { flow: string; channels: number; dbfs: number[] };
  mode: 'passive' | 'steered' | 'through';
  format: Format;
  surround_ms: number;
  noise: string;
  noise_db: number;
  eq: Record<string, number[]>;
  level_db: number[];
  delay_ms: number[];
  mute: boolean[];
  steer: number[];
  error: string;
}

/** Gives the rack before the first reply. Why: the face draws before the Tap answers. */
export const fresh = (): CinemaState => ({
  input: { flow: '', label: '', channels: 0, dbfs: -120 },
  output: { flow: 'wbs-cinema-out', channels: N, dbfs: Array(N).fill(-120) },
  mode: 'steered', format: '5.1', surround_ms: 15, noise: 'off', noise_db: -20,
  eq: Object.fromEntries(CHANNELS.map((c) => [c, Array(BANDS).fill(0)])),
  level_db: Array(N).fill(0), delay_ms: Array(N).fill(0), mute: Array(N).fill(false), steer: [0, 0, 0, 0], error: '',
});

/** The state, its poll and its changes. Why: one client for the rack. */
class CinemaClient {
  m: CinemaState = fresh();
  online = false;
  private shape = '';
  private shapeCbs = new Set<() => void>();
  private levelCbs = new Set<() => void>();
  private timer = new ShownTimer(100, () => void this.poll());
  private busy = false;

  /** Calls `cb` when anything but the meters changed. */
  onChange(cb: () => void): void { this.shapeCbs.add(cb); }
  /** Calls `cb` after every poll. */
  onLevels(cb: () => void): void { this.levelCbs.add(cb); }
  /** Polls only while `el` shows ("lazy off screen"). */
  watch(el: Element): void { this.timer.watch(el); }

  /** Gets GET /api/cinema. */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const d = (await (await fetch(`${DAEMON}/api/cinema`, { cache: 'no-store' })).json()) as Partial<CinemaState>;
      this.m = { ...fresh(), ...d } as CinemaState;
      this.online = true;
    } catch {
      if (this.online || !this.shape) { this.online = false; this.m = fresh(); this.shape = 'off'; this.shapeCbs.forEach((cb) => cb()); }
      return;
    } finally {
      this.busy = false;
    }
    const { input, output, steer, ...rest } = this.m;
    const shape = JSON.stringify([input.flow, input.label, input.channels, rest]);
    void output; void steer;
    if (shape !== this.shape) { this.shape = shape; this.shapeCbs.forEach((cb) => cb()); }
    this.levelCbs.forEach((cb) => cb());
  }

  /** Sends a change. Why: every control of the face. */
  set(body: Record<string, unknown>): void {
    if (!this.online) return;
    void fetch(`${DAEMON}/api/cinema`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }).catch(() => {});
  }
}

/** The one client of the CINEMA rack. */
export const cinema = new CinemaClient();
