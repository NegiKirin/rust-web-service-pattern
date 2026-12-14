import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  chmodSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync,
  realpathSync, renameSync, rmSync, writeFileSync,
} from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, isAbsolute, join, parse, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const template = fileURLToPath(new URL('../templates/rust-http-example-server', import.meta.url));
const protectedNames = new Set(['.git', '.env', '.claude']);
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');
const usage = 'Usage: node init_project.mjs --name NAME [--target PATH] [--overwrite] [--apply PLAN_ID]';
const reservedNames = new Set(`
  abstract as async await become box break const continue crate do dyn else enum extern false final fn for
  gen if impl in let loop macro match mod move mut override priv pub ref return self static struct super
  trait true try type typeof unsafe unsized use virtual where while yield
  alloc build core deps examples incremental proc_macro std test
  aux con nul prn com1 com2 com3 com4 com5 com6 com7 com8 com9 lpt1 lpt2 lpt3 lpt4 lpt5 lpt6 lpt7 lpt8 lpt9
  http_example_server
`.trim().split(/\s+/));

function projectName(name) {
  if (!name) throw new Error('Missing --name; supply the project name explicitly');
  if (name.length > 64 || !/^[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?![\s\S])/.test(name)
      || reservedNames.has(name.replaceAll('-', '_'))) {
    throw new Error('Invalid --name; choose a non-reserved lowercase ASCII name like billing-api (max 64 characters)');
  }
  return name;
}

function options(args) {
  const flags = new Map();
  for (let index = 0; index < args.length; index += 1) {
    const flag = args[index];
    if (!['--name', '--target', '--overwrite', '--apply'].includes(flag)) throw new Error(`Unknown option ${JSON.stringify(flag)}`);
    if (flags.has(flag)) throw new Error(`Duplicate option ${flag}`);
    const value = flag === '--overwrite' ? true : args[++index];
    if (!value || (typeof value === 'string' && value.startsWith('--'))) throw new Error(`Missing value for ${flag}`);
    flags.set(flag, value);
  }
  return {
    name: projectName(flags.get('--name')),
    target: flags.get('--target'),
    overwrite: flags.has('--overwrite'),
    approval: flags.get('--apply'),
  };
}

function defaultTarget() {
  // Use the caller's actual worktree, not a repository selected by inherited Git overrides.
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith('GIT_')));
  const result = spawnSync('git', ['rev-parse', '--show-toplevel'], {
    encoding: 'utf8', env: { ...env, LC_ALL: 'C' },
  });
  if (result.error?.code === 'ENOENT' || result.stderr?.startsWith('fatal: not a git repository')) return process.cwd();
  if (result.error || result.status !== 0) throw new Error('Cannot determine Git root; specify --target explicitly');
  return result.stdout.replace(/\r?\n$/, '');
}

function within(parent, child) {
  const rest = relative(parent, child);
  return !isAbsolute(rest) && rest !== '..' && !rest.startsWith(`..${sep}`);
}

function protectedPath(path) {
  return path.split(sep).some((part) => protectedNames.has(part.toLowerCase()));
}

function inspect(path, directory) {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat) return undefined;
  if (stat.isSymbolicLink()) throw new Error(`Symlink is not allowed: ${JSON.stringify(path)}`);
  if (directory ? !stat.isDirectory() : !stat.isFile()) {
    throw new Error(`Expected ${directory ? 'a directory' : 'a regular file'}: ${JSON.stringify(path)}`);
  }
  return stat;
}

function inspectDirectories(path) {
  if (dirname(path) !== path) inspectDirectories(dirname(path));
  inspect(path, true);
}

function* templateFiles(directory, prefix = '') {
  const names = readdirSync(directory).sort();
  for (const name of names) {
    // Cargo output is local to the bundle and must never be copied into a project.
    if (!prefix && name === 'target') continue;
    const path = join(prefix, name);
    if (protectedPath(path)) throw new Error(`Protected template entry: ${JSON.stringify(path)}`);
    const absolute = join(directory, name);
    const stat = lstatSync(absolute);
    if (stat.isDirectory()) yield* templateFiles(absolute, path);
    else {
      inspect(absolute, false);
      yield [path, readFileSync(absolute)];
    }
  }
}

// Only render known service-identity references. Keep the source bundle buildable on its own.
const identityByPath = new Map([
  ['Cargo.toml', 'http-example-server'],
  ['Cargo.lock', 'http-example-server'],
  ['Dockerfile', 'http-example-server'],
  ['.env.example', 'http_example_server'],
  ['src/config.rs', 'http_example_server'],
  ['src/main.rs', 'http-example-server'],
  ['src/openapi.rs', 'Example HTTP API'],
  ['tests/openapi.rs', 'http-example-server'],
  ['tests/startup.rs', 'http-example-server'],
]);

