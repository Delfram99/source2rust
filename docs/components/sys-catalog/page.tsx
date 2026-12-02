import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Suspense } from 'react';
import type { CatalogMeta } from '@/lib/sys-catalog/catalog-types';
import { Catalog } from './catalog';
import { CatalogLoading } from './catalog-loading';

export function SysCatalogue() {
  const meta: CatalogMeta = JSON.parse(readFileSync(join(process.cwd(), 'public/sys-catalog/meta.json'), 'utf8'));
  return <Suspense fallback={<CatalogLoading />}><Catalog meta={meta} /></Suspense>;
}
