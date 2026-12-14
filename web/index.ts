/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CINEMA rack (MONITORING → CINEMA): the M419 Cinema Processor (DSP Modules Audit 2026-12-13,
 * 2026|59, item 3.7; XTM.WBSps.ca#144; was CIN-1). A matrixed stereo pair decoded to 5.1, a B-chain per loudspeaker,
 * pink noise to align the room. The Tap processes (rust/, the 5.1 flow wbs-cinema-out: meter it on an AMS-81).
 *
 * The rack, ten units wide (racks of ten):
 * - M419 (two units): the INPUT (red screen, click for the list of flows), MODE (PASSIVE · STEERED · THROUGH, one
 *   lit), SURROUND DELAY (0 … 30 ms), the four steering lamps (L R C S: where the decoder hears the sound; lit = it
 *   steers there), PINK NOISE (OFF, one channel, or CYCLE round the six) and its LEVEL.
 * - B-CHAIN (two units): the channel keys (one lit: the channel the faders show), 31 third-octave faders (±12 dB),
 *   FLAT.
 * - L R C LFE LS RS (one unit each): the channel's level bar, LEVEL (Elma knob), MUTE (red, lit = muted), the noise
 *   lamp when the pink noise is on it.
 * - The model number M419 top right of each; the brand top left by theme. Without the Tap, the rack is dim.
 */

import { dotName } from '../../src/views/xtm/lib/dot-name';
import { openDotMenu, dotMenuOpenFrom, closeDotMenu, type DotChoice } from '../../src/views/xtm/lib/dot-select';
import { elmaKnobSvg } from '../../src/modules/insert-rack';
import { racks } from '../../src/audio/engine/racks';
import { cinema, CHANNELS, CENTRES, BANDS, EQ_DB, MAX_DELAY_MS } from './cinema';
import './cinema.css';

/** Escapes text for HTML. */
const esc = (v: unknown): string => String(v ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]!));
/** The model number top right (DSP audit, WBS styling: M419, free in the M41x range). */
const MODEL = 'M419';
/** The head of every module. */
const top = `<div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${MODEL}</span></div>`;
/** ' ir-idle' without the Tap: the controls do nothing and the rack is dim. */
const idle = (): string => (cinema.online ? '' : ' ir-idle');
/** A knob angle (−135° … +135°) of `v` in lo … hi. */
const rot = (v: number, lo: number, hi: number): number => ((Math.max(lo, Math.min(hi, v)) - lo) / (hi - lo)) * 270 - 135;
/** A band's centre as the silk shows it (20, 1K, 12K5). */
const hz = (f: number): string => (f >= 1000 ? `${f / 1000}`.replace('.', 'K').replace(/^(\d+)$/, '$1K') : `${f}`);
/**
 * An Elma knob over a range input, its cap by the kind of parameter, as on every new DSP face (user, 2026-12-13: "give
 * the parameters coloured knob caps"): time yellow (SURROUND DELAY), level white (NOISE LEVEL, each channel's LEVEL).
 */
const knob = (key: string, v: number, lo: number, hi: number, step: number, label: string, cap: 'yellow' | 'white'): string =>
  `<div class="cin-knob"><div class="wr-pan" style="--rot:${rot(v, lo, hi)}deg"><span class="wr-elma ir-knob">${elmaKnobSvg(cap)}</span>
    <input type="range" class="wr-mix-pan" data-cin-knob="${key}" min="${lo}" max="${hi}" step="${step}" value="${v}" aria-label="${label}" title="${label} (double-click: default)"${cinema.online ? '' : ' disabled'}></div>
    <span class="cin-lbl">${label}</span></div>`;
/** A key: lit when `on`. */
const key = (attr: string, label: string, on: boolean, title: string, red = false): string =>
  `<button type="button" class="wbs-key${red ? ' cin-red' : ''}${on ? ' active' : ''}" ${attr} aria-pressed="${on}" title="${esc(title)}">${label}</button>`;

