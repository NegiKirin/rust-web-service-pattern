import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const template = fileURLToPath(new URL('../../template/', import.meta.url));

test('cargo lint enforces 800 physical lines in src and tests without changing lint-arch', (t) => {
  const cwd = mkdtempSync(join(tmpdir(), 'rust-lint-test-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  for (const path of ['src', 'tests/nested', 'bin']) mkdirSync(join(cwd, path), { recursive: true });
  cpSync(join(template, '.cargo'), join(cwd, '.cargo'), { recursive: true });
  cpSync(join(template, 'tools/xtask'), join(cwd, 'tools/xtask'), { recursive: true });
  writeFileSync(join(cwd, 'Cargo.toml'), '[package]\nname = "lint-fixture"\nversion = "0.1.0"\nedition = "2021"\n');
  writeFileSync(join(cwd, 'Cargo.lock'), 'version = 3\n\n[[package]]\nname = "lint-fixture"\nversion = "0.1.0"\n');
  writeFileSync(join(cwd, 'bin/ast-grep'), '#!/bin/sh\nexit 0\n', { mode: 0o755 });
  writeFileSync(join(cwd, 'tests/ignored.txt'), '\n'.repeat(801));
  writeFileSync(join(cwd, 'tools/ignored.rs'), '\n'.repeat(801));

  const run = (alias) => {
    const result = spawnSync('cargo', [alias], {
      cwd,
      encoding: 'utf8',
      env: { ...process.env, PATH: `${join(cwd, 'bin')}${delimiter}${process.env.PATH}` },
    });
    if (result.error) throw result.error;
    return result;
  };
  writeFileSync(join(cwd, 'src/lib.rs'), '// comment\r\n\r\n'.repeat(400));
  writeFileSync(join(cwd, 'tests/nested/fixture.rs'), '\n'.repeat(799) + '// no final newline');
  const boundary = run('lint');
  assert.equal(boundary.status, 0, boundary.stderr);

  writeFileSync(join(cwd, 'src/lib.rs'), '\n'.repeat(800) + '// extra\n');
  writeFileSync(join(cwd, 'tests/nested/fixture.rs'), '\n'.repeat(800) + '// extra');
  const lint = run('lint');
  assert.equal(lint.status, 1, lint.stderr);
  assert.match(lint.stderr, /src[/\\]lib\.rs: 801 lines \(limit: 800\)/);
  assert.match(lint.stderr, /tests[/\\]nested[/\\]fixture\.rs: 801 lines \(limit: 800\)/);

  const architecture = run('lint-arch');
  assert.equal(architecture.status, 0, architecture.stderr);
  assert.doesNotMatch(architecture.stderr, /limit: 800/);
});
