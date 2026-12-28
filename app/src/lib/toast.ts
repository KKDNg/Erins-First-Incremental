import { s } from './state.svelte';

let timer = 0;
let id = 0;
let quiet = 0;

export function toast(text: string, seconds = 2.4, press?: () => void) {
  clearTimeout(timer);
  s.toast = { text, id: ++id, press };
  timer = window.setTimeout(() => (s.toast = null), seconds * 1000);
}

/** Pressed away: no new hints for ten seconds. */
export function hideToast() {
  clearTimeout(timer);
  const press = s.toast?.press;
  s.toast = null;
  quiet = performance.now() + 10_000;
  press?.();
}

export const isQuiet = () => s.toast !== null || performance.now() < quiet;
