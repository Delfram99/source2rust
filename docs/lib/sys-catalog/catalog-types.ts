export type Platform = 'linux' | 'windows';
export type Status = 'mapped' | 'partial' | 'type-only' | 'constants-only' | 'reported' | 'excluded' | 'unsupported' | 'unmapped';

export const gapStatuses: readonly Status[] = ['partial', 'excluded', 'unsupported', 'unmapped'];

export const statusLabels: Record<Status, string> = {
  mapped: 'API available',
  partial: 'Partial',
  'type-only': 'Type exposed',
  'constants-only': 'Constants available',
  reported: 'Adapter reported',
  excluded: 'Excluded',
  unsupported: 'Unsupported',
  unmapped: 'No Sys mapping',
};

export const statusDescriptions: Record<Status, string> = {
  mapped: 'An exact generated Rust path exists. Open the symbol to check signatures and overloads.',
  partial: 'Rust paths exist, but the generator also reports unsupported or excluded declarations in this family.',
  'type-only': 'A native type or view is exposed. This does not imply that all its methods or fields are bound.',
  'constants-only': 'Enum values have generated Rust constants. Open a value to see its Rust path and integer type.',
  reported: 'The coverage report lists an adapter or generated operation. No direct Rust path was matched to this source name.',
  excluded: 'Deliberately excluded. The generator explains the safety or linkage requirement.',
  unsupported: 'Selected by the binding generator, but currently unsupported. See its diagnostic.',
  unmapped: 'No exact bundled Sys mapping was found. This is not proof that the feature is impossible or absent from the high-level API.',
};

export interface RustPath {
  path: string;
  layer: 'api' | 'raw' | 'types';
  declarations: string[];
  signature: string;
  code?: string;
  receiver: string;
  layout?: { size: number; align: number };
  file: string;
  line: number;
}

export interface NativeSource {
  file: string;
  line: number;
  signature: string;
  code?: string;
  access: string;
  condition: string;
  template: boolean;
  parseError: boolean;
  definition?: boolean;
}

export interface PlatformData {
  evidence: { declaration: string; status: string; reason: string }[];
  rust: RustPath[];
  status: Status;
}

export interface CatalogRow {
  id: string;
  name: string;
  kind: string;
  category: string;
  scope: string;
  access: string;
  sources: NativeSource[];
  platforms: Record<Platform, PlatformData>;
  parentId?: string;
  memberIds: string[];
  enumCoverage?: Record<Platform, { available: number; total: number }>;
  platformDifference?: boolean;
}

export interface FileEntry {
  path: string;
  size: number;
  category: string;
  format: string;
  issues: { line: number; endLine?: number; text: string }[];
  symbols: number;
  sha256?: string;
  encoding?: string;
  indexed?: boolean;
}

export interface CatalogMeta {
  snapshot: string;
  generatedAt: string;
  sdkRevision: string;
  projectRevision: string;
  sdkRepository: string;
  projectRepository: string;
  scopeCounts: Record<string, number>;
  reports: Record<Platform, { operations: number; types: number; declarations: number; target: string }>;
  categories: string[];
  fileCategories: string[];
}

export interface SummaryRow {
  id: string;
  name: string;
  kind: string;
  category: string;
  scope: string;
  access: string;
  source: string;
  line: number;
  depth: number;
  status: Status;
  platformDifference: boolean;
  ancestors: string[];
  enumCoverage?: { available: number; total: number };
  constant?: { type: string; value: string };
  rust: string[];
  bindings: { path: string; kind: string }[];
  mappingCount: number;
  members: number;
  otherSources?: [string, number][];
  otherRust?: string[];
  isConstant: boolean;
}

export interface DetailResponse {
  platform: Platform;
  row: CatalogRow;
  members: SummaryRow[];
  parent?: { id: string; name: string };
}

export function preferredPaths(paths: RustPath[]) {
  const layerOrder = { api: 0, types: 1, raw: 2 };
  return [...new Set([...paths]
    .sort((a, b) => layerOrder[a.layer] - layerOrder[b.layer] || a.path.length - b.path.length)
    .map((path) => path.path))];
}

export function shortPath(path: string) {
  return path.replace('source2rust_sys::', '');
}
