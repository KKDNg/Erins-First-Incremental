import { g, refresh, s } from './state.svelte';
import { handleEvents, lookForHints, timeAway } from './events';
import { loadText, save } from './save';
import { wake } from './sound';

let last = 0; // real time of the last frame, to notice time away
let slow = 0;
let since = 0;

function frame() {
  requestAnimationFrame(frame);
  const t = Date.now() / 1000;
  const dt = t - last;
  if (dt >= 0 && dt < 0.028) return; // 30 times a second is smooth enough, and easier on the battery
  last = t;
  // A hidden page or a sleeping phone stops the game: make up for the time it missed.
  if (dt > 5) timeAway(dt);
  else g.tick(Math.max(0, dt));
  handleEvents();
  s.frame++;
  slow += dt;
  if (slow > 0.25) {
    slow = 0;
    refresh();
    lookForHints();
  }
  since += dt;
  if (since > 10) {
    since = 0;
    save();
  }
}

export function begin() {
  Object.assign(window, { erin: { g, s, save, loadText, refresh, handleEvents } }); // for tests/phone.mjs
  last = Date.now() / 1000;
  s.region = g.region();
  g.tick(0);
  handleEvents();
  refresh();
  requestAnimationFrame(frame);
  addEventListener('pagehide', save);
  document.addEventListener('visibilitychange', () => document.hidden && save());
  addEventListener('pointerdown', () => void wake(), { capture: true });
  addEventListener('touchend', () => void wake(), { capture: true });
}
