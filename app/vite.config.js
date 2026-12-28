import { svelte } from '@sveltejs/vite-plugin-svelte';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { defineConfig } from 'vite';

/** Writes sw.js: the list of every file the game needs, so the phone keeps them and the game opens without internet. */
function offline() {
  let out = 'dist';
  return {
    name: 'offline',
    apply: 'build',
    configResolved(c) { out = join(c.root, c.build.outDir); },
    closeBundle() {
      const walk = (d) => readdirSync(d).flatMap((f) => (statSync(join(d, f)).isDirectory() ? walk(join(d, f)) : [join(d, f)]));
      const files = walk(out).map((f) => relative(out, f).replaceAll('\\', '/')).filter((f) => !/^(pics|shiny|open)\/|^sw\.js$/.test(f)).sort();
      const hash = createHash('sha256');
      files.forEach((f) => hash.update(f).update(readFileSync(join(out, f))));
      const text = readFileSync(new URL('./src/sw.js', import.meta.url), 'utf8');
      writeFileSync(join(out, 'sw.js'), text.replace('__VERSION__', hash.digest('hex').slice(0, 12)).replace('__FILES__', JSON.stringify(['./', ...files])));
    },
  };
}

export default defineConfig({
  base: './',
  plugins: [svelte(), offline()],
  build: { target: 'es2022', assetsInlineLimit: 0, chunkSizeWarningLimit: 900 },
});
