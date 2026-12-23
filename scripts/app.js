import { spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

const windows = process.platform === 'win32';
const binary = resolve('src-tauri', 'target', 'release', windows ? 'r-clipboard.exe' : 'r-clipboard');

async function start() {
  const child = spawn(binary, ['--daemon'], {
    detached: true,
    stdio: 'ignore',
    windowsHide: true,
  });
  await once(child, 'spawn');
  child.unref();
}

async function stop() {
  // A different checkout may own the single running instance.
  if (windows) {
    const result = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `
      $apps = Get-Process -Name r-clipboard -ErrorAction SilentlyContinue |
        Where-Object { $_.SessionId -eq (Get-Process -Id $PID).SessionId }
      $ErrorActionPreference = 'Stop'
      foreach ($app in $apps) {
        $app.Kill()
        if (!$app.WaitForExit(5000)) { throw 'Timed out stopping r-clipboard' }
      }
    `], { stdio: 'inherit' });
    if (result.error) throw result.error;
    if (result.status !== 0) throw new Error('Could not stop r-clipboard');
    return;
  }

  const args = ['-u', String(process.getuid()), '-x', 'r-clipboard'];
  function matches(command) {
    const result = spawnSync(command, args, { stdio: ['ignore', 'ignore', 'inherit'] });
    if (result.error) throw result.error;
    if (result.status === 1) return false;
    if (result.status !== 0) throw new Error(command + ' failed');
    return true;
  }
  if (!matches('pkill')) return;
  for (let i = 0; i < 50; i++) {
    await delay(100);
    if (!matches('pgrep')) return;
  }
  throw new Error('Timed out stopping r-clipboard');
}

try {
  switch (process.argv[2]) {
    case 'start': await start(); break;
    case 'stop': await stop(); break;
    // Windows locks the executable while it is running.
    case 'prebuild': if (windows) await stop(); break;
    default: throw new Error('Expected start, stop or prebuild');
  }
} catch (error) {
  console.error(error.code === 'ENOENT' && error.path === binary
    ? 'Release binary missing. Run npm run deploy first.'
    : error.message);
  process.exitCode = 1;
}
