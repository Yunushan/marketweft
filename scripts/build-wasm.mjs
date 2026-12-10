import { execFileSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const options = { cwd: root, encoding: 'utf8' };
const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps', '--locked'], options));
const target = 'wasm32-unknown-unknown';
// Use source file names in panic locations so Windows and Linux builds have the same bytes.
execFileSync('cargo', ['rustc', '--locked', '--release', '--lib', '-p', 'marketweft-core', '--target', target,
  '--', '--remap-path-prefix=crates/core/src='], {
  ...options, stdio: 'inherit',
});
const filename = 'marketweft_core.wasm';
const asset = join(root, 'apps', 'terminal', 'public', filename);
mkdirSync(dirname(asset), { recursive: true });
copyFileSync(join(metadata.target_directory, target, 'release', filename), asset);
chmodSync(asset, 0o644);
console.log('Updated apps/terminal/public/' + filename);
