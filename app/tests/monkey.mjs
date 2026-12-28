// Presses random buttons at every point of the journey, with hours passing in between, and stops at anything broken.
// node tests/monkey.mjs [folder with the app] [presses for each save] [seed]
import { createServer } from 'node:http';
import { existsSync, readFileSync, statSync, mkdirSync } from 'node:fs';
import { extname, join, normalize } from 'node:path';
import puppeteer from 'puppeteer-core';
const root = process.argv[2] ?? 'dist';
const presses = Number(process.argv[3] ?? 400);
let seed = Number(process.argv[4] ?? 1);
const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.webp': 'image/webp', '.json': 'application/json', '.webmanifest': 'application/manifest+json' };
const server = createServer((q, a) => {
  let f = join(root, normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname)));
  if (existsSync(f) && statSync(f).isDirectory()) f = join(f, 'index.html');
  if (!existsSync(f)) return a.writeHead(404).end();
  a.writeHead(200, { 'content-type': TYPES[extname(f)] ?? 'application/octet-stream' }).end(readFileSync(f));
}).listen(0);
const chrome = process.env.CHROME ?? ['/usr/bin/google-chrome', '/usr/bin/google-chrome-stable', '/usr/bin/chromium'].find(existsSync);
const browser = await puppeteer.launch({ executablePath: chrome, args: ['--no-sandbox', '--autoplay-policy=no-user-gesture-required'] });
const page = await browser.newPage();
await page.setViewport({ width: 393, height: 852, deviceScaleFactor: 1, isMobile: true, hasTouch: true });
let wrong = 0;
const trail = [];
mkdirSync('/tmp/monkey', { recursive: true });
const note = async (t) => { console.log('FAILED ', t, '\n   after:', trail.slice(-6).join(' > ')); if (wrong++ < 12) await page.screenshot({ path: `/tmp/monkey/${wrong}.png` }).catch(() => {}); };
page.on('pageerror', (e) => note(`error: ${e.stack ?? e}`));
page.on('console', (m) => m.type() === 'error' && note(`console: ${m.text()} ${m.location().url ?? ''}`));
await page.evaluateOnNewDocument(() => {
  // A clock that can jump, as if the phone had slept
  const real = Date.now.bind(Date);
  window.skip = 0;
  Date.now = () => real() + window.skip * 1000;
  delete Navigator.prototype.share; delete Navigator.prototype.canShare;
  HTMLAnchorElement.prototype.click = () => {};
  HTMLInputElement.prototype.click = () => {};
});
await page.goto(`http://localhost:${server.address().port}/`, { waitUntil: 'load' });
await page.waitForFunction(() => window.erin);
const slowest = [0, ''];
for (const zone of [0, 15, 45, 110, 330, 900, 1600, 4000, 7500, 10200]) {
  if (zone) await page.evaluate((game) => { erin.s.window = null; erin.s.page = 'monsters'; erin.loadText(JSON.stringify({ game, saved_at: Date.now() / 1000, name: 'Erin', hints: [] })); }, readFileSync(new URL(`./saves/z${zone}.json`, import.meta.url), 'utf8'));
  for (let k = 0; k < presses; k++) {
    if (rnd() < 0.04) {
      const hours = [0.01, 0.5, 4, 12, 72][Math.floor(rnd() * 5)];
      trail.push(`${hours} hours away`);
      const ms = await page.evaluate((h) => new Promise((ok) => { window.skip += h * 3600; const t = performance.now(); requestAnimationFrame(() => requestAnimationFrame(() => ok(performance.now() - t))); }), hours);
      if (ms > slowest[0]) slowest.splice(0, 2, Math.round(ms), `${hours} hours away at zone ${zone}`);
    }
    const what = await page.evaluate((r, r2) => {
      const top = document.querySelector('.shade') ?? document;
      const all = [...top.querySelectorAll('button')].filter((b) => !b.disabled && b.getBoundingClientRect().width > 0);
      const b = all[Math.floor(r * all.length)];
      if (!b) return 'nothing';
      const name = (b.getAttribute('aria-label') ?? b.textContent).trim().slice(0, 30);
      if (/^(Really|Start Over|Undo)/.test(name) && r2 < 0.9) return '-';
      b.scrollIntoView({ block: 'nearest' });
      b.click();
      return name;
    }, rnd(), rnd());
    trail.push(what);
    if (k % 7 === 0) {
      await new Promise((ok) => setTimeout(ok, 30));
      const bad = await page.evaluate(() => {
        const t = document.querySelector('.phone')?.innerText;
        if (!t) return 'the screen is empty';
        const m = t.match(/.{0,30}(NaN|undefined|null|Infinity|\[object).{0,30}/);
        if (m) return `text: ${m[0]}`;
        const g = erin.g;
        if (!(g.gold() >= 0) || !(g.dps() >= 1) || !(g.points() >= 0)) return `numbers: gold ${g.gold()}, dps ${g.dps()}, points ${g.points()}`;
        if (document.documentElement.scrollWidth > innerWidth) return 'wider than the screen';
      });
      if (bad) await note(bad);
    }
  }
  const s = await page.evaluate(() => ({ zone: erin.g.highest_zone(), asc: erin.g.ascensions(), nodes: document.querySelectorAll('*').length, heap: Math.round(performance.memory.usedJSHeapSize / 1e6) }));
  console.log(`zone ${zone}: ${presses} presses, now at`, JSON.stringify(s));
}
console.log(`the longest freeze: ${slowest.join(' ms, ')}`);
console.log(wrong ? `${wrong} things are wrong` : 'done, nothing is wrong');
await browser.close();
server.close();
process.exit(wrong ? 1 : 0);