function renderProjectFile(path, bytes, name) {
  const identity = identityByPath.get(path.split(sep).join('/'));
  if (!identity) return bytes;
  const text = bytes.toString('utf8');
  const crateName = name.replaceAll('-', '_');
  if (path === 'Cargo.lock' && [...text.matchAll(/^name = "([^"]+)"\r?$/gm)]
    .some(([, lockedName]) => lockedName.replaceAll('-', '_') === crateName)) {
    throw new Error(`Invalid --name: ${name} conflicts with a package in the bundled Cargo.lock`);
  }
  const replacement = identity === 'http_example_server' ? crateName : name;
  const token = path === 'Cargo.lock' || path === 'Cargo.toml' ? `name = "${identity}"` : identity;
  if (!text.includes(token)) throw new Error(`Missing template identity in ${JSON.stringify(path)}`);
  const value = token === identity ? replacement : `name = "${replacement}"`;
  return Buffer.from(text.replaceAll(token, value));
}

function makePlan(target, overwrite, name) {
  if (target === parse(target).root || target === resolve(homedir()) || protectedPath(target)) {
    throw new Error(`Protected target: ${JSON.stringify(target)}`);
  }
  inspectDirectories(template);
  inspectDirectories(target);
  if (within(template, target)) throw new Error('Target is inside the bundled template');
  const files = [...templateFiles(template)].map(([path, bytes]) => {
    const source = renderProjectFile(path, bytes, name);
    const dest = join(target, path);
    if (within(template, dest) || within(dest, template)) throw new Error('Destination overlaps the bundled template');
    inspectDirectories(dirname(dest));
    const stat = inspect(dest, false);
    const previous = stat ? readFileSync(dest) : null;
    const mode = stat ? stat.mode & 0o777 : null;
    const action = !stat ? 'CREATE' : source.equals(previous) ? 'UNCHANGED' : overwrite ? 'OVERWRITE' : 'CONFLICT';
    return { path, dest, source, previous, mode, action };
  });
  if (!files.length) throw new Error('Bundled template is empty');
  const fingerprint = files.map(({ path, source, previous, mode, action }) => [
    path, action, digest(source), previous === null ? null : digest(previous), mode,
  ]);
  return { files, id: digest(JSON.stringify([target, overwrite, fingerprint])) };
}

function checkReplacement({ dest, mode, previous }) {
  inspectDirectories(dirname(dest));
  const stat = inspect(dest, false);
  if (!stat || (stat.mode & 0o777) !== mode || !readFileSync(dest).equals(previous)) {
    throw new Error(`Stale destination: ${JSON.stringify(dest)}; preview and approve again`);
  }
}

function backupFiles(target, files) {
  const replacements = files.filter(({ action }) => action === 'OVERWRITE');
  if (!replacements.length) return;
  const parent = realpathSync(tmpdir());
  if (within(target, parent)) throw new Error('Temporary directory is inside target; set TMPDIR outside target');
  const backup = mkdtempSync(join(parent, 'rust-web-service-backup-'));
  console.log(`BACKUP ${JSON.stringify(backup)}`);
  for (const file of replacements) {
    checkReplacement(file);
    const saved = join(backup, file.path);
    mkdirSync(dirname(saved), { recursive: true, mode: 0o700 });
    writeFileSync(saved, file.previous, { flag: 'wx', mode: 0o600 });
  }
  console.log('BACKUP_COMPLETE');
}

function writeEntry(file) {
  const { dest, source, mode, action } = file;
  const parent = dirname(dest);
  inspectDirectories(parent);
  mkdirSync(parent, { recursive: true });
  const scratch = mkdtempSync(join(parent, '.rust-init-'));
  const staged = join(scratch, 'file');
  try {
    writeFileSync(staged, source, { flag: 'wx', mode: mode ?? 0o666 });
    if (action === 'CREATE') linkSync(staged, dest);
    else {
      chmodSync(staged, mode);
      checkReplacement(file);
      renameSync(staged, dest);
    }
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

function main(args) {
  if (args.length === 1 && args[0] === '--help') return console.log(usage);
  const { name, target: input, overwrite, approval } = options(args);
  const target = resolve(input ?? defaultTarget());
  const { files, id } = makePlan(target, overwrite, name);
  console.log(`TARGET ${JSON.stringify(target)}`);
  console.log(`PROJECT_NAME ${JSON.stringify(name)}`);
  console.log(`CRATE_NAME ${JSON.stringify(name.replaceAll('-', '_'))}`);
  for (const { action, path } of files) console.log(`${action} ${JSON.stringify(path)}`);
  console.log(`PLAN_ID ${id}`);
  if (!approval) return;
  if (approval !== id) throw new Error('Stale or invalid plan ID; preview and approve again');
  if (files.some(({ action }) => action === 'CONFLICT')) throw new Error('Conflicts block apply; review an explicit --overwrite preview');
  backupFiles(target, files);
  for (const file of files.filter(({ action }) => action !== 'UNCHANGED')) {
    console.log(`WRITING ${JSON.stringify(file.path)}`);
    writeEntry(file);
    console.log(`WRITTEN ${JSON.stringify(file.path)}`);
  }
  console.log('APPLIED');
}

try {
  main(process.argv.slice(2));
} catch (error) {
  console.error(`ERROR: ${JSON.stringify(error.message)}`);
  process.exitCode = 1;
}
