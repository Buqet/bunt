import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const source = resolve(root, 'ui');
const dioxusRoot = resolve(root, 'dioxus-ui');
const destination = resolve(dioxusRoot, 'public/legacy');
const bodyFile = resolve(destination, 'body.html');
const componentFile = resolve(dioxusRoot, 'src/legacy.rs');

rmSync(destination, { recursive: true, force: true });
mkdirSync(destination, { recursive: true });
cpSync(source, destination, { recursive: true });

const index = readFileSync(resolve(source, 'index.html'), 'utf8');
const body = index.match(/<body[^>]*>([\s\S]*?)<\/body>/i)?.[1];
if (!body) throw new Error('Could not extract <body> from ui/index.html');
const markup = body.replace(/\s*<script\b[^>]*\bsrc=["'][^"']*["'][^>]*><\/script>\s*/gi, '\n');
writeFileSync(bodyFile, markup, 'utf8');

const translated = spawnSync('dx', [
  'translate', '--file', bodyFile, '--component', '--output', componentFile,
], { cwd: dioxusRoot, encoding: 'utf8' });
if (translated.error) throw translated.error;
if (translated.status !== 0) {
  process.stderr.write(translated.stdout || '');
  process.stderr.write(translated.stderr || '');
  throw new Error(`dx translate exited with status ${translated.status}`);
}

let component = readFileSync(componentFile, 'utf8');
component = component.replace(/\bfn\s+component\s*\(/, 'pub fn app_markup(');
// dx 0.7.3 emits `})` instead of `}` at the end of generated rsx! blocks.
component = component.replace(/^(\s*)\}\)$/gm, '$1}');
// Dioxus 0.7's generated SVG element set does not expose aria-hidden.
component = component.replace(/\baria_hidden\s*:\s*"[^"]*",?/g, '');
component = component.replace(/[ \t]+$/gm, '').trimEnd() + '\n';
writeFileSync(componentFile, `// Generated from ui/index.html by scripts/sync-dioxus-assets.mjs. Do not edit by hand.\nuse dioxus::prelude::*;\n\n${component}`, 'utf8');
console.log(`Synced legacy assets and translated ${body.length} HTML characters to ${componentFile}`);
