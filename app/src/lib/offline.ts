import { everyPicture } from './pics';
import { toast } from './toast';

export const onHomeScreen = () => matchMedia('(display-mode: standalone)').matches || (navigator as any).standalone === true;

/** How much is on the phone, from 0 to 1. The game itself always is; this is about the 2,050 creature pictures. */
export async function kept(): Promise<number> {
  if (!('caches' in window)) return 0;
  const c = await caches.open('pictures');
  return Math.min(1, (await c.keys()).length / everyPicture().length);
}

let busy = false;
/** Fetch every picture once, a few at a time, so the whole game works without internet. */
export async function keepAll(tell?: (share: number) => void) {
  if (busy || !('caches' in window)) return;
  busy = true;
  try {
    const c = await caches.open('pictures');
    const have = new Set((await c.keys()).map((r) => r.url));
    const all = everyPicture();
    const missing = all.filter((p) => !have.has(new URL(p, location.href).href));
    let done = all.length - missing.length;
    tell?.(done / all.length);
    const work = async () => {
      for (let p = missing.shift(); p; p = missing.shift()) {
        if (!navigator.onLine) return;
        await fetch(p).then((r) => r.blob()).catch(() => {}); // sw.js keeps it
        tell?.(++done / all.length);
      }
    };
    await Promise.all([work(), work(), work(), work()]);
  } finally {
    busy = false;
  }
}

export async function start() {
  const first = !navigator.serviceWorker.controller;
  const r = await navigator.serviceWorker.register('./sw.js').catch(() => null);
  if (!r) return;
  navigator.serviceWorker.addEventListener('controllerchange', () => {
    if (!first) toast('A new version is ready. Press here to load it.', 15, () => location.reload());
  });
  document.addEventListener('visibilitychange', () => !document.hidden && r.update().catch(() => {}));
  await navigator.serviceWorker.ready;
  if (onHomeScreen()) setTimeout(() => keepAll(), 15_000);
}
