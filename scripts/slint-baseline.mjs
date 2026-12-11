import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const html = readFileSync(resolve(root, 'ui/index.html'), 'utf8');
const css = readFileSync(resolve(root, 'ui/styles.css'), 'utf8');
const js = readFileSync(resolve(root, 'ui/app.js'), 'utf8');

const pages = [...html.matchAll(/data-page=["']([^"']+)["']/g)].map(([, page]) => page);
const cssVariables = [...css.matchAll(/--([a-zA-Z0-9_-]+)\s*:/g)].map(([, name]) => name);
const commands = [...new Set([...js.matchAll(/\.invoke\(\s*["']([^"']+)["']/g)].map(([, name]) => name))].sort();
const events = [...new Set([...js.matchAll(/(?:listen|emit)\(\s*["']([^"']+)["']/g)].map(([, name]) => name))].sort();
const fonts = [...new Set([...css.matchAll(/url\(([^)]+\.(?:woff2|woff|ttf|otf))\)/gi)].map(([, name]) => name))].sort();

const baseline = {
  generatedAt: new Date().toISOString(),
  source: 'ui/index.html, ui/styles.css, ui/app.js',
  pages,
  cssVariables: [...new Set(cssVariables)].sort(),
  commands,
  events,
  fonts,
};

const out = resolve(root, 'docs/slint-baseline.json');
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, `${JSON.stringify(baseline, null, 2)}\n`);
console.log(`Wrote ${out}: ${pages.length} pages, ${commands.length} commands, ${events.length} events`);
