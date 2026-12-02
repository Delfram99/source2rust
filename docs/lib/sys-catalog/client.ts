import { basePath } from '@/lib/shared';
import { gapStatuses, type CatalogRow, type FileEntry, type Platform, type SummaryRow } from './catalog-types';
import { isConstantKind } from './catalog-presentation';
import { compareNatural } from './catalog-order';

async function readAsset<T>(snapshot: string, name: string): Promise<T> {
  const response = await fetch(`${basePath}/sys-catalog/${snapshot}/${name}.json.gz`);
  if (!response.ok) throw new Error('Could not load catalogue data. Refresh or try again.');
  const bytes = new Uint8Array(await response.arrayBuffer());
  if (bytes[0] !== 0x1f || bytes[1] !== 0x8b) return JSON.parse(new TextDecoder().decode(bytes));
  if (typeof DecompressionStream === 'function') {
    return new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).json();
  }
  const { gunzipSync, strFromU8 } = await import('fflate');
  return JSON.parse(strFromU8(gunzipSync(bytes)));
}

function cached<T>(load: (snapshot: string, name: string) => Promise<T>, limit: number) {
  const entries = new Map<string, Promise<T>>();
  return (snapshot: string, name: string) => {
    const key = snapshot + '/' + name;
    let value = entries.get(key);
    if (!value) {
      if (entries.size >= limit) entries.delete(entries.keys().next().value!);
      value = load(snapshot, name).catch(error => {
        if (entries.get(key) === value) entries.delete(key);
        throw error;
      });
      entries.set(key, value);
    }
    return value;
  };
}

const loadIndex = cached(async (snapshot, platform) => {
  const rows = await readAsset<SummaryRow[]>(snapshot, platform);
  return {
    rows,
    byId: new Map(rows.map(row => [row.id, row])),
    search: rows.map(row => [row.name, row.source, ...(row.otherSources ?? []).map(([file]) => file),
      ...row.rust, ...(row.otherRust ?? [])].join(' ').toLowerCase()),
  };
}, 2);
const loadFiles = cached(readAsset<FileEntry[]>, 1);
const loadShard = cached(readAsset<CatalogRow[]>, 8);

export async function symbolDetails(snapshot: string, id: string, platform: Platform) {
  if (!/^[a-f0-9]{16}$/.test(id)) throw new Error('Unknown symbol ID.');
  const [shard, index] = await Promise.all([loadShard(snapshot, id.slice(0, 2)), loadIndex(snapshot, platform)]);
  const row = shard.find(item => item.id === id);
  if (!row) throw new Error('This symbol is absent from the current snapshot.');
  const parent = row.parentId ? index.byId.get(row.parentId) : undefined;
  const members = row.memberIds.map(key => index.byId.get(key)!).sort((a, b) => a.line - b.line || compareNatural(a.name, b.name));
  return { platform, row, parent, members };
}

export async function selectFiles(snapshot: string, params: URLSearchParams) {
  const files = await loadFiles(snapshot, 'files');
  const query = (params.get('q') ?? '').trim().toLowerCase();
  return files.filter(file => file.path.toLowerCase().includes(query)
    && (!params.has('category') || file.category === params.get('category'))
    && (params.get('notes') !== 'true' || file.issues.length > 0));
}

export async function selectSymbols(snapshot: string, params: URLSearchParams) {
  const index = await loadIndex(snapshot, params.get('platform') === 'windows' ? 'windows' : 'linux');
  const query = (params.get('q') ?? '').trim().toLowerCase().replace(/^source2rust_sys::/, '');
  const terms = query.split(/\s+/).filter(Boolean);
  const category = params.get('category');
  const file = params.get('file');
  const kind = params.get('kind') ?? 'all';
  const scope = params.get('scope') ?? (category || file ? 'all' : 'sdk');
  const status = params.get('status') ?? 'all';
  const macros = params.get('macros') === 'true' || kind === 'macro';
  const constants = params.get('constants') !== 'false' || isConstantKind(kind);
  const different = params.get('differences') === 'true';
  const publicOnly = params.get('access') === 'public';
  const counts: Record<string, number> = {}, scopes: Record<string, number> = {}, kinds: Record<string, number> = {};
  const rows: SummaryRow[] = [];
  const rank = new Map<string, number>();
  for (const [i, row] of index.rows.entries()) {
    if ((!macros && row.kind === 'macro') || (!constants && row.isConstant) || (different && !row.platformDifference)
      || (publicOnly && row.access !== 'public') || (category && row.category !== category)
      || !terms.every(term => index.search[i].includes(term))) continue;
    const alternate = file && row.source !== file ? row.otherSources?.find(([path]) => path === file) : undefined;
    if (file && row.source !== file && !alternate) continue;
    const matchKind = kind === 'all' || kind === row.kind;
    const matchScope = scope === 'all' || scope === row.scope;
    const matchStatus = status === 'all' || status === row.status || (status === 'gaps' && gapStatuses.includes(row.status));
    if (matchKind && matchScope) counts[row.status] = (counts[row.status] ?? 0) + 1;
    if (matchKind && matchStatus) scopes[row.scope] = (scopes[row.scope] ?? 0) + 1;
    if (matchScope && matchStatus) kinds[row.kind] = (kinds[row.kind] ?? 0) + 1;
    if (!matchKind || !matchScope || !matchStatus) continue;
    rows.push(alternate ? { ...row, source: alternate[0], line: alternate[1] } : row);
    if (query) {
      const names = [row.name, ...row.rust, ...(row.otherRust ?? [])].map(name => name.toLowerCase().replace(/^source2rust_sys::/, ''));
      rank.set(row.id, names.includes(query) ? 0 : names.some(name => name.split('::').at(-1) === query) ? 1
        : names.some(name => name.startsWith(query)) ? 2 : 3);
    }
  }
  if (query) rows.sort((a, b) => rank.get(a.id)! - rank.get(b.id)! || compareNatural(a.name, b.name));
  else if (file) rows.sort((a, b) => a.line - b.line || compareNatural(a.name, b.name));
  return { rows, counts, scopes, kinds, grouped: !query && !file };
}
