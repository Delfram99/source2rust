import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { gunzipSync, gzipSync } from 'node:zlib';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createBrowseOrder, compareNatural } from '../lib/sys-catalog/catalog-order.ts';
import { constantValue, enumCoverage, isConstant, platformsDiffer, tableBindings } from '../lib/sys-catalog/catalog-presentation.ts';
import { preferredPaths } from '../lib/sys-catalog/catalog-types.ts';

const docs = fileURLToPath(new URL('../', import.meta.url));
const hash = (data) => createHash('sha256').update(data).digest('hex');
const snapshot = await readFile(join(docs, 'data/sys-catalog.json.gz'));
const { meta, rows, generatedRows, files } = JSON.parse(gunzipSync(snapshot));
const gitlink = execFileSync('git', ['ls-files', '--stage', '--', 'external/s2sdk'], { cwd: join(docs, '..'), encoding: 'utf8' });
if (gitlink.split(/\s+/)[1] !== meta.sdkRevision) {
  throw new Error('The catalogue and the pinned S2SDK revision differ. Regenerate Sys and refresh the catalogue.');
}
for (const [file, expected] of Object.entries(meta.inputs)) {
  const source = file.startsWith('native/') ? '../extensions/sdk-cs2' : '../crates/source2rust-sys';
  const contents = await readFile(join(docs, source, file), 'utf8');
  if (hash(contents.replaceAll('\r\n', '\n')) !== expected) {
    throw new Error(`Sys catalogue is stale for ${file}. Refresh it with scripts/catalog/build_catalog.py.`);
  }
}

const platforms = ['linux', 'windows'];
const all = [...rows, ...generatedRows];
const byId = new Map(all.map(row => [row.id, row]));
const order = createBrowseOrder(byId);
const enums = rows.filter(row => row.kind === 'enum');
for (const row of enums) {
  row.enumCoverage = {};
  for (const platform of platforms) {
    const coverage = enumCoverage(row, byId, platform);
    row.enumCoverage[platform] = coverage;
    if (coverage.available && row.platforms[platform].status === 'unmapped') row.platforms[platform].status = 'constants-only';
  }
}
for (const row of all) row.platformDifference = platformsDiffer(row);
for (const row of enums) row.platformDifference ||= row.memberIds.some(id => byId.get(id).platformDifference);
all.sort(order.compare);
files.sort((a, b) => compareNatural(a.category, b.category) || compareNatural(a.path, b.path));

const output = join(docs, 'public/sys-catalog');
const version = hash(snapshot).slice(0, 16) + '-2';
const assets = join(output, version);
await mkdir(assets, { recursive: true });
const save = (name, value) => writeFile(join(assets, name + '.json.gz'), gzipSync(JSON.stringify(value)));
for (const platform of platforms) {
  const index = all.map(row => {
    const { source, lineage } = order.placement(row);
    const target = row.platforms[platform];
    const paths = preferredPaths(target.rust);
    const otherSources = new Map();
    for (const location of row.sources) {
      if (location.file !== source.file && !otherSources.has(location.file)) otherSources.set(location.file, location.line);
    }
    const otherPlatform = platform === 'linux' ? 'windows' : 'linux';
    const otherRust = row.platformDifference
      ? preferredPaths(row.platforms[otherPlatform].rust).filter(path => !paths.includes(path)) : [];
    return {
      id: row.id, name: row.name, category: row.category, scope: row.scope, kind: row.kind,
      source: source.file, line: source.line, otherSources: otherSources.size ? [...otherSources] : undefined,
      otherRust: otherRust.length ? otherRust : undefined,
      access: row.access, ancestors: lineage.slice(0, -1).map(item => item.id), depth: lineage.length - 1,
      status: target.status, platformDifference: row.platformDifference, members: row.memberIds.length,
      isConstant: isConstant(row, platform), constant: constantValue(row, platform), enumCoverage: row.enumCoverage?.[platform],
      rust: paths, mappingCount: paths.length, bindings: tableBindings(target.rust, paths, row.kind),
    };
  });
  await save(platform, index);
}

// The first byte of a stable symbol ID locates its details without a second index.
const shards = Map.groupBy(all, row => row.id.slice(0, 2));
for (const [prefix, records] of shards) await save(prefix, records);
await save('files', files);
const { sdkRepository, sdkRevision, projectRepository, projectRevision, generatedAt, scopeCounts, reports } = meta;
const categories = entries => [...new Set(entries.map(entry => entry.category))].sort(compareNatural);
await writeFile(join(output, 'meta.json'), JSON.stringify({
  snapshot: version, sdkRepository, sdkRevision, projectRepository, projectRevision, generatedAt, scopeCounts, reports,
  categories: categories(all), fileCategories: categories(files),
}));
// Keep previous generated indexes out of the next static export.
for (const entry of await readdir(output, { withFileTypes: true })) {
  if (entry.isDirectory() && entry.name !== version && /^[a-f0-9]{16}-\d+$/.test(entry.name)) {
    await rm(join(output, entry.name), { recursive: true, force: true });
  }
}
console.log(`Sys catalogue: ${rows.length} S2SDK symbols and ${generatedRows.length} generated families (${meta.sdkRevision.slice(0, 8)}).`);
