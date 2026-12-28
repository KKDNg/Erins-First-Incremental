// Plays the finished app in a real Chrome that pretends to be an iPhone, with a finger, and stops at anything wrong.
// node tests/phone.mjs [folder with the app] [folder for screenshots] [width height]
import { createServer } from 'node:http';
import { existsSync, mkdirSync, readFileSync, statSync } from 'node:fs';
import { extname, join, normalize } from 'node:path';
import puppeteer from 'puppeteer-core';

const root = process.argv[2] ?? 'dist';
const shots = process.argv[3] ?? '/tmp/phone';
const [width, height] = [Number(process.argv[4] ?? 393), Number(process.argv[5] ?? 852)];
const start = process.env.START ?? '/';
mkdirSync(shots, { recursive: true });
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.webp': 'image/webp', '.png': 'image/png', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.wav': 'audio/wav', '.woff2': 'font/woff2' };
let online = true;
const server = createServer((q, a) => {
  let f = join(root, normalize(decodeURIComponent(new URL(q.url, 'http://x').pathname)));
  if (existsSync(f) && statSync(f).isDirectory()) f = join(f, 'index.html');
  if (!online || !existsSync(f)) return a.writeHead(online ? 404 : 503).end();
  a.writeHead(200, { 'content-type': TYPES[extname(f)] ?? 'application/octet-stream' }).end(readFileSync(f));
}).listen(0);
const at = `http://localhost:${server.address().port}${start}`;
const chrome = process.env.CHROME ?? ['/usr/bin/google-chrome', '/usr/bin/google-chrome-stable', '/usr/bin/chromium'].find(existsSync);
const browser = await puppeteer.launch({ executablePath: chrome, args: ['--no-sandbox', '--autoplay-policy=no-user-gesture-required'] });
const page = await browser.newPage();
await page.setViewport({ width, height, deviceScaleFactor: 2, isMobile: true, hasTouch: true });
const wrong = [];
const note = (t) => { console.log('FAILED ', t); wrong.push(t); };
page.on('pageerror', (e) => note(`error: ${e.message ?? e}`));
page.on('console', (m) => m.type() === 'error' && online && note(`console: ${m.text()} ${m.location().url ?? ''}`));
const wait = (ms) => new Promise((ok) => setTimeout(ok, ms));
const check = (what, ok) => (ok ? console.log('ok     ', what) : note(what));
const ask = (what, ...a) => page.evaluate(what, ...a);
const shot = async (name) => { await wait(250); await look(name); await page.screenshot({ path: join(shots, `${name}.png`) }); };

/** Everything that can be pressed must be reachable, readable and inside the screen, and no word may be cut in half. */
async function look(name) {
  const bad = await ask(() => {
    const out = [];
    const [w, h] = [innerWidth, innerHeight];
    const top = document.querySelector('.shade');
    if (document.documentElement.scrollWidth > w) out.push('the page is wider than the screen');
    for (const b of (top ?? document).querySelectorAll('button, input')) {
      const r = b.getBoundingClientRect();
      if (b.hidden || r.width === 0) continue;
      const label = (b.getAttribute('aria-label') ?? b.textContent ?? '').trim().slice(0, 40);
      if (r.right < 0 || r.left > w || r.bottom < 0 || r.top > h) continue;
      if (r.left < -1 || r.right > w + 1) out.push(`"${label}" sticks out of the screen`);
      const [x, y] = [r.left + r.width / 2, r.top + r.height / 2];
      const box = b.closest('.scroll')?.getBoundingClientRect();
      if (y < 0 || y > h || (box && (y < box.top || y > box.bottom)) || b.className.includes?.('about')) continue;
      const hit = document.elementFromPoint(x, y);
      if (hit && !b.contains(hit) && !hit.contains(b)) out.push(`something lies over "${label}": ${hit.className || hit.tagName}`);
      if (b.scrollWidth > b.clientWidth + 2 && b.textContent.trim() && !b.querySelector('.cut') && !b.matches('.tag, .gem') && !b.classList.contains('all')) out.push(`"${label}" does not fit its button (${b.scrollWidth} of ${b.clientWidth})`);
    }
    for (const e of (top ?? document).querySelectorAll('span, b, small, p, div')) {
      if (e.childElementCount || !e.textContent.trim()) continue;
      const px = parseFloat(getComputedStyle(e).fontSize);
      if (px < 12) out.push(`"${e.textContent.trim().slice(0, 30)}" is only ${px} px`);
    }
    return [...new Set(out)].slice(0, 8);
  });
  bad.forEach((b) => note(`${name}: ${b}`));
}
/** Press like a finger does: on what is really there. */
async function press(text, inside = 'body') {
  const p = await ask((t, i) => {
    const all = [...document.querySelectorAll(`${i} button`)].filter((b) => (b.getAttribute('aria-label') ?? b.textContent).trim().startsWith(t));
    const b = all.find((x) => x.getBoundingClientRect().width > 0);
    b?.scrollIntoView({ block: 'nearest' });
    const r = b?.getBoundingClientRect();
    return r && [r.left + r.width / 2, r.top + r.height / 2];
  }, text, inside);
  if (!p) return note(`there is no "${text}" to press`);
  await page.touchscreen.tap(...p);
  await wait(120);
}
const state = (f) => ask(f);
const tab = (t) => press(t, 'nav');
const load = async (zone) => {
  const game = readFileSync(new URL(`./saves/z${zone}.json`, import.meta.url), 'utf8');
  check(`the save at zone ${zone} loads`, await ask((g) => { erin.s.window = null; erin.s.page = 'monsters'; return erin.loadText(JSON.stringify({ game: g, saved_at: Date.now() / 1000, name: 'Erin', hints: [] })); }, game));
  await wait(900);
};

