/** Coins, numbers and sparks that fly over the stage. They are plain elements that remove themselves. */
let layer: HTMLElement | null = null;
let purse: HTMLElement | null = null;
const rows = new Map<number, HTMLElement>();

export const stageLayer = (el: HTMLElement) => ((layer = el), { destroy: () => (layer = null) });
export const goldPlace = (el: HTMLElement) => ((purse = el), { destroy: () => (purse = null) });
export const monsterRow = (el: HTMLElement, n: number) => (rows.set(n, el), { destroy: () => rows.get(n) === el && rows.delete(n) });

const calm = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const rand = (a: number, b: number) => a + Math.random() * (b - a);

function make(kind: string, x: number, y: number, text = '') {
  if (!layer || document.hidden || layer.childElementCount > 60) return null;
  const el = document.createElement('div');
  el.className = kind;
  el.textContent = text;
  el.style.left = `${x}px`;
  el.style.top = `${y}px`;
  layer.append(el);
  return el;
}

/** x and y from 0 to 1 over the stage. */
export function float(text: string, x: number, y: number, colour: string, px: number) {
  if (!layer) return;
  const el = make('float', layer.clientWidth * x, layer.clientHeight * y, text);
  if (!el) return;
  el.style.color = colour;
  el.style.fontSize = `${px}px`;
  el.animate([{ transform: 'translate(-50%,-50%)', opacity: 1 }, { opacity: 1, offset: 0.3 }, { transform: 'translate(-50%,calc(-50% - 56px))', opacity: 0 }], { duration: 900, easing: 'ease-out' }).onfinish = () => el.remove();
}

export function coins(gold: string, big: boolean) {
  if (!layer) return;
  float(`+${gold}`, 0.5, 0.52, '#ffcc33', 19);
  if (!purse || calm()) return;
  const at = layer.getBoundingClientRect();
  const to = purse.getBoundingClientRect();
  const [x, y] = [layer.clientWidth * 0.5, layer.clientHeight * 0.62];
  const [tx, ty] = [to.left + to.width / 2 - at.left - x, to.top + to.height / 2 - at.top - y];
  for (let i = 0; i < (big ? 9 : 4); i++) {
    const el = make('coin', x, y);
    if (!el) return;
    const hop = `translate(${rand(-70, 70)}px,${rand(-55, -12)}px)`;
    el.animate([{ transform: 'translate(0,0)', easing: 'ease-out' }, { transform: hop, offset: 0.3 }, { transform: hop, offset: 0.42, easing: 'ease-in' }, { transform: `translate(${tx}px,${ty}px)` }],
      { duration: 800 + i * 30 }).onfinish = () => el.remove();
  }
}

/** A critical hit: the monster's row lights up, and a strong one makes sparks. */
export function critical(n: number, share: number, flinch: () => void) {
  rows.get(n)?.animate([{ filter: 'brightness(1.12) saturate(1.7)' }, { filter: 'none' }], { duration: 600 });
  if (share < 0.1 || !layer || calm()) return;
  flinch();
  const [x, y] = [layer.clientWidth * rand(0.42, 0.58), layer.clientHeight * rand(0.45, 0.65)];
  for (let i = 0; i < 6; i++) {
    const el = make('spark', x, y);
    const a = Math.random() * Math.PI * 2;
    const d = rand(18, 44);
    if (el) el.animate([{ transform: 'none', opacity: 1 }, { transform: `translate(${Math.cos(a) * d}px,${Math.sin(a) * d}px)`, opacity: 0 }], 260).onfinish = () => el.remove();
  }
}

export const flash = (n: number) => rows.get(n)?.animate([{ filter: 'brightness(1.9)' }, { filter: 'none' }], 1200);
