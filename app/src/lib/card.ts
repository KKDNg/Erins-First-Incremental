import { darken, mix } from './colour';
import { creature } from './pics';
import { CHAMPION, g, list, num, s } from './state.svelte';
import { capital, longTime, names } from './text';

/** Everything on the Trainer Card. */
export function facts() {
  const st = g.statistics() as any;
  const party = list(g.party()).map((i) => g.hero_number(i));
  const t = g.partner_type();
  return {
    name: s.name, tint: t >= 0 ? g.type_colour(t) : '#5c7fc9', party, face: g.partner() || party[0] || 0,
    champion: names(Array.from({ length: g.region_count() }, (_, r) => r).filter((r) => g.has_badge(r, CHAMPION)).map((r) => g.region_name(r))),
    lines: [['Best Zone', num(st.best)], ['Pokédex', `${num(g.registered())} Of 1,025`], ['Badges And Ribbons', num(st.badges)], ['Shinies Found', num(st.shinies)],
      ['Battle Tower', `Floor ${num(g.tower_floors())}`], ['Ascensions', num(st.ascensions)], ['Medals', num(g.medal_count())], ['Time Played', capital(longTime(st.seconds))]] as [string, string][],
  };
}

const load = (src: string) => new Promise<HTMLImageElement | null>((ok) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => ok(null); i.src = src; });

/** The same card as a picture to keep or share. */
export async function picture(): Promise<File | null> {
  const f = facts();
  await document.fonts.ready;
  const c = document.createElement('canvas');
  [c.width, c.height] = [1200, 860];
  const x = c.getContext('2d')!;
  const text = (t: string, px: number, at: [number, number], colour: string, align: CanvasTextAlign = 'left', weight = 700) => { x.font = `${weight} ${px}px Nunito, sans-serif`; x.fillStyle = colour; x.textAlign = align; x.fillText(t, ...at); };
  const box = (l: number, t: number, w: number, h: number, r: number, fill: string, edge: string, line: number) => { x.beginPath(); x.roundRect(l, t, w, h, r); x.fillStyle = fill; x.fill(); x.lineWidth = line; x.strokeStyle = edge; x.stroke(); };
  const draw = async (n: number, l: number, t: number, px: number) => { const i = await load(creature(n, g.is_shiny(n))); if (i) { const k = Math.min(px / i.width, px / i.height); x.drawImage(i, l + (px - i.width * k) / 2, t + (px - i.height * k) / 2, i.width * k, i.height * k); } };
  const deep = darken(f.tint, 0.5);
  box(9, 9, 1182, 842, 44, mix(f.tint, '#fff8e4', 0.72), darken(f.tint, 0.25), 18);
  text('Trainer Card', 44, [54, 82], deep, 'left', 800);
  text("Erin's First Incremental", 30, [1146, 80], deep, 'right');
  text(f.name, 68, [54, 168], '#3b2410', 'left', 800);
  f.lines.forEach(([k, v], i) => { text(k, 34, [54, 232 + i * 47], '#6f4f2b'); text(v, 34, [720, 232 + i * 47], '#3b2410', 'right'); });
  if (f.face) await draw(f.face, 760, 130, 390);
  for (let k = 0; k < 6; k++) { box(54 + k * 184, 602, 168, 150, 24, '#ffffff8c', darken(f.tint, 0.15), 5); if (f.party[k]) await draw(f.party[k], 68 + k * 184, 608, 138); }
  text(f.champion ? `Champion Of ${f.champion}` : 'On The Way To The First Champion', 32, [600, 812], deep, 'center', 800);
  const blob = await new Promise<Blob | null>((ok) => c.toBlob(ok, 'image/png'));
  return blob && new File([blob], 'Trainer Card.png', { type: 'image/png' });
}
