import { spawn } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const cwd = resolve(root, 'dioxus-ui');
const env = {
  ...process.env,
  IP: process.env.IP || '0.0.0.0',
  PORT: process.env.PORT || '8080',
  DIOXUS_DEVSERVER_IP: process.env.DIOXUS_DEVSERVER_IP || '0.0.0.0',
  DIOXUS_DEVSERVER_PORT: process.env.DIOXUS_DEVSERVER_PORT || '8080',
};

const child = spawn('dx', [
  'serve',
  '--platform', 'web',
  '--package', 'bunt-dioxus-ui',
  '--port', env.PORT,
], {
  cwd,
  env,
  stdio: 'inherit',
  shell: process.platform === 'win32',
});

const forwardSignal = (signal) => {
  if (!child.killed) child.kill(signal);
};
process.once('SIGINT', () => forwardSignal('SIGINT'));
process.once('SIGTERM', () => forwardSignal('SIGTERM'));
child.once('exit', (code, signal) => {
  if (signal) process.kill(process.pid, signal);
  else process.exit(code ?? 1);
});
