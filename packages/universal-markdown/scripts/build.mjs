// Builds `crates/umd-core` to WebAssembly with TypeScript bindings into `dist/`,
// then adds the stylesheet and fonts built by `packages/reference-css`.
//
// Usage: node scripts/build.mjs [--dev]

import { execFileSync } from 'node:child_process';
import { cpSync, readFileSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const crate = `${root}../../crates/umd-core`;
const output = `${root}dist`;
const profile = process.argv.includes('--dev') ? '--dev' : '--release';

// The npm package and the crate are released with the same version.
const { version } = JSON.parse(readFileSync(`${root}package.json`, 'utf8'));
const crateVersion = /^version = "(.+)"$/m.exec(
  readFileSync(`${crate}/Cargo.toml`, 'utf8')
)?.[1];
if (version !== crateVersion) {
  throw new Error(
    `Version mismatch: package.json is ${version}, crates/umd-core/Cargo.toml is ${crateVersion}`
  );
}

rmSync(output, { recursive: true, force: true });
execFileSync(
  'wasm-pack',
  [
    'build',
    crate,
    '--target',
    'web',
    profile,
    '--out-dir',
    output,
    '--out-name',
    'umd',
    '--no-pack'
  ],
  { cwd: root, stdio: 'inherit' }
);
// wasm-pack ignores everything it emits, which would also empty the npm tarball.
rmSync(`${output}/.gitignore`, { force: true });

cpSync(`${root}../reference-css/dist`, output, { recursive: true });