// ----- a new game
await page.goto(at, { waitUntil: 'load' });
await page.waitForFunction(() => window.erin && document.querySelector('.phone'), { timeout: 20000 });
await wait(400);
await shot('01_partner');
check('Pikachu is the first choice', (await state(() => document.querySelector('.four button').textContent)).startsWith('Pikachu'));
await press('Charmander');
check('Charmander is the partner', (await state(() => erin.g.partner())) === 4);
await wait(400);
await shot('02_start');
await press('HIRE');
check('the Trainer has a level', (await state(() => erin.g.hero_level(0))) === 1);
await ask(() => { erin.g.add_gold(1e9); erin.refresh(); });
await press('Buy x1');
await press('LVL UP');
check('ten levels at once', (await state(() => erin.g.hero_level(0))) >= 11);
await page.waitForFunction(() => erin.g.zone() > 3, { timeout: 60000 });
check('it plays by itself', true);

// ----- at nine points of the journey, every page
for (const zone of [15, 45, 110, 330, 900, 1600, 4000, 7500, 10200]) {
  await load(zone);
  await shot(`z${zone}_1_monsters`);
  if (zone === 900) {
    await ask(() => { for (const i of [...erin.g.party()]) erin.g.toggle_party(i); erin.refresh(); });
    await press('+ Party');
    check('one in the party', (await state(() => erin.g.party().length)) === 1);
    await press('Best');
    check('six in the party', (await state(() => erin.g.party().length)) === 6);
    await press('Learn All').catch(() => {});
    await shot('z900_1b_party');
  }
  for (const [t, name] of [['Gyms', '2_gyms'], ['Jobs', '3_jobs'], ['Ascend', '4_ascend'], ['More', '5_more']]) {
    await tab(t);
    await shot(`z${zone}_${name}`);
  }
  for (const [t, name] of [['Berries', '6_berries'], ['Pokédex', '7_dex'], ['Shiny', '8_shiny'], ['Key Items', '9_keys']]) {
    await tab('More');
    const there = await ask((x) => { const b = [...document.querySelectorAll('.grid button')].find((e) => e.textContent.startsWith(x)); return b && !b.disabled; }, t);
    if (!there) continue;
    await press(t, '.grid');
    if ([110, 1600, 10200].includes(zone)) await shot(`z${zone}_${name}`);
    else await look(`z${zone}_${name}`);
  }
}