/** The M419 module (two units). */
function mainHtml(): string {
  const m = cinema.m;
  const name = !cinema.online ? 'NO TAP' : m.input.flow ? (m.input.label || m.input.flow) : 'NO INPUT';
  const steer = ['L', 'R', 'C', 'S'].map((n, i) => `<span class="cin-steer${(m.steer[i] ?? 0) > 0.5 ? ' lit' : ''}" title="steering ${n}: ${Math.round((m.steer[i] ?? 0) * 100)} %">${n}</span>`).join('');
  const noises = ['off', ...CHANNELS, 'cycle'].map((n) => key(`data-cin-noise="${n}"`, n.toUpperCase(), m.noise.toLowerCase() === n.toLowerCase(), n === 'off' ? 'PINK NOISE off' : n === 'cycle' ? `PINK NOISE round the six, 4 s each` : `PINK NOISE on ${n} alone`)).join('');
  return `<section class="wbs-mod cin-mod cin-main${idle()}" data-rack-units="2" style="--rack-units:2" aria-label="M419 Cinema Processor">${top}
    <div class="wbs-mod-grp" data-title="INPUT"><span class="cin-screen" data-cin-in role="button" tabindex="0" title="${esc(m.input.flow ? `${m.input.flow}, ${m.input.channels} ch: click to pick` : 'click to pick a flow (Lt / Rt, or a 5.1 for THROUGH)')}">${dotName(name, 16, '', m.input.flow ? 'green' : 'red')}</span><i class="cin-bar" data-cin-bar="in"><i></i></i></div>
    <div class="wbs-mod-grp" data-title="MODE"><div class="cin-keys">${(['passive', 'steered', 'through'] as const).map((w) => key(`data-cin-mode="${w}"`, w.toUpperCase(), m.mode === w, w === 'passive' ? 'PASSIVE: L = Lt, R = Rt, C = their sum, S = their difference' : w === 'steered' ? 'STEERED: what leaks is cancelled, each source in its own channel' : 'THROUGH: a 5.1 input passes (B-chain and levels only)')).join('')}</div>
      <div class="cin-steers" aria-label="where the decoder steers">${steer}</div></div>
    <div class="wbs-mod-grp" data-title="SURROUND DELAY"><div class="cin-row">${dotName(`${m.surround_ms.toFixed(1)} MS`, 8)}${knob('surround_ms', m.surround_ms, 0, MAX_DELAY_MS, 0.5, 'DELAY', 'yellow')}</div></div>
    <div class="wbs-mod-grp" data-title="PINK NOISE"><div class="cin-keys cin-noise">${noises}</div>
      <div class="cin-row">${dotName(`${m.noise_db.toFixed(1)} DBFS`, 10)}${knob('noise_db', m.noise_db, -60, 0, 0.5, 'LEVEL', 'white')}</div></div>
    ${m.error ? `<div class="cin-error" title="${esc(m.error)}">${dotName(m.error.toUpperCase(), 16, '', 'red')}</div>` : ''}
    <div class="wbs-mod-does">CINEMA PROCESSOR</div></section>`;
}

/** The B-CHAIN module (two units): the channel keys and the selected channel's 31 faders. */
function bchainHtml(sel: number): string {
  const g = cinema.m.eq[CHANNELS[sel]!] ?? Array(BANDS).fill(0);
  const faders = CENTRES.map((f, b) => `<label class="cin-band" title="${esc(`${CHANNELS[sel]} ${f} Hz: ${(g[b] ?? 0).toFixed(1)} dB`)}">
      <input type="range" class="cin-fader" data-cin-band="${b + 1}" min="${-EQ_DB}" max="${EQ_DB}" step="0.5" value="${g[b] ?? 0}" aria-label="${CHANNELS[sel]} ${f} Hz"${cinema.online ? '' : ' disabled'}>
      <span class="cin-silk">${hz(f)}</span></label>`).join('');
  return `<section class="wbs-mod cin-mod cin-eq${idle()}" data-rack-units="2" style="--rack-units:2" aria-label="M419 B-chain">${top}
    <div class="cin-keys">${CHANNELS.map((c, i) => key(`data-cin-sel="${i}"`, c, i === sel, `the faders show ${c}'s B-chain`)).join('')}${key('data-cin-flat', 'FLAT', false, `FLAT: ${CHANNELS[sel]}'s 31 bands to 0 dB`)}</div>
    <div class="cin-faders">${faders}</div>
    <div class="wbs-mod-does">B-CHAIN ${CHANNELS[sel]}</div></section>`;
}

