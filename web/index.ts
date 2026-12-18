/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CINEMA rack (MONITORING → CINEMA): the M419 Cinema Processor (DSP Modules Audit 2026-12-13,
 * 2026|59, item 3.7; XTM.WBSps.ca#144; was CIN-1). A matrixed stereo pair (or a multichannel input) to a room of
 * 5.1 … 7.2.4 (user, 2026-12-13: "add the 4 height channels ... make it fully 7.2.4 capable"), per output a DELAY and a
 * LEVEL, pink noise to align the room. The Tap processes (rust/, the 13-channel flow wbs-cinema-out).
 *
 * The first rack:
 * - M419 (two units): the INPUT (red screen, click for the list of flows), MODE (PASSIVE · STEERED · THROUGH, one
 *   lit) and the four steering lamps (L R C S: where the decoder hears the sound; lit = it steers there), FORMAT
 *   (5.1 · 7.1 · 5.1.4 · 7.1.4 · 7.2.4, one lit), SURROUND DELAY (0 … 30 ms), PINK NOISE (a ring: OFF, one output,
 *   or CYCLE round the room's outputs) and its LEVEL on the big knob (the DR knob's barrel, user 2026-12-13).
 * - The outputs in pairs, one unit each (L R · C · LFE1 LFE2 · Lss Rss · Lrs Rrs · Ltf Rtf · Ltr Rtr): the pair's
 *   micro POD-22 bars (meters in pairs), and for each output its name, TRIM (white cap), DELAY (yellow cap, 0 … 50
 *   ms), the noise lamp and MUTE (red, lit = muted). An output the FORMAT does not play is dim.
 * The B-chain is the M419B B-Chain EQ, its own module (B-Chain-EQ.WBSps.ca): the shell's CINEMA rack
 * (src/views/cinema-view.ts) adds it to this view as a RackPart, the second rack.
 * - The model number M419 top right of each; the brand top left by theme. Without the Tap, the rack is dim.
 */

import { dotName } from '../../src/views/xtm/lib/dot-name';
import { openDotMenu, dotMenuOpenFrom, closeDotMenu, type DotChoice } from '../../src/views/xtm/lib/dot-select';
import { stepHtml, paintStep, stepScreenClick, type StepOpt } from '../../src/views/xtm/lib/dot-step';
import { elmaKnobSvg, panelHtml, installKnobDefs, toT, fromT, type Panel, type PanelKnob } from '../../src/modules/insert-rack';
import { knobDragT, wheelT } from '../../src/modules/knob-drag';
import { Pod22Rack8 } from '../../src/meters/pod22';
import { racks } from '../../src/audio/engine/racks';
import { cinema, CHANNELS, PAIRS, FORMATS, chIndex, plays, MAX_DELAY_MS, MAX_OUT_DELAY_MS } from './cinema';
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
/**
 * An Elma knob over a range input, its cap by the kind of parameter, as on every new DSP face (user, 2026-12-13: "give
 * the parameters coloured knob caps"): time yellow (SURROUND DELAY, each output's DELAY), level white (each output's TRIM).
 */
/**
 * The silkscreen scale round a knob (user, 2026-12-18: "they should have lines", "on the silk screen"): 11 lines over its
 * 270° turn, and a long one at 0 dB (unity) when the range holds it. One path; the ring is drawn once, it never moves.
 */
const silk = (lo: number, hi: number): string => {
  const at = (deg: number, r: number) => { const b = (deg * Math.PI) / 180; return `${(r * Math.sin(b)).toFixed(2)} ${(-r * Math.cos(b)).toFixed(2)}`; };
  let d = '';
  for (let i = 0; i <= 10; i++) { const a = -135 + 27 * i; d += `M${at(a, 18)}L${at(a, 20.5)}`; }
  if (lo < 0 && hi > 0) { const a = rot(0, lo, hi); d += `M${at(a, 17)}L${at(a, 22)}`; }
  return `<svg class="cin-silk-ring" viewBox="-23 -23 46 46" aria-hidden="true"><path d="${d}"/></svg>`;
};
const knob = (key: string, v: number, lo: number, hi: number, step: number, label: string, cap: 'yellow' | 'white'): string =>
  `<div class="cin-knob"><div class="cin-dial">${silk(lo, hi)}<div class="wr-pan" style="--rot:${rot(v, lo, hi)}deg"><span class="wr-elma ir-knob">${elmaKnobSvg(cap)}</span>
    <input type="range" class="wr-mix-pan" data-cin-knob="${key}" min="${lo}" max="${hi}" step="${step}" value="${v}" aria-label="${label}" title="${label} (double-click: default)"${cinema.online ? '' : ' disabled'}></div></div>
    <span class="cin-lbl">${label}</span></div>`;
/** A key: lit when `on`. */
const key = (attr: string, label: string, on: boolean, title: string, red = false): string =>
  `<button type="button" class="wbs-key${red ? ' cin-red' : ''}${on ? ' active' : ''}" ${attr} aria-pressed="${on}" title="${esc(title)}">${label}</button>`;

/**
 * The NOISE LEVEL knob: the big barrel knob of the DR (insert-face.ts `barrel`, the same art and size as the M428's
 * SHIFT, drawn by panelHtml), white cap: a level (user, 2026-12-13: "the pink-noise LEVEL knob should be the same big
 * knob as the DR"). Why: the panel draws it, the drag law (knob-drag.ts) turns it by the same range.
 */
const NOISE_KNOB: PanelKnob = {
  kind: 'knob', key: 'noise_db', label: 'NOISE LEVEL', at: [17, 20], d: 18, barrel: true, cap: 'white', min: -60, max: 0, step: 0.5, unit: 'dBFS',
  ticks: 7, scale: [[-60, '-60'], [-40, '-40'], [-20, '-20'], [0, '0']], fmt: (v: number) => `${v.toFixed(1)} dBFS`,
};
/** The panel of the big knob, its LEVEL silk under it. */
const NOISE_PANEL: Panel = { w: 34, top: 38, bottom: 0, items: [NOISE_KNOB, { kind: 'text', at: [17, 2.5], s: 'LEVEL', size: 2.6 }] };
/** The id of the M419's panel parts (data-ir-mod). */
const MOD_ID = 'M419';

/** The states of the PINK NOISE ring: OFF, each output the FORMAT plays (the room's order), CYCLE. Why: a ring, not 15 keys (setting rings). */
const noiseOpts = (): StepOpt[] => [
  ['off', 'OFF', 'PINK NOISE off', ['OFF', 'NOISE']],
  ...PAIRS.flat().filter((n) => plays(cinema.m.format, n)).map((n): StepOpt => [n, n, `PINK NOISE on ${n} alone`, [n, 'ALONE']]),
  ['cycle', 'CYCLE', `PINK NOISE round the ${cinema.m.format} room's outputs, 4 s each`, ['CYCLE', 'ROUND']],
];

/** The M419 module (two units). */
function mainHtml(): string {
  const m = cinema.m;
  const name = !cinema.online ? 'NO TAP' : m.input.flow ? (m.input.label || m.input.flow) : 'NO INPUT';
  const steer = ['L', 'R', 'C', 'S'].map((n, i) => `<span class="cin-steer${(m.steer[i] ?? 0) > 0.5 ? ' lit' : ''}" title="steering ${n}: ${Math.round((m.steer[i] ?? 0) * 100)} %">${n}</span>`).join('');
  return `<section class="wbs-mod cin-mod cin-main${idle()}" data-rack-units="2" style="--rack-units:2" aria-label="M419 Cinema Processor">${top}
    <div class="wbs-mod-grp" data-title="INPUT"><span class="cin-screen" data-cin-in role="button" tabindex="0" title="${esc(m.input.flow ? `${m.input.flow}, ${m.input.channels} ch: click to pick` : 'click to pick a flow (Lt / Rt, or 6 … 13 channels for THROUGH)')}">${dotName(name, 16, '', m.input.flow ? 'green' : 'red')}</span><i class="cin-bar" data-cin-bar="in"><i></i></i></div>
    <div class="wbs-mod-grp" data-title="MODE"><div class="cin-keys">${(['passive', 'steered', 'through'] as const).map((w) => key(`data-cin-mode="${w}"`, w.toUpperCase(), m.mode === w, w === 'passive' ? 'PASSIVE: L = Lt, R = Rt, C = their sum, S = their difference' : w === 'steered' ? 'STEERED: what leaks is cancelled, each source in its own channel' : 'THROUGH: a 5.1 … 7.2.4 input passes, fitted to the FORMAT (B-chain, delays and levels only)')).join('')}</div>
      <div class="cin-steers" aria-label="where the decoder steers">${steer}</div></div>
    <div class="wbs-mod-grp" data-title="FORMAT"><div class="cin-keys cin-fmt">${FORMATS.map((f) => key(`data-cin-format="${f}"`, f, m.format === f, `FORMAT ${f}: the room's loudspeakers (the outputs it lacks are silent; heights fold down, rears into the sides)`)).join('')}</div></div>
    <div class="wbs-mod-grp" data-title="SURROUND DELAY"><div class="cin-row">${dotName(`${m.surround_ms.toFixed(1)} MS`, 8)}${knob('surround_ms', m.surround_ms, 0, MAX_DELAY_MS, 0.5, 'DELAY', 'yellow')}</div></div>
    <div class="cin-noise-row">${stepHtml('PINK NOISE', 'noise')}<div class="cin-big" title="NOISE LEVEL ${m.noise_db.toFixed(1)} dBFS (drag up / down; double-click: −20)">${panelHtml({ id: MOD_ID }, NOISE_PANEL, { noise_db: m.noise_db })}</div></div>
    ${m.error ? `<div class="cin-error" title="${esc(m.error)}">${dotName(m.error.toUpperCase(), 16, '', 'red')}</div>` : ''}
    <div class="wbs-mod-does">CINEMA PROCESSOR</div></section>`;
}

/** One output's column in its pair module: name, TRIM (user, 2026-12-18: "the levels here should be called Trims"), DELAY, the noise lamp, MUTE. */
function outHtml(n: string): string {
  const m = cinema.m, c = chIndex(n);
  const noisy = m.noise.toUpperCase() === n;
  const on = plays(m.format, n);
  return `<div class="cin-out${on ? '' : ' cin-off'}" title="${esc(on ? n : `${n}: not in ${m.format} (silent)`)}">
    ${dotName(n, 4, '', !on ? 'black' : m.mute[c] ? 'red' : 'green')}
    ${knob(`level_${c}`, m.level_db[c] ?? 0, -40, 12, 0.5, 'TRIM', 'white')}
    ${dotName(`${(m.level_db[c] ?? 0).toFixed(1)}`, 5)}
    ${knob(`delay_${c}`, m.delay_ms[c] ?? 0, 0, MAX_OUT_DELAY_MS, 0.1, 'DELAY', 'yellow')}
    ${dotName(`${(m.delay_ms[c] ?? 0).toFixed(1)}`, 5)}
    <span class="cin-lamp${noisy ? ' lit' : ''}" title="PINK NOISE ${noisy ? 'on' : 'off'}">NOISE</span>
    ${key(`data-cin-mute="${c}"`, 'MUTE', !!m.mute[c], `MUTE ${n} (lit: muted)`, true)}</div>`;
}

/** One output module (one unit): a pair (or C alone), its micro POD-22 bars on top (meters in pairs), a column each. */
function pairHtml(pair: readonly string[]): string {
  const slots = pair.map((n) => `<div class="rc-tx-bar" data-meter-ch="${chIndex(n)}"></div>`).join('');
  return `<section class="wbs-mod cin-mod cin-ch${idle()}" aria-label="M419 ${pair.join(' ')}">${top}
    <div class="rc-tx-bars cin-bars" data-cin-bars="${pair.join('-')}"><span class="rc-tx-pair">${slots}</span></div>
    <div class="cin-outs">${pair.map(outHtml).join('')}</div>
    <div class="wbs-mod-does">${pair.join(' ')}</div></section>`;
}

/**
 * A module another repo adds to the CINEMA view (the M419B B-Chain EQ, through the shell's src/views/cinema-view.ts).
 * Why: a module repo may not import another; the shell hands each part to the view.
 */
export interface RackPart {
  /** Its modules' HTML, drawn after the M419's. */
  html(): string;
  /** Called after each draw. */
  drawn?(root: HTMLElement): void;
  /** A click (or Enter / Space) in the rack: true when it was the part's (the view then draws again). */
  click?(e: Event): boolean;
  /** A press in the rack: true when the part takes it (a fader drag). */
  press?(e: PointerEvent): boolean;
  /** A wheel turn in the rack: true when it was the part's. */
  wheel?(e: WheelEvent): boolean;
}

/** The CINEMA rack view. Why: the XTM mounts one view for each rack. */
export class CinemaView {
  /** The held control: a range knob or a big knob is held, so the rack is not drawn under the hand. */
  private held = false;
  private last = new Map<string, number>();
  private pods = new Map<string, Pod22Rack8>();

  constructor(private el: HTMLElement, private parts: RackPart[] = []) {}

  /** Connects the view to the state and sets the handlers. */
  build(): this {
    installKnobDefs();
    cinema.onChange(() => this.render());
    cinema.onLevels(() => this.levels());
    cinema.watch(this.el);
    racks.watch(this.el); // the input list needs the MXL flows
    this.render();
    this.el.addEventListener('click', (e) => this.click(e));
    this.el.addEventListener('keydown', (e) => { if ((e.key === 'Enter' || e.key === ' ') && (e.target as HTMLElement).matches('[role="button"]')) this.click(e); });
    this.el.addEventListener('input', (e) => this.slide(e.target as HTMLElement, false));
    this.el.addEventListener('change', (e) => this.slide(e.target as HTMLElement, true));
    this.el.addEventListener('pointerdown', (e) => this.press(e));
    this.el.addEventListener('wheel', (e) => this.wheel(e), { passive: false });
    this.el.addEventListener('dblclick', (e) => {
      const t = e.target as HTMLElement;
      if (t.closest(`.ir-knob[data-ir-mod="${MOD_ID}"]`)) { this.noiseTo(toT(NOISE_KNOB, -20), true); return; }
      const r = t.closest<HTMLInputElement>('input[data-cin-knob]');
      if (!r) return;
      r.value = r.dataset.cinKnob === 'surround_ms' ? '15' : '0';
      this.slide(r, true);
    });
    for (const ev of ['pointerup', 'pointercancel'] as const) window.addEventListener(ev, () => { if (this.held) { this.held = false; this.render(); } });
    return this;
  }

  /** Draws the rack again, except while a control is held or a list is open. */
  private render(): void {
    if (this.held || document.querySelector('.dm-menu, .dm-kbd')) return;
    this.el.innerHTML = `<div class="wbs-bay ir-bay cin-bay">${mainHtml()}${PAIRS.map(pairHtml).join('')}${this.parts.map((p) => p.html()).join('')}</div>`;
    const grp = this.el.querySelector('.dm-step[data-step="noise"]');
    if (grp) paintStep(grp, noiseOpts(), cinema.m.noise.toUpperCase() === 'OFF' || cinema.m.noise === 'cycle' ? cinema.m.noise.toLowerCase() : cinema.m.noise.toUpperCase(), (v) => ({ 'cin-noise': v }), cinema.m.noise !== 'off');
    // Wide pairs for C also (its channel on both bars, as POD22 draws a channel alone): a bar alone has no scale.
    this.pods = new Map([...this.el.querySelectorAll<HTMLElement>('[data-cin-bars]')].map((h) => [h.dataset.cinBars!, new Pod22Rack8(h, 2, true)]));
    this.parts.forEach((p) => p.drawn?.(this.el));
    this.levels();
  }

  /** Moves the input bar and the output meters (peaks of the last poll). */
  private levels(): void {
    const v = cinema.online && cinema.m.input.flow ? cinema.m.input.dbfs : -120;
    this.el.querySelector<HTMLElement>('[data-cin-bar="in"]')?.style.setProperty('--lvl', Math.max(0, Math.min(1, (v + 60) / 60)).toFixed(3));
    const db = CHANNELS.map((_, c) => cinema.m.output.dbfs[c] ?? -120);
    const lv = cinema.online ? { peak: db, rms: db } : null;
    this.pods.forEach((p) => p.render(lv));
    this.el.querySelectorAll<HTMLElement>('.cin-steer').forEach((s, i) => s.classList.toggle('lit', (cinema.m.steer[i] ?? 0) > 0.5));
  }

  /** Turns the big NOISE LEVEL knob to place `t` (0 … 1): its art, its title, the Tap (about 15 a second; always when `done`). */
  private noiseTo(t: number, done: boolean): void {
    const v = fromT(NOISE_KNOB, Math.max(0, Math.min(1, t)));
    const k = this.el.querySelector<HTMLElement>(`.ir-knob[data-ir-mod="${MOD_ID}"]`);
    k?.querySelectorAll('.ir-rot').forEach((g) => g.setAttribute('transform', `rotate(${(-150 + 300 * toT(NOISE_KNOB, v)).toFixed(1)})`));
    if (k) { k.title = `NOISE LEVEL ${v.toFixed(1)} dBFS`; k.setAttribute('aria-valuenow', String(v)); }
    cinema.m.noise_db = v;
    const now = performance.now();
    if (!done && now - (this.last.get('noise_db') ?? 0) < 66) return;
    this.last.set('noise_db', now);
    cinema.set({ noise_db: v });
    if (done) this.render();
  }

  /** A press: the big knob turns by the drag law; a part may take it (the M419B's faders). */
  private press(e: PointerEvent): void {
    const t = e.target as HTMLElement;
    if (t.closest('input[type=range]')) { this.held = true; return; }
    if (!cinema.online) return;
    if (t.closest(`.ir-knob[data-ir-mod="${MOD_ID}"]`)) {
      this.held = true;
      knobDragT(e, t.closest(`.ir-knob[data-ir-mod="${MOD_ID}"]`)!, NOISE_KNOB, toT(NOISE_KNOB, cinema.m.noise_db), (p) => this.noiseTo(p, false), () => { this.held = false; this.noiseTo(toT(NOISE_KNOB, cinema.m.noise_db), true); });
      return;
    }
    for (const p of this.parts) if (p.press?.(e)) { this.held = true; return; }
  }

  /** A wheel turn: the big knob (1 % a notch), or a part's. */
  private wheel(e: WheelEvent): void {
    if (!cinema.online) return;
    if ((e.target as HTMLElement).closest(`.ir-knob[data-ir-mod="${MOD_ID}"]`)) {
      e.preventDefault();
      const d = wheelT(e, NOISE_KNOB);
      if (d) this.noiseTo(toT(NOISE_KNOB, cinema.m.noise_db) + d, true);
      return;
    }
    for (const p of this.parts) if (p.wheel?.(e)) return;
  }

  /** A range knob moved: turns it at once and sends about 15 times a second (always on release). */
  private slide(t: HTMLElement, done: boolean): void {
    const r = t.closest<HTMLInputElement>('input[data-cin-knob]');
    if (!r) return;
    const v = +r.value, k = r.dataset.cinKnob!;
    r.closest<HTMLElement>('.wr-pan')?.style.setProperty('--rot', `${rot(v, +r.min, +r.max)}deg`);
    const now = performance.now();
    if (!done && now - (this.last.get(k) ?? 0) < 66) return;
    this.last.set(k, now);
    const out = /^(level|delay)_(\d+)$/.exec(k);
    if (out) {
      const c = +out[2]!, field = out[1] === 'level' ? 'level_db' : 'delay_ms';
      cinema.m[field][c] = v;
      cinema.set({ [field]: { [CHANNELS[c]!]: v } });
    } else {
      (cinema.m as unknown as Record<string, number>)[k] = v;
      cinema.set({ [k]: v });
    }
    if (done) this.render();
  }

  /** Handles a click (or Enter / Space). */
  private click(e: Event): void {
    if (!cinema.online) return;
    if (stepScreenClick(e, () => noiseOpts(), (_g, v) => ({ 'cin-noise': v }))) return;
    for (const p of this.parts) if (p.click?.(e)) { this.render(); return; }
    const t = e.target as HTMLElement;
    const at = (s: string) => t.closest<HTMLElement>(s);
    const mode = at('[data-cin-mode]');
    if (mode) { cinema.m.mode = mode.dataset.cinMode as 'steered'; cinema.set({ mode: cinema.m.mode }); this.render(); return; }
    const fmt = at('[data-cin-format]');
    if (fmt) { cinema.m.format = fmt.dataset.cinFormat as '5.1'; cinema.set({ format: cinema.m.format }); this.render(); return; }
    const nz = at('[data-cin-noise]');
    if (nz) { cinema.m.noise = nz.dataset.cinNoise!; cinema.set({ noise: cinema.m.noise }); this.render(); return; }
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

export { cinema, CHANNELS, BANDS, plays } from './cinema';
