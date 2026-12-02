import type { CatalogRow, NativeSource } from './catalog-types';

const collator = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });

export function compareNatural(a: string, b: string) {
  return collator.compare(a, b) || (a < b ? -1 : a > b ? 1 : 0);
}

const typeKinds = new Set(['class', 'struct', 'union', 'enum', 'message', 'type', 'alias']);
const callableKinds = new Set(['function', 'method', 'rpc', 'service']);
const rootRank = (row: CatalogRow) => typeKinds.has(row.kind) ? 0 : callableKinds.has(row.kind) ? 1 : row.kind === 'macro' ? 3 : 2;

interface Placement {
  source: Pick<NativeSource, 'file' | 'line'>;
  category: string;
  lineage: { id: string; name: string; line: number; rank: number }[];
}

export function createBrowseOrder(byId: Map<string, CatalogRow>, file?: string | null) {
  const cache = new Map<string, Placement>();

  function placement(row: CatalogRow): Placement {
    const cached = cache.get(row.id);
    if (cached) return cached;

    const source = (file && row.sources.find((source) => source.file === file)) || row.sources[0] || { file: '', line: 0 };
    const parent = row.parentId ? byId.get(row.parentId) : undefined;
    const parentPlace = parent ? placement(parent) : undefined;
    const ancestors = parentPlace?.source.file === source.file ? parentPlace.lineage : [];
    const result = {
      source,
      category: file ? '' : row.category,
      lineage: [...ancestors, { id: row.id, name: row.name, line: source.line, rank: ancestors.length ? 0 : rootRank(row) }],
    };
    cache.set(row.id, result);
    return result;
  }

  function compare(a: CatalogRow, b: CatalogRow) {
    const left = placement(a);
    const right = placement(b);
    const group = compareNatural(left.category, right.category) || compareNatural(left.source.file, right.source.file);
    if (group) return group;

    for (let index = 0; index < Math.min(left.lineage.length, right.lineage.length); index++) {
      const x = left.lineage[index];
      const y = right.lineage[index];
      const difference = x.rank - y.rank || x.line - y.line || compareNatural(x.name, y.name);
      if (difference) return difference;
    }
    return left.lineage.length - right.lineage.length || compareNatural(a.id, b.id);
  }

  return { placement, compare };
}
