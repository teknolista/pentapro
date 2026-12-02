// Generate synthetic I3 validator expectations from an explicitly supplied,
// already-built pinned OpenSpec checkout; never installs dependencies.
// Usage: node test/fixtures/generate-i3-fuzz.mjs /path/to/OpenSpec /tmp/i3-validator-fuzz.json
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
const [sourceArg, outputArg] = process.argv.slice(2);
if (!sourceArg || !outputArg) throw new Error('expected upstream checkout and output path');
const source = resolve(sourceArg);
const sha = execFileSync('git', ['-C', source, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
if (sha !== 'f1cd852f4edce22b8df9548a4df889172ca8ff25') throw new Error('unexpected upstream revision');
if (execFileSync('git', ['-C', source, 'status', '--porcelain=v1', '--untracked-files=all'], {encoding:'utf8'}).trim()) throw new Error('dirty upstream checkout');
const { Validator } = await import(pathToFileURL(resolve(source, 'dist/core/validation/validator.js')).href);
const here = dirname(fileURLToPath(import.meta.url));
const cases = JSON.parse(readFileSync(resolve(here, 'i3-validator-fixtures.json'), 'utf8')).cases;
const transforms = [
 ['unmodified',s=>s], ['space_headers',s=>s.replaceAll('### Requirement:', '###Requirement:')],
 ['closed',s=>s.replaceAll('### Requirement: Record','### Requirement: Record ###')],
 ['meta',s=>s.replace('The system SHALL store a synthetic record.','**Priority**: high\nThe system SHALL store a synthetic record.')],
 ['double_req',s=>s.replace('## Requirements','## Requirements\n### Requirement: Extra\nThe system MUST work.\n#### Scenario: Here\nWHEN it runs THEN it works\n')],
 ['add_fence',s=>s.replace('## Requirements','## Requirements\n```md\n### Requirement: Ghost\n```')],
 ['sep',s=>s.replace('Record','Rec\u2028ord')], ['nbsp',s=>s.replaceAll('## Requirements','##\u00a0Requirements')],
 ['lowercase',s=>s.replaceAll('SHALL','shall')], ['cr',s=>s.replaceAll('\n','\r')],
];
const results=[];
for (const item of cases) for (const [name, transform] of transforms) {
 const input = transform(item.fixture_utf8);
 const report = await new Validator(false).validateSpecContent('alpha', input);
 results.push({id: `${item.id}--${name}`, input, issues: report.issues});
}
writeFileSync(resolve(outputArg), JSON.stringify(results, null, 2));
