import { g, refresh, s } from './state.svelte';
import { timeAway } from './events';
import { toast } from './toast';

/** The same text the old game saves: {"game": the rules' own save, "saved_at": seconds, "name", "hints"}. */
const KEY = 'erin.save';
const UNDO = 'erin.save.undo';
const seconds = () => Date.now() / 1000;

export const saveText = () => JSON.stringify({ game: g.save_json(), saved_at: seconds(), name: s.name, hints: s.hints });

let db: Promise<IDBDatabase> | null = null;
/** A second copy, in case the phone clears the first. */
function store<T>(mode: IDBTransactionMode, what: (o: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  db ??= new Promise((ok, no) => {
    const r = indexedDB.open('erins-first-incremental-app', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('saves');
    r.onsuccess = () => ok(r.result);
    r.onerror = () => no(r.error);
  });
  return db.then((d) => new Promise<T>((ok, no) => {
    const r = what(d.transaction('saves', mode).objectStore('saves'));
    r.onsuccess = () => ok(r.result);
    r.onerror = () => no(r.error);
  }));
}

let broken = false; // a save that could not be read is never overwritten
export function save() {
  if (broken) return;
  const text = saveText();
  try { localStorage.setItem(KEY, text); } catch { /* full or not allowed: the second copy has it */ }
  store('readwrite', (o) => o.put(text, KEY)).catch(() => {});
}

type Save = { game: string; saved_at?: number; name?: string; hints?: string[] };
function read(text: unknown): Save | null {
  try {
    const d = JSON.parse(String(text));
    const inner = JSON.parse(d.game);
    return 'version' in inner && 'highest' in inner ? d : null;
  } catch {
    return null;
  }
}

/** Load a save and play the time since then. */
export function loadText(text: string): boolean {
  const d = read(text);
  if (!d || !g.load_json(d.game)) return false;
  s.name = String(d.name ?? s.name).slice(0, 14);
  s.hints = d.hints ?? [];
  s.region = g.region();
  timeAway(seconds() - Number(d.saved_at ?? seconds()));
  s.monster++;
  refresh();
  return true;
}

/** Saves of the old game (in Godot), which lived at the same address: a small file system inside IndexedDB. */
async function oldGame(): Promise<string | null> {
  try {
    const all = (await indexedDB.databases?.()) ?? [];
    const name = all.map((d) => d.name).find((n) => n === '/userfs');
    if (!name) return null;
    const d = await new Promise<IDBDatabase>((ok, no) => {
      const r = indexedDB.open(name);
      r.onsuccess = () => ok(r.result);
      r.onerror = () => no(r.error);
    });
    try {
      const files = d.transaction('FILE_DATA').objectStore('FILE_DATA');
      const get = <T>(r: IDBRequest<T>) => new Promise<T>((ok, no) => ((r.onsuccess = () => ok(r.result)), (r.onerror = () => no(r.error))));
      const keys = (await get(files.getAllKeys())).map(String).filter((k) => k.endsWith('/save.json'));
      const found: { text: string; at: number }[] = [];
      for (const k of keys) {
        const f = await get(d.transaction('FILE_DATA').objectStore('FILE_DATA').get(k));
        const text = new TextDecoder().decode(f?.contents);
        const save = read(text);
        if (save) found.push({ text, at: Number(save.saved_at ?? 0) });
      }
      return found.sort((a, b) => b.at - a.at)[0]?.text ?? null;
    } finally {
      d.close();
    }
  } catch {
    return null;
  }
}

export async function load() {
  const copies = [localStorage.getItem(KEY), await store('readonly', (o) => o.get(KEY)).catch(() => null)].filter(Boolean) as string[];
  const best = copies.map((text) => ({ text, d: read(text) })).filter((x) => x.d).sort((a, b) => Number(b.d!.saved_at) - Number(a.d!.saved_at));
  for (const { text } of best) if (loadText(text)) return after();
  if (copies.length) {
    // Something is there that this version cannot read. Put it aside instead of writing over it.
    try { localStorage.setItem('erin.save.unreadable', copies[0]); } catch { broken = true; }
  }
  const old = await oldGame();
  if (old && loadText(old)) {
    toast('Your game came over from the old version. Welcome to the new screen!', 7);
    save();
  }
  after();
}

function after() {
  g.stir_random((Math.random() * 2 ** 31) | 0);
  navigator.storage?.persist?.().catch(() => {});
  if (g.partner() === 0) s.window = { kind: 'partner' };
}

// ----- starting over, and a file to keep -----

export const canUndo = () => localStorage.getItem(UNDO) !== null;
export function startOver() {
  localStorage.setItem(UNDO, saveText());
  g.reset();
  s.hints = [];
  s.region = 0;
  s.page = 'monsters';
  s.monster++;
  refresh();
  save();
  s.window = { kind: 'partner' };
  toast('A new journey begins! Options can undo this once.', 5);
}
export function undoStartOver() {
  const text = localStorage.getItem(UNDO);
  const here = saveText();
  if (!text || !loadText(text)) return;
  localStorage.setItem(UNDO, here);
  save();
  s.window = null;
  toast('Your earlier game is back.', 4);
}

export async function hand(file: File) {
  const phone = navigator.maxTouchPoints > 1 && navigator.canShare?.({ files: [file] });
  if (phone) {
    try { await navigator.share({ files: [file] }); return; } catch (e) { if ((e as Error).name === 'AbortError') return; }
  }
  const a = document.createElement('a');
  a.href = URL.createObjectURL(file);
  a.download = file.name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
}

export const backUp = () => hand(new File([saveText()], `Erins First Incremental ${new Date().toISOString().slice(0, 10)}.json`, { type: 'application/json' }));
export async function restore(file: File) {
  const text = await file.text();
  if (!read(text)) return toast('That file is not a backup of this game.', 4);
  localStorage.setItem(UNDO, saveText());
  if (!loadText(text)) return toast('That backup could not be read.', 4);
  save();
  s.window = null;
  toast('Your backup is loaded. Options can undo this once.', 5);
}