// ----- windows
await load(1600);
for (const w of [{ kind: 'card' }, { kind: 'medals' }, { kind: 'hall' }, { kind: 'options' }, { kind: 'offline' }, { kind: 'help' }, { kind: 'rename' }, { kind: 'ascend' }, { kind: 'plant', plot: 0 }, { kind: 'hatched', number: 25 }, { kind: 'entry', number: 149 }, { kind: 'entry', number: 133 }, { kind: 'ready', region: 9, who: 0 }]) {
  await ask((x) => (erin.s.window = x), w);
  await wait(250);
  await shot(`w_${w.kind}${w.number ?? ''}`);
}
await ask(() => { erin.s.window = null; });
await press('Trainer Card');
check('the Trainer Card opens', (await state(() => erin.s.window?.kind)) === 'card');
await press('Close', '.window');
check('and closes', (await state(() => erin.s.window)) === null);
await press('Options');
await page.touchscreen.tap(width / 2, 4);
await wait(400);
await page.touchscreen.tap(width / 2, 4);
check('a press beside a window closes it', (await state(() => erin.s.window)) === null);

// ----- a job, a berry, a gift, the quiz
await load(900);
await tab('Jobs');
await ask(() => { erin.s.window = null; });
const job = await ask(() => { for (let k = 0; k < erin.g.job_count(); k++) if (erin.g.job_candidates(k).length) return k; return -1; });
if (job >= 0) {
  await ask((k) => (erin.s.window = { kind: 'pick', job: k, title: 'Harbour Clean-Up' }), job);
  await wait(300);
  await press('Pick For Me', '.window');
  await shot('w_pick');
  await press('Send', '.window');
  check('they are at work', (await ask((k) => erin.g.job(k).state, job)) === 1);
  await shot('job_sent');
}
await tab('More');
await ask(() => { const d = JSON.parse(erin.g.save_json()); d.patch.forEach((p) => { p.berry = null; p.left = 0; }); erin.g.load_json(JSON.stringify(d)); erin.refresh(); });
await press('Berries', '.grid');
await press('Plant');
await press('Plant', '.window');
check('a berry grows', (await state(() => erin.g.plot_berry(0))) >= 0);
await shot('berry_grows');
await ask(() => { const d = JSON.parse(erin.g.save_json()); d.gifts = 2; d.quiz_wait = 0; d.roamer = { number: 150, left: 1, max: 0 }; d.roam_wait = 0; d.patch[0].left = 0; erin.g.load_json(JSON.stringify(d)); erin.s.hints = ['gift', 'quiz', 'roamer', 'berries', 'party', 'nature', 'weather', 'jobs', 'ascend', 'tired', 'tower', 'mega']; erin.s.monster++; erin.refresh(); });
await tab('Monsters');
await wait(500);
await ask(() => { const r = document.querySelectorAll('article .buy')[1]; r.scrollIntoView({ block: 'center' }); });
await wait(200);
await ask(() => { erin.g.add_gold(1e60); erin.refresh(); });
await wait(100);
await ask(() => { const b = document.querySelectorAll('article .buy')[1]; b.click(); b.click(); });
await wait(100);
check('a row says when its damage doubled', await state(() => !!document.querySelector('.grew')));
await shot('doubled');
await press('Learn');
await shot('stage_full');
check('a message covers nothing', await state(() => { const t = document.querySelector('.toast')?.getBoundingClientRect(); return !!t && document.querySelector('main').getBoundingClientRect().bottom <= t.top && t.bottom <= document.querySelector('nav').getBoundingClientRect().top + 1; }));
await press('2 Gifts');
check('one gift left', (await state(() => erin.g.gifts())) === 1);
await press("?Who's That?");
await wait(200);
await shot('w_quiz');
await press(await state(() => erin.g.name_of(erin.g.quiz()[4])), '.window');
check('a right answer counts', (await state(() => erin.g.quiz_streak())) >= 1);
await wait(400);
await shot('w_quiz_known');
await press('Close', '.window');

// ----- battles
await press('Legendary');
await wait(300);
await shot('w_ready_roamer');
await press('Battle!', '.window');
await wait(700);
await shot('battle_roamer');
check('the roaming legendary fights', await state(() => erin.g.is_roaming()));
await press('Leave');
check('left the battle', !(await state(() => erin.g.in_battle())));
await ask(() => { const d = JSON.parse(erin.g.save_json()); d.badges[0] = 0; d.gyms_done[0] = 0; d.heroes[0].level = 5000; erin.g.load_json(JSON.stringify(d)); erin.refresh(); });
await tab('Gyms');
await shot('gyms_open');
await press('Battle', '.gym');
await wait(300);
await shot('w_ready_gym');
await press('Battle!', '.window');
await wait(600);
await shot('battle_intro');
await wait(3000);
await shot('battle');
await page.waitForFunction(() => !erin.g.in_battle(), { timeout: 70000 });
check('Brock is beaten', await state(() => erin.g.has_badge(0, 0)));
await wait(300);
await shot('badge');

