import type { CatalogRow, Platform, RustPath, SummaryRow } from './catalog-types';

export const isConstantKind = (kind: string) => kind === 'enumerator' || kind === 'constant';

function contracts(mappings: RustPath[]) {
  return [...new Set(mappings.map(({ path, layer, signature, receiver, declarations, layout }) =>
    JSON.stringify([path, layer, signature, receiver, layout?.size, layout?.align, [...new Set(declarations)].sort()])))].sort();
}

export function bindingKind(mapping: RustPath, nativeKind: string) {
  if (/^pub const\b/.test(mapping.signature)) return 'Constant';
  if (/\bfn\s+\w+/.test(mapping.signature)) {
    if (nativeKind === 'field') return /::set_[^:]+$/.test(mapping.path) ? 'Setter' : 'Getter';
    return /\(\s*&(?:mut\s+)?self\b/.test(mapping.signature) ? 'Method' : 'Function';
  }
  return 'Type';
}

export function tableBindings(mappings: RustPath[], paths: string[], nativeKind: string) {
  const bindings = paths.map((path) => ({ path, kind: bindingKind(mappings.find((mapping) => mapping.path === path)!, nativeKind) }));
  if (nativeKind !== 'field') return bindings.slice(0, 1);
  const accessors = ['Getter', 'Setter'].flatMap((kind) => {
    const binding = bindings.find((binding) => binding.kind === kind);
    return binding ? [binding] : [];
  });
  return accessors.length ? accessors : bindings.slice(0, 1);
}

export function platformsDiffer(row: CatalogRow) {
  return row.platforms.linux.status !== row.platforms.windows.status ||
    JSON.stringify(contracts(row.platforms.linux.rust)) !== JSON.stringify(contracts(row.platforms.windows.rust));
}

export function enumCoverage(row: CatalogRow, byId: Map<string, CatalogRow>, platform: Platform) {
  if (row.kind !== 'enum') return undefined;
  const values = row.memberIds.map((id) => byId.get(id)!).filter((member) => member.kind === 'enumerator');
  return {
    total: values.length,
    available: values.filter((member) => member.platforms[platform].rust.some((mapping) => mapping.signature.startsWith('pub const '))).length,
  };
}

export function isConstant(row: CatalogRow, platform: Platform) {
  return isConstantKind(row.kind) || (row.kind !== 'macro' &&
    row.platforms[platform].rust.some((mapping) => /^pub const\s+\w+\s*:/.test(mapping.signature)));
}

export function constantValue(row: CatalogRow, platform: Platform) {
  if (!['enumerator', 'constant'].includes(row.kind)) return undefined;
  const values = row.platforms[platform].rust.flatMap((mapping) => {
    const match = mapping.signature.match(/^pub const \w+:\s*(.+?)\s*=\s*([\s\S]*);$/);
    return match ? [JSON.stringify({ type: match[1], value: match[2] })] : [];
  });
  const unique = [...new Set(values)];
  return unique.length === 1 ? JSON.parse(unique[0]) as { type: string; value: string } : undefined;
}

export type CatalogueEntry =
  | { key: string; kind: 'source'; source: string; category: string }
  | { key: string; kind: 'symbol'; row: SummaryRow };

export function catalogueEntries(rows: SummaryRow[], grouped: boolean, collapsed: Set<string>) {
  const entries: CatalogueEntry[] = [];
  const present = new Set(rows.map((row) => row.id));
  let lastGroup: string | undefined;
  for (const row of rows) {
    if (grouped && row.ancestors.some((id) => present.has(id) && collapsed.has(id))) continue;
    const group = `source:${row.category}:${row.source}`;
    if (grouped && group !== lastGroup) {
      lastGroup = group;
      entries.push({ key: group, kind: 'source', source: row.source, category: row.category });
    }
    entries.push({ key: row.id, kind: 'symbol', row });
  }
  return entries;
}
