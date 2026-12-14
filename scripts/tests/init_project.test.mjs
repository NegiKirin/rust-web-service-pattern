import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const cli = fileURLToPath(new URL('../init_project.mjs', import.meta.url));
const source = fileURLToPath(new URL('../../templates/rust-http-example-server/', import.meta.url));

function fixture(t) {
  const cwd = mkdtempSync(join(tmpdir(), 'rust-init-test-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  return cwd;
}

function run(cwd, ...args) {
  return invoke(cwd, cli, ['--name', 'billing-api', ...args]);
}

function invoke(cwd, script, args) {
  const result = spawnSync(process.execPath, [script, ...args], { cwd, encoding: 'utf8' });
  if (result.error) throw result.error;
  return result;
}

function plan(result) {
  assert.equal(result.status, 0, result.stderr);
  const id = result.stdout.match(/^PLAN_ID ([a-f0-9]{64})$/m)?.[1];
  assert.ok(id, result.stdout);
  return id;
}

test('preview and apply require a valid explicit project name', (t) => {
  const cwd = fixture(t);
  for (const args of [[], ['--apply', 'unapproved'], ...['Billing API', 'async', '2026-api', 'nul', 'http-example-server', 'tokio', 'tracing-subscriber', 'billing-api\n'].map((name) => ['--name', name])]) {
    const result = invoke(cwd, cli, args);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /--name/);
    assert.doesNotMatch(result.stdout, /^PLAN_ID /m);
  }
  assert.deepEqual(readdirSync(cwd), []);
});

test('preview creates nothing; approval binds the generated project name and bytes', (t) => {
  const cwd = fixture(t);
  const target = join(cwd, 'folder with spaces');
  const args = ['--target', 'folder with spaces'];
  const preview = run(cwd, ...args);
  assert.match(preview.stdout, /^CREATE "Cargo.toml"$/m);
  assert.match(preview.stdout, /^CREATE "migrations\/20261214000000_create_users\.sql"$/m);
  assert.doesNotMatch(preview.stdout, /^CREATE "target\//m);
  assert.deepEqual(readdirSync(cwd), []);
  const stale = invoke(cwd, cli, ['--name', 'orders-api', ...args, '--apply', plan(preview)]);
  assert.match(stale.stderr, /stale/i);
  assert.ok(!existsSync(target));
  const applied = run(cwd, ...args, '--apply', plan(preview));
  assert.equal(applied.status, 0, applied.stderr);
  const list = (dir) => readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((item) => item.isFile())
    .map((item) => join(item.parentPath, item.name).slice(dir.length + (dir.endsWith('/') ? 0 : 1)))
    .filter((path) => !path.startsWith('target/'))
    .sort();
  const files = list(source);
  assert.ok(!existsSync(join(target, 'target')));
  assert.deepEqual(list(target), files);
  const read = (path) => readFileSync(join(target, path), 'utf8');
  assert.match(preview.stdout, /^PROJECT_NAME "billing-api"$/m);
  assert.match(preview.stdout, /^CRATE_NAME "billing_api"$/m);
  assert.match(read('Cargo.toml'), /^name = "billing-api"$/m);
  assert.equal(read('Cargo.lock'), readFileSync(join(source, 'Cargo.lock'), 'utf8').replace('name = "http-example-server"', 'name = "billing-api"'));
  assert.match(read('src/config.rs'), /billing_api::cloudflare/);
  assert.match(read('.env.example'), /RUST_LOG=billing_api=info/);
  assert.match(read('Dockerfile'), /ENTRYPOINT \["\/usr\/local\/bin\/billing-api"\]/);
  assert.match(read('src/main.rs'), /Usage: billing-api/);
  assert.match(read('src/openapi.rs'), /title = "billing-api"/);
  for (const path of ['tests/openapi.rs', 'tests/startup.rs']) assert.match(read(path), /CARGO_BIN_EXE_billing-api/);
  for (const path of files) assert.doesNotMatch(read(path), /http[-_]example[-_]server|Example HTTP API/);
  assert.deepEqual(readFileSync(join(target, '.githooks/pre-commit')), readFileSync(join(source, '.githooks/pre-commit')));
  const second = run(cwd, ...args);
  assert.doesNotMatch(second.stdout, /^CREATE |^OVERWRITE |^CONFLICT /m);
  assert.match(second.stdout, /^UNCHANGED "\.env\.example"$/m);
  assert.equal(run(cwd, ...args, '--apply', plan(second)).status, 0);
});

test('default target is the Git worktree root, otherwise cwd', (t) => {
  const cwd = fixture(t);
  assert.equal(run(cwd, '--apply', plan(run(cwd))).status, 0);
  assert.ok(existsSync(join(cwd, 'Cargo.toml')));
  const repo = join(cwd, 'app');
  const sub = join(repo, 'nested');
  mkdirSync(sub, { recursive: true });
  execFileSync('git', ['init', '-q'], { cwd: repo });
  assert.equal(run(sub, '--apply', plan(run(sub))).status, 0);
  assert.ok(existsSync(join(repo, 'Cargo.toml')));
  assert.ok(!existsSync(join(sub, 'Cargo.toml')));
});

test('conflicts block all writes; overwrite follows a fresh plan and backs up exact bytes', (t) => {
  const parent = fixture(t);
  const cwd = join(parent, 'app');
  mkdirSync(cwd);
  for (const dir of ['.claude', '.git']) mkdirSync(join(cwd, dir));
  const unmanaged = ['.claude/settings.json', '.git/keep', '.env', 'notes.txt'];
  for (const path of unmanaged) writeFileSync(join(cwd, path), path);
  const dest = join(cwd, 'Cargo.toml');
  writeFileSync(dest, 'original');
  const refused = run(cwd, '--target', '.', '--apply', plan(run(cwd, '--target', '.')));
  assert.notEqual(refused.status, 0);
  assert.match(refused.stderr, /conflict/i);
  assert.ok(!existsSync(join(cwd, 'src')));
  const args = ['--target', '.', '--overwrite'];
  const preview = run(cwd, ...args);
  assert.match(preview.stdout, /^OVERWRITE "Cargo.toml"$/m);
  const original = Buffer.from([0, 255, 10]);
  writeFileSync(dest, original);
  assert.match(run(cwd, ...args, '--apply', plan(preview)).stderr, /stale/i);
  assert.ok(!existsSync(join(cwd, 'src')));
  assert.deepEqual(readFileSync(dest), original);
  chmodSync(dest, 0o664);
  const applied = run(cwd, ...args, '--apply', plan(run(cwd, ...args)));
  assert.equal(applied.status, 0, applied.stderr);
  const backup = JSON.parse(applied.stdout.match(/^BACKUP (.+)$/m)[1]);
  t.after(() => rmSync(backup, { recursive: true, force: true }));
  assert.ok(!backup.startsWith(`${cwd}/`));
  assert.deepEqual(readFileSync(join(backup, 'Cargo.toml')), original);
  assert.match(readFileSync(dest, 'utf8'), /^name = "billing-api"$/m);
  assert.equal(statSync(dest).mode & 0o777, 0o664);
  for (const path of unmanaged) assert.equal(readFileSync(join(cwd, path), 'utf8'), path);
});

test('rejects unsafe and incompatible target paths before writing', (t) => {
  const cwd = fixture(t);
  const real = join(cwd, 'real');
  mkdirSync(real);
  symlinkSync(real, join(cwd, 'link'), 'dir');
  assert.match(run(cwd, '--target', 'link/child').stderr, /symlink/i);
  symlinkSync(join(real, 'absent'), join(real, 'Cargo.toml'));
  assert.match(run(real).stderr, /symlink/i);
  execFileSync('mkfifo', [join(real, '.env.example')]);
  assert.match(run(real).stderr, /regular file/i);
  for (const path of ['/', '.git/nested', '.env', '.claude/skills']) {
    assert.match(run(cwd, '--target', path).stderr, /protected/i);
  }
  assert.match(run(cwd, '--target', source).stderr, /template/i);
  assert.match(run(cwd, '--target', 'link', '--target', 'real').stderr, /duplicate/i);
  writeFileSync(join(cwd, 'src'), 'file, not directory');
  assert.match(run(cwd).stderr, /directory/i);
  assert.ok(!existsSync(join(cwd, 'Cargo.lock')));
});

test('allows init at the project root when the bundle is installed under .claude/skills', (t) => {
  const cwd = fixture(t);
  const bundle = join(cwd, '.claude', 'skills', 'rust-web-service-pattern');
  const script = join(bundle, 'scripts', 'init_project.mjs');
  mkdirSync(join(bundle, 'scripts'), { recursive: true });
  copyFileSync(cli, script);
  cpSync(source, join(bundle, 'templates', 'rust-http-example-server'), {
    recursive: true, filter: (path) => path !== join(source, 'target'),
  });
  const args = ['--name', 'billing-api'];
  const result = invoke(cwd, script, [...args, '--apply', plan(invoke(cwd, script, args))]);
  assert.equal(result.status, 0, result.stderr);
  assert.match(readFileSync(join(cwd, 'Cargo.toml'), 'utf8'), /^name = "billing-api"$/m);
});

test('rejects a protected entry in a local copy of the bundle', (t) => {
  const cwd = fixture(t);
  const bundle = join(cwd, 'bundle');
  const scriptDir = join(bundle, 'scripts');
  const templateDir = join(bundle, 'templates', 'rust-http-example-server');
  mkdirSync(scriptDir, { recursive: true });
  copyFileSync(cli, join(scriptDir, 'init_project.mjs'));
  cpSync(source, templateDir, { recursive: true, filter: (path) => path !== join(source, 'target') });
  writeFileSync(join(templateDir, '.env'), 'test fixture only');
  const result = invoke(cwd, join(scriptDir, 'init_project.mjs'), ['--name', 'billing-api', '--target', 'app']);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /Protected template entry/);
  assert.ok(!existsSync(join(cwd, 'app')));
});