// ----- three roaming legendaries can wait
await load(1600);
await ask(() => { const d = JSON.parse(erin.g.save_json()); d.roamer = { number: 150, left: 1, max: 0 }; d.roam_wait = 0; d.roamers_behind = 2; erin.g.load_json(JSON.stringify(d)); erin.refresh(); });
await wait(200);
check('three legendaries wait', await state(() => erin.g.roamers() === 3));

// ----- coming back after a night
await ask((g) => { erin.s.window = null; return erin.loadText(JSON.stringify({ game: g, saved_at: Date.now() / 1000 - 9 * 3600, name: 'Erin', hints: [] })); }, readFileSync(new URL('./saves/z1600.json', import.meta.url), 'utf8'));
await wait(900);
await shot('w_welcome');
check('it says what happened while away', await state(() => erin.s.window?.kind === 'welcome' && document.querySelector('.window').textContent.includes('9 hours')));
await press('Go On', '.window');
check('and goes on', (await state(() => erin.s.window)) === null);
await ask(() => (erin.s.window = { kind: 'finale' }));
await wait(200);
await shot('w_finale');
await press('Keep Playing', '.window');

// ----- balls
await load(1600);
await ask(() => { const d = JSON.parse(erin.g.save_json()); d.heroes.forEach((h) => delete h.ball); erin.g.load_json(JSON.stringify(d)); erin.refresh(); });
check('the balls are free', await state(() => [0, 1, 2, 3].every((k) => erin.g.balls_free(k) === 1)));
await tab('Balls');
await wait(200);
await shot('w_balls');
await ask(() => [...document.querySelectorAll('main .grid button')][0].click());
await wait(150);
await shot('w_balls_chosen');
await press('Give The Ball');
check('the ball is with a monster', await state(() => Array.from({ length: erin.g.hero_count() }, (_, i) => erin.g.hero_ball(i)).some((b) => b === 3) && erin.g.balls_free(3) === 0));
await shot('w_balls_given');
await tab('Monsters');
await ask(() => { const i = Array.from({ length: erin.g.hero_count() }, (_, k) => k).find((k) => erin.g.hero_ball(k) >= 0); document.querySelectorAll('article')[i].scrollIntoView({ block: 'center' }); });
await shot('ball_on_row');

// ----- the league and the tower
await load(1600);
await tab('Gyms');
await press('Battle', '.tower');
await wait(300);
await shot('w_ready_tower');
await press('Battle!', '.window');
await wait(500);
check('the tower fights', await state(() => erin.g.in_tower()));
await press('Leave');
await ask(() => { const d = JSON.parse(erin.g.save_json()); d.gyms_done = d.gyms_done.map((_, r) => (r === 0 ? 255 : 0)); erin.g.load_json(JSON.stringify(d)); erin.s.window = { kind: 'ready', region: 0, who: 8 }; erin.refresh(); });
await wait(300);
await shot('w_ready_league');
await ask(() => (erin.s.window = null));

// ----- ascending
await load(1600);
await tab('Ascend');
await press('Ascend For');
await wait(200);
await press('Ascend', '.window .foot');
await wait(300);
check('back at the start with points', await state(() => erin.g.zone() === erin.g.start_zone() && erin.g.points() > 0 && erin.s.window?.kind === 'partner'));
await press('Pikachu', '.window');
await load(1600);
await ask(() => { const d = JSON.parse(erin.g.save_json()); d.bp = 1000; d.items[3] = 0; d.skipped = 0; erin.g.load_json(JSON.stringify(d)); for (let k = 0; k < 10; k++) erin.g.buy_item(3, 1); erin.refresh(); });
await tab('Ascend');
await ask(() => [...document.querySelectorAll('.item')][3].scrollIntoView({ block: 'center' }));
await shot('max_repel');
await press('Ascend For');
await wait(200);
await shot('w_ascend_repel');
await press('Ascend', '.window .foot');
await wait(400);
await press('Pikachu', '.window');
check('a Max Repel starts at zone 501 with its monsters', await state(() => erin.g.zone() === 501 && erin.g.hero_count() > 20 && erin.g.gold() > 0));
await shot('repel_start');
await tab('Ascend');
await shot('repel_wait');

