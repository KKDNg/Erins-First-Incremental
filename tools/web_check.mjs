// Opens the finished website in a real Chrome and plays with it, before it is published (see .github/workflows/pages.yml).
//   node tools/web_check.mjs export/web [picture.png]
// Needs puppeteer-core and Chrome. Fails if the game does not start, prints script errors, or loses its save.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import puppeteer from 'puppeteer-core';

const root = path.resolve(process.argv[2]);
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.webp': 'image/webp', '.png': 'image/png' };
const server = http.createServer((q, a) => {
  const file = path.join(root, decodeURIComponent(new URL(q.url, 'http://x').pathname).replace(/\/$/, '/index.html'));
  if (!file.startsWith(root) || !fs.existsSync(file)) { a.writeHead(404); return a.end(); }
  a.writeHead(200, { 'Content-Type': TYPES[path.extname(file)] ?? 'application/octet-stream' });
  fs.createReadStream(file).pipe(a);
}).listen(0);
const url = `http://localhost:${server.address().port}/`;
const say = (kind, text) => console.log(`::${kind} title=Website check::${text.replace(/\n/g, ' ')}`);
const sleep = (s) => new Promise((r) => setTimeout(r, s * 1000));

const browser = await puppeteer.launch({
  executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', headless: true,
  args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', '--autoplay-policy=no-user-gesture-required'],
});
let bad = [];
try {
  const page = await browser.newPage();
  await page.setViewport({ width: 1280, height: 720 });
  const lines = [];
  page.on('console', (m) => { lines.push(m.text()); if (/SCRIPT ERROR|Parse Error|USER ERROR|GDExtension.*(fail|error)/i.test(m.text())) bad.push(m.text()); });
  page.on('pageerror', (e) => bad.push(String(e)));
  const ask = async (...what) => page.evaluate((w) => { window.erinDo(...w); return window.erinSays; }, what);
  const state = async () => JSON.parse(await ask('state'));
  const start = async () => {
    await page.goto(url, { waitUntil: 'load' });
    await page.waitForFunction(() => !!window.erinDo, { timeout: 240000, polling: 500 });
  };
  const need = (ok, what) => { console.log(`${ok ? 'ok     ' : 'FAILED '} ${what}`); if (!ok) bad.push(what); };

  let clock = Date.now();
  await start();
  const loading = ((Date.now() - clock) / 1000).toFixed(1);
  await sleep(20);
  const first = await state();
  need(first.seconds > 5, `the game runs: ${JSON.stringify(first)}`);
  need(first.picture, 'the creature\'s picture was downloaded');
  need(first.sounds >= 11, 'the sounds are there');
  if (process.argv[3]) await page.screenshot({ path: process.argv[3] });

  // With a real mouse: something lying on top of a button only shows this way
  const clicks = [];
  for (const [name, at] of [['Options', first.gear], ['Trainer Card', first.card]]) {
    await ask('close');
    let tries = 0, open = false;
    while (!open && tries < 3) { // the first click on a page may only give it the focus
      tries++;
      await sleep(0.5);
      await page.mouse.click(...at, { delay: 200 });
      await sleep(1.5);
      open = (await state()).window;
    }
    clicks.push(`${name} ${tries}`);
    need(open, `a click opens the ${name} (${tries})`);
  }
  await ask('close');

  await ask('show_code');
  const code = await page.$eval('#erin-code', (x) => x.value);
  need(code.startsWith('ERIN1-') && code.length > 300, `a save code of ${code.length} letters`);
  await page.click('#erin-close');
  for (const p of ['gyms', 'dex', 'shiny', 'items', 'heroes']) { await ask('page', p); await sleep(0.5); }

  await ask('save');
  await sleep(3); // the browser writes it to disk
  await start();
  await sleep(4);
  const second = await state();
  need(second.seconds >= first.seconds, `the save survives a reload: ${JSON.stringify(second)}`);

  await ask('ask_code');
  await page.type('#erin-code', 'nonsense');
  await page.click('#erin-load');
  await sleep(1);
  await ask('ask_code');
  await page.$eval('#erin-code', (x, c) => { x.value = c; }, code);
  await page.click('#erin-load');
  await sleep(2);
  need((await state()).zone >= first.zone, 'a save code loads');
  // The same on a phone held upright, with fingers
  const phone = await browser.newPage();
  await phone.setViewport({ width: 390, height: 844, deviceScaleFactor: 2, isMobile: true, hasTouch: true });
  phone.on('console', (m) => { if (/SCRIPT ERROR|Parse Error|USER ERROR/i.test(m.text())) bad.push('phone: ' + m.text()); });
  phone.on('pageerror', (e) => bad.push('phone: ' + e));
  await page.goto('about:blank');
  await phone.bringToFront();
  await phone.goto(url, { waitUntil: 'load' });
  await phone.waitForFunction(() => !!window.erinDo, { timeout: 240000, polling: 500 });
  await sleep(8);
  await phone.touchscreen.tap(195, 600);
  await sleep(2);
  const there = JSON.parse(await phone.evaluate(() => { window.erinDo('close'); window.erinDo('state'); return window.erinSays; }));
  await sleep(0.5);
  await phone.touchscreen.tap(...there.gear);
  await sleep(2);
  need(JSON.parse(await phone.evaluate(() => { window.erinDo('state'); return window.erinSays; })).window, 'a tap opens the Options');
  const third = JSON.parse(await phone.evaluate(() => { window.erinDo('state'); return window.erinSays; }));
  need(third.seconds >= second.seconds, `it runs on a phone-sized screen: ${JSON.stringify(third)}`);
  say('notice', `starts in ${loading}s, ${first.fps} frames a second without a graphics card, save code ${code.length} letters, clicks needed: ${clicks.join(', ')}, ${lines.length} console lines`);
} catch (e) {
  bad.push(String(e));
} finally {
  await browser.close();
  server.close();
}
bad = [...new Set(bad)];
bad.slice(0, 8).forEach((b) => say('error', b.slice(0, 400)));
process.exit(bad.length ? 1 : 0);