/** One channel module: bar, LEVEL, MUTE, the noise lamp. */
function chanHtml(c: number): string {
  const m = cinema.m, n = CHANNELS[c]!;
  const noisy = m.noise.toUpperCase() === n;
  return `<section class="wbs-mod cin-mod cin-ch${idle()}" aria-label="M419 ${n}">${top}
    ${dotName(n, 4, '', m.mute[c] ? 'red' : 'green')}
    <i class="cin-bar cin-vbar" data-cin-bar="o${c}"><i></i></i>
    ${knob(`level_${c}`, m.level_db[c] ?? 0, -40, 12, 0.5, 'LEVEL', 'white')}
    ${dotName(`${(m.level_db[c] ?? 0).toFixed(1)}`, 5)}
    <span class="cin-lamp${noisy ? ' lit' : ''}" title="PINK NOISE ${noisy ? 'on' : 'off'}">NOISE</span>
    ${key(`data-cin-mute="${c}"`, 'MUTE', !!m.mute[c], `MUTE ${n} (lit: muted)`, true)}
    <div class="wbs-mod-does">${n}</div></section>`;
}

/** The CINEMA rack view. Why: the XTM mounts one view for each rack. */
export class CinemaView {
  /** The channel the B-chain faders show. */
  private sel = 2;
  private held = false;
  private last = new Map<string, number>();

  constructor(private el: HTMLElement) {}

  /** Connects the view to the state and sets the handlers. */
  build(): this {
    cinema.onChange(() => this.render());
    cinema.onLevels(() => this.levels());
    cinema.watch(this.el);
    racks.watch(this.el); // the input list needs the MXL flows
    this.render();
    this.el.addEventListener('click', (e) => this.click(e));
    this.el.addEventListener('keydown', (e) => { if ((e.key === 'Enter' || e.key === ' ') && (e.target as HTMLElement).matches('[role="button"]')) this.click(e); });
    this.el.addEventListener('input', (e) => this.slide(e.target as HTMLElement, false));
    this.el.addEventListener('change', (e) => this.slide(e.target as HTMLElement, true));
    this.el.addEventListener('dblclick', (e) => {
      const r = (e.target as HTMLElement).closest<HTMLInputElement>('input[data-cin-knob], input[data-cin-band]');
      if (!r) return;
      r.value = r.dataset.cinKnob === 'surround_ms' ? '15' : r.dataset.cinKnob === 'noise_db' ? '-20' : '0';
      this.slide(r, true);
    });
    this.el.addEventListener('pointerdown', (e) => { if ((e.target as HTMLElement).closest('input[type=range]')) this.held = true; });
    for (const ev of ['pointerup', 'pointercancel'] as const) window.addEventListener(ev, () => { if (this.held) { this.held = false; this.render(); } });
    return this;
  }

  /** Draws the rack again, except while a control is held or a list is open. */
  private render(): void {
    if (this.held || document.querySelector('.dm-menu, .dm-kbd')) return;
    this.el.innerHTML = `<div class="wbs-bay ir-bay cin-bay">${mainHtml()}${bchainHtml(this.sel)}${CHANNELS.map((_, c) => chanHtml(c)).join('')}</div>`;
    this.levels();
  }