// ----- saving, the old game's save, and playing without internet
await load(330);
await ask(() => erin.save());
await page.reload({ waitUntil: 'load' });
await page.waitForFunction(() => window.erin);
check('the save survives closing', (await state(() => erin.g.highest_zone())) >= 330);
await wait(300);
await ask(() => (erin.s.window = { kind: 'days' }));
await wait(400);
await shot('w_days');
await ask(() => { erin.g.add_gold(1e300); erin.refresh(); });
await press('Go Back', '.window .card');
await press('Sure?', '.window .card');
check('an earlier day comes back', await state(() => erin.g.gold() < 1e299 && erin.s.window === null));
const old = readFileSync(new URL('./saves/z4000.json', import.meta.url), 'utf8');
await ask(async (game) => {
  // What the first version of the game left behind in the browser
  await new Promise((ok, no) => {
    const r = indexedDB.open('/userfs', 21);
    r.onupgradeneeded = () => r.result.createObjectStore('FILE_DATA').createIndex('timestamp', 'timestamp', { unique: false });
    r.onsuccess = () => {
      const t = r.result.transaction('FILE_DATA', 'readwrite');
      t.objectStore('FILE_DATA').put({ timestamp: new Date(), mode: 33206, contents: new TextEncoder().encode(JSON.stringify({ game, saved_at: Date.now() / 1000 - 7200, name: 'Kevin', hints: ['party'] })) }, "/userfs/godot/app_userdata/Erin's First Incremental/save.json");
      t.oncomplete = () => (r.result.close(), ok());
    };
    r.onerror = no;
  });
  erin.save = null;
  indexedDB.deleteDatabase('erins-first-incremental-app');
}, old);
const client = await page.createCDPSession();
await page.evaluateOnNewDocument(() => { if (!sessionStorage.moved) { sessionStorage.moved = 1; localStorage.removeItem('erin.save'); const o = indexedDB.deleteDatabase('erins-first-incremental-app'); void o; } });
await page.reload({ waitUntil: 'load' });
await page.waitForFunction(() => window.erin, { timeout: 20000 });
await wait(500);
check(`the old game's save comes over (zone ${await state(() => erin.g.highest_zone())}, ${await state(() => erin.s.name)})`, await state(() => erin.g.highest_zone() >= 4000 && erin.s.name === 'Kevin'));
await shot('moved');
// Someone who played on in the old game after this one started: asked once, and the choice can be undone
await ask(() => { localStorage.removeItem('erin.old.seen'); const d = JSON.parse(erin.g.save_json()); d.highest = d.zone = 41; d.best_ever = 41; d.battle = null; d.monster = null; erin.g.load_json(JSON.stringify(d)); erin.save(); });
await page.reload({ waitUntil: 'load' });
await page.waitForFunction(() => window.erin?.s.window?.kind === 'twosaves', { timeout: 20000 }).catch(() => note('it does not ask about two saves'));
await shot('w_two_saves');
await press('Play This One', '.window .old');
await wait(300);
check('the old save was chosen', await state(() => erin.g.highest_zone() >= 4000));
await page.reload({ waitUntil: 'load' });
await page.waitForFunction(() => window.erin, { timeout: 20000 });
await wait(800);
check('and it is not asked again', await state(() => erin.s.window?.kind !== 'twosaves' && erin.g.highest_zone() >= 4000));
if (await state(() => 'serviceWorker' in navigator)) {
  await page.waitForFunction(() => navigator.serviceWorker.controller || navigator.serviceWorker.ready.then(() => true), { timeout: 20000 });
  await wait(1500);
  online = false;
  await client.send('Network.clearBrowserCache');
  await page.reload({ waitUntil: 'load' });
  await page.waitForFunction(() => window.erin && document.querySelector('.phone'), { timeout: 20000 }).catch(() => note('it does not open without internet'));
  check('it opens without internet', await state(() => !!window.erin && erin.g.highest_zone() >= 4000).catch(() => false));
  await wait(500);
  await page.screenshot({ path: join(shots, 'offline.png') });
}

console.log(wrong.length ? `${wrong.length} things are wrong` : 'done, nothing is wrong');
await browser.close();
server.close();
process.exit(wrong.length ? 1 : 0);
