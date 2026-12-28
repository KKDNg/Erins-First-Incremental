// Keeps the whole game on the phone, so it opens without internet. vite.config.js fills in the version and the files.
const APP = 'app-__VERSION__';
const PICS = 'pictures'; // the 2,050 creature pictures, kept over updates; their address changes when a picture does
const FILES = __FILES__;

self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(APP).then((c) => c.addAll(FILES.map((f) => new Request(f, { cache: 'reload' })))).then(() => self.skipWaiting()));
});

self.addEventListener('activate', (e) => {
  e.waitUntil(caches.keys().then((all) => Promise.all(all.filter((k) => k.startsWith('app-') && k !== APP).map((k) => caches.delete(k)))).then(() => self.clients.claim()));
});

self.addEventListener('fetch', (e) => {
  const url = new URL(e.request.url);
  if (e.request.method !== 'GET' || url.origin !== location.origin) return;
  if (/\/(pics|shiny)\/\d{4}\.webp$/.test(url.pathname)) return e.respondWith(picture(e.request));
  if (!url.href.startsWith(self.registration.scope)) return;
  e.respondWith(
    caches.open(APP).then(async (c) => {
      const kept = await c.match(e.request.mode === 'navigate' ? './' : e.request, { ignoreSearch: e.request.mode === 'navigate' });
      return kept ?? fetch(e.request);
    }),
  );
});

async function picture(request) {
  const c = await caches.open(PICS);
  const kept = await c.match(request);
  if (kept) return kept;
  // Until 2026-12-28 the pictures were one folder further up: move what is on the phone already
  const old = request.url.replace(/\/app\/((pics|shiny)\/)/, '/$1');
  const moved = old !== request.url && (await c.match(old));
  if (moved) {
    await c.put(request, moved.clone());
    await c.delete(old);
    return moved;
  }
  const got = await fetch(request);
  if (got.ok) {
    // An older version of the same picture is not needed any more
    await c.delete(request, { ignoreSearch: true });
    await c.put(request, got.clone());
  }
  return got;
}
