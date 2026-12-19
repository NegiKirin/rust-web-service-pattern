import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const template = fileURLToPath(new URL('../../template/', import.meta.url));

test('cargo lint-arch checks colocated unit test suite paths', (t) => {
  const cwd = mkdtempSync(join(tmpdir(), 'rust-test-layout-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  for (const path of ['.cargo/config.toml', 'tools/xtask/Cargo.toml', 'tools/xtask/Cargo.lock', 'tools/xtask/src/main.rs']) {
    mkdirSync(dirname(join(cwd, path)), { recursive: true });
    copyFileSync(join(template, path), join(cwd, path));
  }
  const write = (path, content = '') => {
    mkdirSync(dirname(join(cwd, path)), { recursive: true });
    writeFileSync(join(cwd, path), content);
  };
  write('bin/ast-grep', '#!/bin/sh\nexit 0\n');
  const { error: chmodError, status } = spawnSync('chmod', ['+x', join(cwd, 'bin/ast-grep')]);
  if (chmodError) throw chmodError;
  assert.equal(status, 0);
  const lint = () => {
    const result = spawnSync('cargo', ['lint-arch'], {
      cwd,
      encoding: 'utf8',
      env: { ...process.env, CARGO_NET_OFFLINE: 'true', PATH: `${join(cwd, 'bin')}${delimiter}${process.env.PATH}` },
    });
    if (result.error) throw result.error;
    return result;
  };

  write('src/routes/health.rs');
  write('src/routes/health_tests/mod.rs');
  write('src/routes/health_tests/readiness.rs');
  write('src/config.rs');
  write('src/config_tests.rs');
  write('tests/unpaired_tests/tests/mod.rs');
  const valid = lint();
  assert.equal(valid.status, 0, valid.stderr);

  write('src/routes/health_tests/tests/mod.rs');
  write('src/orphan_tests.rs');
  write('src/routes/missing_tests/mod.rs');
  write('src/missing.rs'); // A module in a different directory does not count.
  const invalid = lint();
  assert.equal(invalid.status, 1, invalid.stderr);
  assert.match(invalid.stderr, /health_tests[/\\]tests[/\\]mod\.rs/);
  assert.match(invalid.stderr, /orphan_tests\.rs.*orphan\.rs/);
  assert.match(invalid.stderr, /missing_tests.*missing\.rs/);
});
