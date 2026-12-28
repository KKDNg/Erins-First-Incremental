// Makes the app icon (a crown over an island) and the pictures an iPhone shows while the app opens.
// Run in app/: node ../tools/icons.mjs
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
const puppeteer = createRequire(new URL('../app/', import.meta.url))('puppeteer-core');
const at = (p) => new URL(`../${p}`, import.meta.url);
const data = (p, type) => `data:${type};base64,${readFileSync(at(p)).toString('base64')}`;
const crown = `<svg viewBox="0 0 100 80"><path d="M8 66 2 20l24 20L50 4l24 36 24-20-6 46Z" fill="#ffd23e" stroke="#8a5200" stroke-width="5" stroke-linejoin="round"/><path d="M9 62h82l-2 14H11Z" fill="#f0a812" stroke="#8a5200" stroke-width="5" stroke-linejoin="round"/><circle cx="50" cy="46" r="7" fill="#7a3fd0"/><circle cx="26" cy="51" r="5" fill="#2f9fe0"/><circle cx="74" cy="51" r="5" fill="#e0483a"/></svg>`;
const font = data('app/node_modules/@fontsource/nunito/files/nunito-latin-800-normal.woff2', 'font/woff2');
// Every iPhone since the 8: points across, points down, pixels for each
export const PHONES = [[375, 667, 2], [414, 896, 2], [375, 812, 3], [390, 844, 3], [393, 852, 3], [402, 874, 3], [414, 896, 3], [420, 912, 3], [428, 926, 3], [430, 932, 3], [440, 956, 3]];
const scene = (size) => `<div class="scene" style="width:${size}px;height:${size}px"><i class="sun"></i><i class="water"></i><i class="ground"></i><i class="light"></i>${crown}</div>`;
const css = `@font-face{font-family:N;font-weight:800;src:url(${font})}*{margin:0;box-sizing:border-box}
  .scene{position:relative;overflow:hidden;background:linear-gradient(#5a37a8,#a45fd0 48%,#ffb46b 72%)}
  .scene>*{position:absolute}.sun{left:15%;top:8%;width:70%;height:70%;border-radius:50%;background:radial-gradient(#ffe9a8 30%,#ffd16a88 55%,transparent 70%)}
  .water{left:0;right:0;bottom:0;height:30%;background:#2f7fc4}.ground{left:4%;width:92%;bottom:-10%;height:44%;border-radius:50%;background:#4aa53a;box-shadow:0 -.5vmin 0 #7bd05a}
  .light{left:18%;width:64%;bottom:2%;height:25%;border-radius:50%;background:#7fcf5c}.scene svg{left:19%;width:62%;top:22%;height:56%;overflow:visible;filter:drop-shadow(0 2vmin 1.5vmin #0006)}
  .open{display:grid;place-content:center;justify-items:center;gap:26px;height:100vh;background:#160e08;font:800 25px N;color:#fbe7b8}.open .scene{border-radius:30px;border:4px solid #d99a00}`;
const b = await puppeteer.launch({ executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', args: ['--no-sandbox'] });
const page = await b.newPage();
async function shot(html, w, h, scale, file) {
  await page.setViewport({ width: w, height: h, deviceScaleFactor: scale });
  await page.setContent(`<style>${css}</style>${html}`);
  await page.evaluate(() => Promise.all([document.fonts.ready, ...[...document.images].map((i) => i.decode())]));
  writeFileSync(at(`app/public/${file}`), await page.screenshot());
}
for (const size of [180, 192, 512]) await shot(scene(size), size, size, 1, `icon-${size}.png`);
mkdirSync(at('app/public/open'), { recursive: true });
for (const [w, h, scale] of PHONES) await shot(`<div class="open">${scene(150)}<div>Erin's First Incremental</div></div>`, w, h, scale, `open/${w * scale}x${h * scale}.png`);
await b.close();
console.log(PHONES.map(([w, h, s]) => `    <link rel="apple-touch-startup-image" media="(device-width: ${w}px) and (device-height: ${h}px) and (-webkit-device-pixel-ratio: ${s}) and (orientation: portrait)" href="./open/${w * s}x${h * s}.png" />`).join('\n'));
