import '@fontsource/nunito/latin-600.css';
import '@fontsource/nunito/latin-700.css';
import '@fontsource/nunito/latin-800.css';
import './app.css';
import { mount } from 'svelte';
import { begin } from './lib/loop';
import { load } from './lib/save';

const root = document.getElementById('app')!;
try {
  // The game itself is loaded by lib/state (WebAssembly) before anything here runs.
  const { default: App } = await import('./App.svelte');
  await load();
  root.replaceChildren();
  mount(App, { target: root });
  begin();
} catch (e) {
  console.error(e);
  root.textContent = 'The game could not start. Please close it and open it again.';
}
if ('serviceWorker' in navigator && import.meta.env.PROD) import('./lib/offline').then((o) => o.start());
