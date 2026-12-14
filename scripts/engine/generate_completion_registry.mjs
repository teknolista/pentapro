#!/usr/bin/env node
// Regenerate the embedded completion command registry from a recorded
// OpenSpec build. The `--check` mode byte-diffs instead of writing.
//
// Usage:
//   node scripts/engine/generate_completion_registry.mjs --oracle <openspec-checkout>
//   node scripts/engine/generate_completion_registry.mjs --oracle <openspec-checkout> --check

import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

function argument(name) {
  const index = process.argv.indexOf(name);
  return index === -1 ? undefined : process.argv[index + 1];
}

const oracle = path.resolve(argument('--oracle') ?? '/tmp/opencode/openspec-upstream');
const out = path.resolve(
  argument('--out') ?? 'src/compat/completion/assets/command-registry.json'
);
const check = process.argv.includes('--check');
const recordPath = argument('--record');
const modulePath = path.join(oracle, 'dist/core/completions/command-registry.js');

function treeHash(root) {
  const digest = createHash('sha256');
  const walk = (relative) => {
    for (const entry of readdirSync(path.join(root, relative), { withFileTypes: true }).sort(
      (left, right) => left.name.localeCompare(right.name)
    )) {
      const child = relative ? `${relative}/${entry.name}` : entry.name;
      if (entry.isSymbolicLink()) throw new Error(`symlink in oracle build: ${child}`);
      if (entry.isDirectory()) {
        walk(child);
      } else if (entry.isFile()) {
        digest.update(child);
        digest.update('\0');
        digest.update(createHash('sha256').update(readFileSync(path.join(root, child))).digest());
      } else {
        throw new Error(`non-regular oracle build path: ${child}`);
      }
    }
  };
  walk('');
  return digest.digest('hex');
}

let registry;
try {
  ({ COMMAND_REGISTRY: registry } = await import(pathToFileURL(modulePath).href));
} catch (error) {
  console.error(`Could not load ${modulePath}: ${error.message}`);
  process.exit(2);
}

const rendered = `${JSON.stringify(registry, null, 2)}\n`;

if (check) {
  let current;
  try {
    current = readFileSync(out, 'utf8');
  } catch (error) {
    console.error(`Could not read ${out}: ${error.message}`);
    process.exit(2);
  }
  if (current !== rendered) {
    console.error(`Completion registry differs from ${modulePath}`);
    process.exit(1);
  }
  console.log(`Completion registry matches ${modulePath}`);
} else {
  writeFileSync(out, rendered);
  console.log(`Wrote ${out} from ${modulePath}`);
}

if (recordPath) {
  const pkg = JSON.parse(readFileSync(path.join(oracle, 'package.json'), 'utf8'));
  const record = {
    schema_version: 1,
    package: pkg.name,
    version: pkg.version,
    commit: execFileSync('git', ['-C', oracle, 'rev-parse', 'HEAD'], {
      encoding: 'utf8',
    }).trim(),
    dist_tree_sha256: treeHash(path.join(oracle, 'dist')),
    node_version: execFileSync('node', ['--version'], { encoding: 'utf8' }).trim(),
    registry_sha256: createHash('sha256').update(rendered).digest('hex'),
  };
  writeFileSync(path.resolve(recordPath), `${JSON.stringify(record, null, 2)}\n`);
  console.log(`Recorded build identity in ${path.resolve(recordPath)}`);
}
