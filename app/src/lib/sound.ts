/** Short sounds (made by tools/make_sounds.py). The same one never plays twice within a moment. */
const NAMES = ['click', 'learn', 'join', 'evolve', 'badge', 'shiny', 'gift', 'points', 'battle', 'fail', 'skill'] as const;
export type Sound = (typeof NAMES)[number];

let context: AudioContext | null = null;
const buffers = new Map<Sound, AudioBuffer>();
const last = new Map<Sound, number>();
let loud = Number(localStorage.getItem('erin.volume') ?? 0.4);

export const volume = () => loud;
export function setVolume(v: number) {
  loud = v;
  try { localStorage.setItem('erin.volume', String(v)); } catch { /* not kept, then */ }
}

/** Phones only allow sound after the first press. */
export async function wake() {
  if (!context) {
    // Next to your own music, not instead of it, and quiet when the phone is
    if ('audioSession' in navigator) (navigator as any).audioSession.type = 'ambient';
    context = new AudioContext();
    for (const n of NAMES) {
      fetch(`./sounds/${n}.wav`).then((r) => r.arrayBuffer()).then((b) => context!.decodeAudioData(b)).then((b) => buffers.set(n, b)).catch(() => {});
    }
  }
  if (context.state !== 'running') await context.resume().catch(() => {});
}

export function play(name: Sound) {
  const buffer = buffers.get(name);
  const t = performance.now();
  if (!context || context.state !== 'running' || !buffer || loud <= 0 || document.hidden || t - (last.get(name) ?? -1e3) < 90) return;
  last.set(name, t);
  const from = context.createBufferSource();
  const gain = context.createGain();
  gain.gain.value = loud;
  from.buffer = buffer;
  from.connect(gain).connect(context.destination);
  from.start();
}
