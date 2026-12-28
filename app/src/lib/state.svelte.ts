import init, { Bridge } from '../wasm/erin_web.js';
import wasm from '../wasm/erin_web_bg.wasm?url';

await init({ module_or_path: wasm });

/** The game. Its rules live in Rust (rust/src); app/wasm/src/lib.rs lists everything it can be asked. */
export const g = new Bridge();

export type Page = 'monsters' | 'gyms' | 'jobs' | 'ascend' | 'more' | 'berries' | 'dex' | 'shiny' | 'keys' | 'balls';
export type Window =
  | { kind: 'partner' | 'quiz' | 'options' | 'help' | 'card' | 'medals' | 'hall' | 'ascend' | 'rename' | 'offline' | 'twosaves' | 'days' | 'finale' }
  | { kind: 'welcome'; away: Away }
  | { kind: 'ready'; region: number; who: number }
  | { kind: 'pick'; job: number; title: string }
  | { kind: 'plant'; plot: number }
  | { kind: 'hatched'; number: number }
  | { kind: 'entry'; number: number };

/** What happened while the game was closed. */
export type Away = { seconds: number; gold: number; zones: number; points: number; joined: number[]; shinies: number[] };

export const QTYS = [1, 10, 25, 100, 0]; // 0 = Max
export const GYMS = 8;
export const CHAMPION = 12;
export const TRAINERS = 13;
export const TOWER = 9; // the Battle Tower, as a region
export const ROAMER = 10; // and a roaming legendary

class State {
  /** Changes every frame: for the HP bar, the gold and the clocks. */
  frame = $state(0);
  /** Changes four times a second and after everything you press: for all the rest. */
  slow = $state(0);
  /** Changes with every creature that appears. */
  monster = $state(0);
  dead = $state(false);
  page = $state<Page>('monsters');
  window = $state<Window | null>(null);
  toast = $state<{ text: string; id: number; press?: () => void } | null>(null);
  qty = $state(0);
  region = $state(0); // shown on the Gyms, Dex and Shiny pages
  name = $state('Erin');
  hints: string[] = [];
}
export const s = new State();

/** `what`, worked out again when the slow or the fast clock ticks. Use inside $derived. */
export const live = <T>(what: () => T): T => (void s.slow, what());
export const now = <T>(what: () => T): T => (void s.frame, what());
export const refresh = () => void s.slow++;

export const num = (n: number) => g.format_number(n);
export const list = (a: ArrayLike<number>) => Array.from(a);