  /** Moves the level bars (−60 … 0 dBFS). */
  private levels(): void {
    const put = (k: string, db: number) => this.el.querySelector<HTMLElement>(`[data-cin-bar="${k}"]`)?.style.setProperty('--lvl', (cinema.online ? Math.max(0, Math.min(1, (db + 60) / 60)) : 0).toFixed(3));
    put('in', cinema.m.input.flow ? cinema.m.input.dbfs : -120);
    cinema.m.output.dbfs.forEach((d, c) => put(`o${c}`, d));
    this.el.querySelectorAll<HTMLElement>('.cin-steer').forEach((s, i) => s.classList.toggle('lit', (cinema.m.steer[i] ?? 0) > 0.5));
  }

  /** A knob or fader moved: turns it at once and sends about 15 times a second (always on release). */
  private slide(t: HTMLElement, done: boolean): void {
    const r = t.closest<HTMLInputElement>('input[data-cin-knob], input[data-cin-band]');
    if (!r) return;
    const v = +r.value, k = r.dataset.cinKnob ?? `band${r.dataset.cinBand}`;
    if (r.dataset.cinKnob) {
      const [lo, hi] = [+r.min, +r.max];
      r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${rot(v, lo, hi)}deg`);
    }
    const now = performance.now();
    if (!done && now - (this.last.get(k) ?? 0) < 66) return;
    this.last.set(k, now);
    if (r.dataset.cinBand) {
      const ch = CHANNELS[this.sel]!;
      (cinema.m.eq[ch] ??= Array(BANDS).fill(0))[+r.dataset.cinBand - 1] = v;
      cinema.set({ eq: { [ch]: { [r.dataset.cinBand]: v } } });
    } else if (k.startsWith('level_')) {
      const c = +k.slice(6);
      cinema.m.level_db[c] = v;
      cinema.set({ level_db: { [CHANNELS[c]!]: v } });
    } else {
      (cinema.m as unknown as Record<string, number>)[k] = v;
      cinema.set({ [k]: v });
    }
    if (done) this.render();
  }

  /** Handles a click (or Enter / Space). */
  private click(e: Event): void {
    if (!cinema.online) return;
    const t = e.target as HTMLElement;
    const at = (s: string) => t.closest<HTMLElement>(s);
    const mode = at('[data-cin-mode]');
    if (mode) { cinema.m.mode = mode.dataset.cinMode as 'steered'; cinema.set({ mode: cinema.m.mode }); this.render(); return; }
    const nz = at('[data-cin-noise]');
    if (nz) { cinema.m.noise = nz.dataset.cinNoise!; cinema.set({ noise: cinema.m.noise }); this.render(); return; }
    const sel = at('[data-cin-sel]');
    if (sel) { this.sel = +sel.dataset.cinSel!; this.render(); return; }
    if (at('[data-cin-flat]')) { cinema.m.eq[CHANNELS[this.sel]!] = Array(BANDS).fill(0); cinema.set({ flat: CHANNELS[this.sel] }); this.render(); return; }
    const mu = at('[data-cin-mute]');
    if (mu) { const c = +mu.dataset.cinMute!; cinema.m.mute[c] = !cinema.m.mute[c]; cinema.set({ mute: { [CHANNELS[c]!]: cinema.m.mute[c] } }); this.render(); return; }
    const inp = at('[data-cin-in]');
    if (inp) {
      e.preventDefault();
      if (dotMenuOpenFrom(inp)) { closeDotMenu(); return; }
      // no output of the processor in its own list: that would be a loop
      const choices: DotChoice[] = [{ value: '', label: 'NONE' }, ...racks.flows
        .filter((f) => f.id !== 'wbs-cinema-out' && f.rate === 48000)
        .map((f) => ({ value: f.id, label: `${f.label || f.id} (${f.channels})`, title: f.id }))];
      openDotMenu(inp, choices, cinema.m.input.flow, (v) => cinema.set({ flow: v }), undefined, 'M419 input');
    }
  }
}
