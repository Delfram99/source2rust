'use client';

import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ComponentProps, type ReactNode } from 'react';
import { useSearchParams } from 'next/navigation';
import Link from 'next/link';
import { basePath } from '@/lib/shared';
import { symbolDetails } from '@/lib/sys-catalog/client';
import './catalog.css';
import { CatalogSelect } from './catalog-select';
import { ResultSkeleton } from './catalog-loading';
import { Popover } from '@base-ui/react/popover';
import { Tabs } from '@base-ui/react/tabs';
import { Tooltip } from '@base-ui/react/tooltip';
import { CodeName } from './code-name';
import { useCatalogFeed } from './use-catalog-feed';
import { useWindowRows } from './use-window-rows';
import { bindingKind, catalogueEntries, isConstantKind } from '@/lib/sys-catalog/catalog-presentation';
import { ArrowLeftRight, ArrowRight, ArrowUpRight, Box, Braces, Check, ChevronDown, ChevronLeft, ChevronRight,
  CircleCheck, ClipboardList, CodeXml, Copy, Eye, FileCode2, FolderTree, Info, ListX, Monitor, Pencil, Puzzle, RotateCcw, Search, SlidersHorizontal, TriangleAlert, Unplug, X,
  type LucideIcon } from 'lucide-react';
import { gapStatuses, statusDescriptions, statusLabels, shortPath, type CatalogMeta,
  type DetailResponse, type FileEntry, type Platform, type Status, type SummaryRow } from '@/lib/sys-catalog/catalog-types';

const number = (value: number) => value.toLocaleString('en-US');
const statusOrder: Status[] = ['mapped', 'type-only', 'constants-only', 'partial', 'unmapped', 'unsupported', 'excluded', 'reported'];
const scopeLabels: Record<string, string> = {
  all: 'All sources', sdk: 'SDK',
  support: 'Third-party & platform', tools: 'Tests & tools', generated: 'Generated bindings',
};
const kindLabel = (kind: string) => ({ rpc: 'RPC', enumerator: 'Enum value', alias: 'Type alias' }[kind] ?? kind.charAt(0).toUpperCase() + kind.slice(1));
const statusIcons: Record<Status, LucideIcon> = {
  mapped: CircleCheck,
  'type-only': Box,
  'constants-only': Braces,
  partial: Puzzle,
  unmapped: Unplug,
  unsupported: TriangleAlert,
  excluded: ListX,
  reported: ClipboardList,
};

function StatusLabel({ status, compact = false }: { status: Status; compact?: boolean }) {
  const Icon = statusIcons[status];
  const description = `${statusLabels[status]}: ${statusDescriptions[status]}`;
  return <span className={`status-label status-${status}${compact ? ' status-icon' : ''}`} title={description}
    role={compact ? 'img' : undefined} aria-label={compact ? description : undefined}>
    <Icon size={16} strokeWidth={1.75} aria-hidden="true" />{!compact && statusLabels[status]}
  </span>;
}

function CopyButton({ value, label = 'Rust path' }: { value: string; label?: string }) {
  const [state, setState] = useState('idle');
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  return <button type="button" className="icon-button copy-button" aria-label={`Copy ${label === 'Rust path' ? value : label}`}
    title={state === 'error' ? 'Could not copy; select the text instead' : state === 'done' ? 'Copied' : `Copy ${label}`}
    onClick={async () => {
      try { await navigator.clipboard.writeText(value); setState('done'); }
      catch { setState('error'); }
      clearTimeout(timer.current);
      timer.current = setTimeout(() => setState('idle'), 1800);
    }}>{state === 'done' ? <Check size={14} /> : state === 'error' ? <X size={14} /> : <Copy size={14} />}
  </button>;
}

function RustBinding({ path, kind, open }: { path: string; kind: string; open: () => void }) {
  if (kind === 'Getter' || kind === 'Setter') {
    const Icon = kind === 'Getter' ? Eye : Pencil;
    const label = kind === 'Getter' ? 'Read field (getter)' : 'Write field (setter)';
    return <Tooltip.Root>
      <Tooltip.Trigger className="rust-path accessor-path" onClick={open} aria-label={`${label}: ${path}`}>
        <Icon className="accessor-icon" size={15} strokeWidth={1.75} aria-hidden="true" />
        <CodeName value={shortPath(path)} kind="method" />
      </Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Positioner side="top" align="start" sideOffset={6} className="catalog-select-positioner">
          <Tooltip.Popup className="binding-tooltip">{label} - view declaration</Tooltip.Popup>
        </Tooltip.Positioner>
      </Tooltip.Portal>
    </Tooltip.Root>;
  }
  return <div className="binding-reference"><span className="binding-kind">{kind}</span>
    <button className="rust-path" onClick={open} title="View declaration"><CodeName value={shortPath(path)} kind={['Method', 'Function'].includes(kind) ? 'method' : kind.toLowerCase()} /></button>
  </div>;
}

function PlatformControl({ platform, change, detailed = false }: {
  platform: Platform; change: (platform: Platform) => void; detailed?: boolean;
}) {
  return <div className="target-control" role="group" aria-label="Target platform" data-platform={platform}>
    {(['linux', 'windows'] as const).map(target => (
      <button key={target} type="button" aria-pressed={platform === target} onClick={() => change(target)}>
        {target === 'linux' ? 'Linux' : 'Windows'}{detailed && ' x64'}
      </button>
    ))}
  </div>;
}

function CatalogCheckbox({ children, title, checked, onChange }: Pick<ComponentProps<'input'>, 'checked' | 'onChange' | 'title'> & { children: ReactNode }) {
  const [selected, setSelected] = useState(checked);
  useEffect(() => setSelected(checked), [checked]);

  return <label className="check-filter" title={title}>
    <span className="check-control">
      <input type="checkbox" checked={selected} onChange={(event) => {
        setSelected(event.currentTarget.checked);
        onChange?.(event);
      }} />
      <span className="check-mark" aria-hidden="true"><Check size={12} strokeWidth={2.5} /></span>
    </span>
    {children}
  </label>;
}

function FeedEnd({ count, total, hasMore, error, loadMore, retry }: {
  count: number; total: number; hasMore: boolean; error?: string; loadMore: () => void; retry: () => void;
}) {
  const sentinel = useRef<HTMLDivElement>(null);
  const [automatic, setAutomatic] = useState(true);

  useEffect(() => {
    if (!('IntersectionObserver' in window)) { setAutomatic(false); return; }
    if (!sentinel.current || !hasMore || error) return;
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) loadMore();
    }, { rootMargin: '0px 0px 600px 0px' });
    observer.observe(sentinel.current);
    return () => observer.disconnect();
  }, [count, hasMore, error, loadMore]);

  return <div ref={sentinel} className="catalog-feed-end">
    <span role="status" aria-live="polite">{total > 0 && `${number(count)} of ${number(total)} shown`}</span>
    {error ? <div role="alert">{error}<button className="small-button" onClick={retry}>Retry</button></div>
      : hasMore && <button className={`small-button ${automatic ? 'load-more-accessible' : ''}`} onClick={loadMore}>Load more</button>}
  </div>;
}

export function Catalog({ meta }: { meta: CatalogMeta }) {
  const params = useSearchParams();
  const platform: Platform = params.get('platform') === 'windows' ? 'windows' : 'linux';
  const category = params.get('category');
  const [query, setQuery] = useState(params.get('q') || '');
  const searchRef = useRef<HTMLInputElement>(null);
  const optionsRef = useRef<HTMLButtonElement>(null);
  const view = params.get('view') === 'files' ? 'files' : 'symbols';
  const selectedStatus = params.get('status') || 'all';
  const selectedKind = params.get('kind') || 'all';
  const showMacros = params.get('macros') === 'true' || selectedKind === 'macro';
  const showConstants = params.get('constants') !== 'false' || isConstantKind(selectedKind);
  const defaultScope = category || params.has('file') ? 'all' : 'sdk';
  const selectedScope = params.get('scope') || defaultScope;
  const hasFilters = selectedKind !== 'all' || selectedStatus !== 'all' || selectedScope !== defaultScope
    || !!category || params.has('differences') || params.has('file') || params.has('access') || showMacros || !showConstants;
  const selectedId = params.get('symbol');
  const urlQuery = params.get('q') || '';

  const change = useCallback((values: Record<string, string | undefined>, push = false) => {
    const next = new URLSearchParams(window.location.search);
    next.delete('page');
    for (const [key, value] of Object.entries(values)) {
      if (!value || (value === 'all' && key !== 'scope') || (key === 'page' && value === '1')) next.delete(key);
      else next.set(key, value);
    }
    const state = next.has('symbol') ? { catalogList: push ? window.location.href : window.history.state?.catalogList } : null;
    window.history[push ? 'pushState' : 'replaceState'](state, '', `${window.location.pathname}${next.size ? `?${next}` : ''}`);
  }, []);

  useEffect(() => { setQuery(urlQuery); }, [urlQuery]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === '/' && !document.querySelector('.symbol-dialog[open]') && !(event.target instanceof HTMLInputElement) && !(event.target instanceof HTMLTextAreaElement)) {
        event.preventDefault(); searchRef.current?.focus();
      }
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  const requestParams = new URLSearchParams(params);
  requestParams.delete('symbol');
  requestParams.delete('page');
  requestParams.delete('limit');
  requestParams.set('platform', platform);
  if (category) requestParams.set('category', category);
  else requestParams.delete('category');
  requestParams.sort();
  const requestQuery = requestParams.toString();
  const { data, files, key: feedKey, loading, hasMore, error, loadMore, retry } = useCatalogFeed(meta.snapshot, view, requestQuery);
  const results = view === 'files' ? files : data;
  const loadedCount = view === 'files' ? files?.files.length ?? 0 : data?.rows.length ?? 0;

  useEffect(() => {
    if (query === urlQuery) return;
    const timer = setTimeout(() => change({ q: query }), 220);
    return () => clearTimeout(timer);
  }, [query, urlQuery, change]);

  const openSymbol = useCallback((id: string) => change({ symbol: id }, !new URLSearchParams(window.location.search).has('symbol')), [change]);
  const closeSymbol = () => {
    const list = new URL(window.location.href);
    list.searchParams.delete('symbol');
    if (window.history.state?.catalogList === list.href) window.history.back();
    else change({ symbol: undefined });
  };
  const snapshot = new Date(meta.generatedAt).toLocaleDateString('en-GB', { day: '2-digit', month: 'short', year: 'numeric', timeZone: 'UTC' });

  return <div className="catalog-shell not-prose">
    <div className="coverage-summary" aria-label="Snapshot totals">
      <div><strong>{number(meta.scopeCounts.sdk)}</strong><span>SDK declarations</span></div>
      <div><strong>{number(meta.reports[platform].operations)}</strong><span>Sys operations</span></div>
      <div><strong>{number(meta.reports[platform].types)}</strong><span>Sys types</span></div>
      <PlatformControl platform={platform} change={target => change({ platform: target })} />
    </div>
    <details className="coverage-key">
      <summary>
        <span className="coverage-key-icon"><Info size={16} aria-hidden="true" /></span>
        How to read coverage
        <ChevronDown className="disclosure-chevron" size={17} aria-hidden="true" />
      </summary>
      <div className="coverage-key-body">
        <p>SDK declarations group overloads by C++ name. Sys operations count generated calls for the selected target, including adapters, getters and setters. These totals cover the snapshot; the result count follows your filters.</p>
        <p>Source files lists the tracked S2SDK headers, protobuf schemas and other project files. The index includes conditional declarations. Open a file’s parser notes for details about incomplete results.</p>
        <dl>{statusOrder.map(status => <div key={status}><dt><StatusLabel status={status} /></dt><dd>{statusDescriptions[status]}</dd></div>)}</dl>
      </div>
    </details>
    <Tabs.Root value={view} onValueChange={(next) => {
      if (next === 'files') change({ view: 'files', file: undefined });
      if (next === 'symbols') change({ view: undefined, notes: undefined });
    }}>
      <div className="catalog-tabs"><Tabs.List aria-label="Catalogue view">
        <Tabs.Tab value="symbols"><Braces size={17} aria-hidden="true" /> API catalogue</Tabs.Tab>
        <Tabs.Tab value="files"><FolderTree size={17} aria-hidden="true" /> Source files</Tabs.Tab>
        <Tabs.Indicator className="catalog-tab-indicator" />
      </Tabs.List><div className="catalog-tab-actions"><CatalogSelect label="Subsystem" value={category ?? 'all'}
        options={[{ value: 'all', label: 'All subsystems' }, ...(view === 'files' ? meta.fileCategories : meta.categories).map(value => ({ value, label: value }))]}
        onChange={value => change({ category: value, file: undefined })} /></div></div>

      <Tabs.Panel value={view} className="catalog-workspace">
        <div className="catalog-main">
          <div className="catalog-controls">
          <div className="search-toolbar">
            <div className="catalog-search"><Search size={19} /><input ref={searchRef} aria-label={view === 'files' ? 'Search SDK files' : 'Search C++ or Rust APIs'}
              placeholder={view === 'files' ? 'Search files…' : 'Search C++ symbols or Rust paths…'} value={query} onChange={(event) => setQuery(event.target.value)} />
              {query ? <button className="icon-button" aria-label="Clear search" onClick={() => { setQuery(''); change({ q: undefined }); }}><X size={15} /></button> : <kbd>/</kbd>}
            </div>
            <span className="catalog-result-count" role="status" title={view === 'symbols' ? 'Matching SDK symbol families. Overloads share one row; getters and setters share their field row.' : undefined}>
              {results ? `${number(results.total)} ${view === 'files' ? (results.total === 1 ? 'file' : 'files') : (results.total === 1 ? 'symbol' : 'symbols')}`
                : loading && <span className="skeleton-count" aria-label="Loading results" />}
            </span>
          </div>

          {view === 'symbols' ? <>
            <div className="filter-toolbar">
              <CatalogSelect label="Kind" value={selectedKind} valueLabel={selectedKind === 'all' ? 'All declarations' : kindLabel(selectedKind)}
                disabled={!data} onChange={(kind) => change({ kind })}
                options={[{ value: 'all', label: 'All declarations' }, ...Object.entries(data?.kinds ?? {}).sort(([a], [b]) => a.localeCompare(b))
                  .filter(([, count]) => count > 0).map(([kind, count]) => ({ value: kind, label: kindLabel(kind), count }))]} />
              <CatalogSelect label="Scope" value={selectedScope} valueLabel={scopeLabels[selectedScope] || selectedScope}
                disabled={!data} onChange={(scope) => change({ scope })}
                options={[{ value: 'all', label: 'All sources' }, ...Object.entries(scopeLabels)
                  .filter(([scope]) => scope !== 'all' && (data?.scopes?.[scope] ?? 0) > 0)
                  .map(([scope, label]) => ({ value: scope, label, count: data?.scopes?.[scope] }))]} />
              <CatalogSelect label="Coverage" value={selectedStatus}
                valueLabel={selectedStatus === 'all' ? 'All states' : selectedStatus === 'gaps' ? 'Missing / partial' : statusLabels[selectedStatus as Status] || selectedStatus}
                disabled={!data} onChange={(status) => change({ status })}
                options={[{ value: 'all', label: 'All states' },
                  { value: 'gaps', label: 'Missing / partial', count: gapStatuses.reduce((total, status) => total + (data?.counts[status] ?? 0), 0) },
                  ...statusOrder.filter((status) => (data?.counts[status] ?? 0) > 0)
                  .map((status) => ({ value: status, label: statusLabels[status], count: data?.counts[status] }))]} />
              <div className="filter-actions">
                {hasFilters && <button type="button" className="reset-filters" aria-label="Reset filters" onClick={() => {
                  optionsRef.current?.focus();
                  change({ category: undefined, kind: undefined, scope: undefined, status: undefined, differences: undefined, file: undefined, access: undefined, macros: undefined, constants: undefined });
                }}><RotateCcw size={15} aria-hidden="true" />Reset</button>}
                <Popover.Root>
                  <Popover.Trigger ref={optionsRef} className="catalog-select-trigger"><SlidersHorizontal size={15} aria-hidden="true" />Options <ChevronDown className="catalog-select-icon" size={15} aria-hidden="true" /></Popover.Trigger>
                  <Popover.Portal>
                    <Popover.Positioner sideOffset={6} align="end" className="catalog-select-positioner">
                      <Popover.Popup className="catalog-select-popup catalog-options" aria-label="Catalogue options">
                        <CatalogCheckbox title="Enum values and generated Rust constants. Macros are controlled separately." checked={showConstants} onChange={(event) => change({ constants: event.currentTarget.checked ? undefined : 'false', ...(isConstantKind(selectedKind) && !event.currentTarget.checked ? { kind: undefined } : {}) })}>Show constants</CatalogCheckbox>
                        <CatalogCheckbox checked={showMacros} onChange={(event) => change({ macros: event.currentTarget.checked ? 'true' : undefined, ...(selectedKind === 'macro' && !event.currentTarget.checked ? { kind: undefined } : {}) })}>Show macros</CatalogCheckbox>
                        <CatalogCheckbox checked={params.get('differences') === 'true'} onChange={(event) => change({ differences: event.currentTarget.checked ? 'true' : undefined })}>Platform differences</CatalogCheckbox>
                      </Popover.Popup>
                    </Popover.Positioner>
                  </Popover.Portal>
                </Popover.Root>
              </div>
            </div>
            {(params.get('file') || params.get('access')) && <div className="extra-filters">{params.get('file') && <span>File: <code>{params.get('file')}</code></span>}{params.get('access') && <span>Access: {params.get('access')}</span>}</div>}
          </> : <div className="filter-toolbar"><CatalogCheckbox checked={params.get('notes') === 'true'} onChange={(event) => change({ notes: event.currentTarget.checked ? 'true' : undefined })}>Only files with parser notes</CatalogCheckbox></div>}
          </div>

          <div className="table-container" aria-busy={loading}>
            {loading && results && <div className="catalog-progress" aria-hidden="true" />}
            {loading && !results && <ResultSkeleton />}
            {results && <div className="catalog-results" key={feedKey} inert={loading || !!error}>
              {data && data.total > 0 && <VirtualCatalogue rows={data.rows} grouped={data.grouped} hasMore={hasMore}
                showCategory={!category && !params.has('file')} collapsible={!hasFilters && !urlQuery}
                open={openSymbol} browse={(file) => change({ file })} />}
              {files && files.total > 0 && <VirtualFiles files={files.files} meta={meta} browse={(file) => {
                setQuery('');
                change({ q: undefined, file, view: undefined, status: undefined, category: undefined, kind: undefined, scope: undefined, access: undefined, differences: undefined, notes: undefined, macros: 'true', constants: undefined });
              }} />}
              {results.total === 0 && <div className="empty-state">
                <Search size={24} aria-hidden="true" />
                <h2>{view === 'files' ? 'No matching files' : 'No matching symbols'}</h2>
                <p>{view === 'files' ? 'Try a shorter path or remove the parser-notes filter.' : 'Try a shorter C++ name or remove a filter.'}</p>
                {view === 'symbols' && <button className="small-button" onClick={() => {
                  setQuery('');
                  change({ q: undefined, category: undefined, kind: undefined, scope: undefined, status: undefined, differences: undefined, file: undefined, access: undefined, macros: undefined, constants: undefined });
                }}>Reset filters</button>}
              </div>}
            </div>}
          </div>
          {(results || error) && <FeedEnd count={loadedCount} total={results?.total ?? 0}
            hasMore={hasMore} error={error} loadMore={loadMore} retry={retry} />}
        </div>
      </Tabs.Panel>
    </Tabs.Root>
    <footer className="catalog-footer">
      <Link href="/docs/custom-bindings/">Generate custom bindings <ArrowRight size={14} /></Link>
      <div className="catalog-snapshot">
        <a href={`${meta.sdkRepository}/tree/${meta.sdkRevision}`} target="_blank" rel="noreferrer">S2SDK <code>{meta.sdkRevision.slice(0, 8)}</code></a>
        <a href={`${meta.projectRepository}/tree/${meta.projectRevision}`} target="_blank" rel="noreferrer">Source2Rust <code>{meta.projectRevision.slice(0, 8)}</code></a>
        <span>{snapshot}</span>
      </div>
    </footer>
    <SymbolDetail id={selectedId} platform={platform} onPlatform={platform => change({ platform })} meta={meta} close={closeSymbol} open={openSymbol} />
  </div>;
}

function VirtualCatalogue({ rows, grouped, hasMore, showCategory, collapsible, open, browse }: {
  rows: SummaryRow[]; grouped: boolean; hasMore: boolean; showCategory: boolean; collapsible: boolean;
  open: (id: string) => void; browse: (file: string) => void;
}) {
  const [collapsed, setCollapsed] = useState<Set<string>>(() => new Set());
  const entries = useMemo(() => catalogueEntries(rows, grouped, collapsed), [rows, grouped, collapsed]);
  const keys = useMemo(() => entries.map((entry) => entry.key), [entries]);
  const estimate = useCallback((index: number) => entries[index].kind === 'source' ? 42 : entries[index].row.kind === 'enumerator' ? 58 : 84, [entries]);
  const { body, virtualizer, margin, onFocusCapture, onBlurCapture } = useWindowRows<HTMLTableSectionElement>(keys, estimate);
  const toggle = useCallback((id: string) => setCollapsed((previous) => {
    const next = new Set(previous);
    if (!next.delete(id)) next.add(id);
    return next;
  }), []);

  return <table className="catalog-table" role="table" aria-label="SDK declarations and Rust bindings"
    aria-colcount={2} aria-rowcount={hasMore ? -1 : entries.length + 1} onFocusCapture={onFocusCapture} onBlurCapture={onBlurCapture}>
    <thead role="rowgroup"><tr role="row" aria-rowindex={1}><th scope="col" role="columnheader">S2SDK declaration</th><th scope="col" role="columnheader">Rust API</th></tr></thead>
    <tbody ref={body} role="rowgroup" style={{ height: virtualizer.getTotalSize() }}>
      {virtualizer.getVirtualItems().map((item) => {
        const entry = entries[item.index];
        return <tr key={entry.key} role="row" aria-rowindex={item.index + 2} data-index={item.index} data-virtual-key={entry.key}
          ref={virtualizer.measureElement} className={`virtual-row ${entry.kind === 'source' ? 'source-group' : `symbol-row ${item.index % 2 ? 'row-alt' : ''}`}`}
          style={{ transform: `translateY(${item.start - margin}px)` }}>
          {entry.kind === 'source' ? <th colSpan={2} role="rowheader" aria-colspan={2}>
            {entry.source ? <button className="source-group-link" title={`Show declarations in ${entry.source}`} onClick={() => browse(entry.source)}>
              <FileCode2 size={15} aria-hidden="true" />
              {showCategory && <span className="source-group-category">{entry.category}</span>}
              <span className="source-group-path">{entry.source}</span><ChevronRight size={13} aria-hidden="true" />
            </button> : <span className="source-group-path">{entry.category}</span>}
          </th> : <SymbolRow row={entry.row} grouped={grouped} open={open} toggle={toggle}
            collapsible={collapsible && grouped && entry.row.members > 0} collapsed={collapsed.has(entry.row.id)} />}
        </tr>;
      })}
    </tbody>
  </table>;
}

function VirtualFiles({ files, meta, browse }: { files: FileEntry[]; meta: CatalogMeta; browse: (file: string) => void }) {
  const keys = useMemo(() => files.map((file) => file.path), [files]);
  const estimate = useCallback(() => 95, []);
  const { body, virtualizer, margin, onFocusCapture, onBlurCapture } = useWindowRows<HTMLDivElement>(keys, estimate);
  return <div className="file-list" role="list" aria-label="SDK source files" ref={body} style={{ height: virtualizer.getTotalSize() }}
    onFocusCapture={onFocusCapture} onBlurCapture={onBlurCapture}>
    {virtualizer.getVirtualItems().map((item) => <div key={item.key} role="listitem" data-index={item.index} data-virtual-key={item.key}
      className="virtual-file" ref={virtualizer.measureElement} style={{ transform: `translateY(${item.start - margin}px)` }}>
      <FileRow file={files[item.index]} meta={meta} browse={() => browse(files[item.index].path)} />
    </div>)}
  </div>;
}

const SymbolRow = memo(function SymbolRow({ row, open, grouped, collapsible, collapsed, toggle }: {
  row: SummaryRow; open: (id: string) => void; grouped: boolean; collapsible: boolean; collapsed: boolean; toggle: (id: string) => void;
}) {
  const compact = grouped && ['enumerator', 'field'].includes(row.kind);
  const callable = ['method', 'function', 'rpc'].includes(row.kind);
  return <>
    <td><div className="symbol-declaration" style={grouped ? { marginLeft: Math.min(row.depth, 2) * 12 } : undefined}>
      <div className="symbol-heading">
        {collapsible && <button className="group-toggle" onClick={() => toggle(row.id)} aria-expanded={!collapsed}
          aria-label={`${collapsed ? 'Expand' : 'Collapse'} ${row.name} members`} title={`${collapsed ? 'Expand' : 'Collapse'} members`}>
          <ChevronDown className="disclosure-chevron" size={15} aria-hidden="true" />
        </button>}
        <button className="symbol-name" aria-label={row.name} onClick={() => open(row.id)}><CodeName value={row.name} kind={row.kind} /></button>
        {row.constant && <code className="constant-value" title="Value from the generated binding">= {row.constant.value}</code>}
      </div>
      <div className="symbol-meta">
        <span className="symbol-kind">{kindLabel(row.kind)}</span>
        {!grouped && <><span aria-hidden="true">-</span><span className="symbol-source" title={row.source ? `${row.source}:${row.line}` : row.category}>{row.source ? `${row.source}:${row.line}` : row.category}</span></>}
        {row.members > 0 && <><span aria-hidden="true">-</span><span className="symbol-members">{row.members} {row.members === 1 ? 'member' : 'members'}</span></>}
        {row.access !== 'public' && <><span aria-hidden="true">-</span><span>{row.access}</span></>}
      </div></div></td>
    <td>{row.rust.length ? <div className="rust-cell">
      {row.bindings.map((binding, index) => <div className="rust-primary" key={binding.path}>
        {index === 0 ? <StatusLabel status={row.status} compact /> : <span className="binding-status-space" aria-hidden="true" />}
        <RustBinding path={binding.path} kind={binding.kind} open={() => open(row.id)} />
        <CopyButton value={binding.path} /></div>)}
      {(!compact || row.constant || row.platformDifference) && <div className="mapping-meta">
        {row.constant && <code className="constant-type">{row.constant.type}</code>}
        {!compact && <button className="mapping-more" onClick={() => open(row.id)}>{row.mappingCount > row.bindings.length ? `+${row.mappingCount - row.bindings.length} more ${row.mappingCount - row.bindings.length === 1 ? 'path' : 'paths'}` : callable ? 'View signature' : 'View declaration'} <ArrowUpRight size={11} /></button>}
        {row.platformDifference && <span className="platform-difference" role="img" aria-label="Differs by platform" title="Rust signatures, native layouts, values or availability differ between Linux and Windows"><ArrowLeftRight size={13} /></span>}
      </div>}
      </div> : <div className="mapping-missing">{row.status === 'constants-only' && row.enumCoverage ?
        <span className="status-label" title={statusDescriptions['constants-only']}><Braces size={16} aria-hidden="true" />{row.enumCoverage.available}/{row.enumCoverage.total} constants available</span>
        : <StatusLabel status={row.status} />}
        {(row.status === 'excluded' || row.status === 'unsupported') && <button className="mapping-more" onClick={() => open(row.id)}>Read the reason <ArrowUpRight size={12} /></button>}
        {row.platformDifference && <span className="target-note">Differs by platform</span>}
      </div>}</td>
  </>;
});

function FileRow({ file, meta, browse }: { file: FileEntry; meta: CatalogMeta; browse: () => void }) {
  return <article className="file-row"><FileCode2 size={20} /><div className="file-content"><a href={`${meta.sdkRepository}/blob/${meta.sdkRevision}/${file.path}`} target="_blank" rel="noreferrer"><code>{file.path}</code><ArrowUpRight size={13} /></a>
    <div className="file-meta"><span>{file.category}</span><span>{number(file.size)} bytes</span><span>{file.indexed ? `${number(file.symbols)} named declarations` : 'File inventory only'}</span></div>
    {file.issues.length > 0 && <details><summary><ChevronDown className="disclosure-chevron" size={15} aria-hidden="true" />{file.issues.length} parser {file.issues.length === 1 ? 'note' : 'notes'} - inspect before assuming completeness</summary><div>{file.issues.map((issue, i) => <p key={i}><a target="_blank" rel="noreferrer" href={`${meta.sdkRepository}/blob/${meta.sdkRevision}/${file.path}#L${issue.line}`}>Line {issue.line}</a><code>{issue.text}</code></p>)}</div></details>}
  </div>{file.symbols > 0 && <button className="small-button" onClick={browse}>Symbols <ArrowRight size={14} /></button>}</article>;
}

function CodeSnippet({ code, language }: { code: string; language: 'C++' | 'Protobuf' | 'Rust' }) {
  const [rendered, setRendered] = useState<{ code: string; html: string }>();
  useEffect(() => {
    let active = true;
    import('@/lib/sys-catalog/highlight').then(({ highlight }) => highlight(code, language))
      .then(html => { if (active) setRendered({ code, html }); }).catch(() => {});
    return () => { active = false; };
  }, [code, language]);
  return <div className="code-snippet">
    <div className="code-toolbar"><span><CodeXml size={15} aria-hidden="true" />{language}</span><CopyButton value={code} label={`${language} declaration`} /></div>
    {rendered?.code === code
      ? <div className="syntax-code not-fumadocs-codeblock" dangerouslySetInnerHTML={{ __html: rendered.html }} />
      : <pre className="syntax-code"><code>{code}</code></pre>}
  </div>;
}

function SymbolDetail({ id, platform, onPlatform, meta, close, open }: { id: string | null; platform: Platform; onPlatform: (platform: Platform) => void; meta: CatalogMeta; close: () => void; open: (id: string) => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [data, setData] = useState<DetailResponse>();
  const [error, setError] = useState('');
  const [memberQuery, setMemberQuery] = useState('');
  const [layer, setLayer] = useState('api');
  const [attempt, setAttempt] = useState(0);
  const [memberLimit, setMemberLimit] = useState(120);
  useLayoutEffect(() => {
    const panel = dialog.current;
    if (!panel) return;
    if (id && !panel.open) panel.showModal();
    if (!id && panel.open) panel.close();
  }, [id]);
  useEffect(() => {
    if (!id) return;
    const controller = new AbortController();
    setError('');
    symbolDetails(meta.snapshot, id, platform).then(result => {
      if (controller.signal.aborted) return;
      setData(result);
      setLayer(result.row.platforms[platform].rust.some((mapping) => mapping.layer === 'api') ? 'api' : result.row.platforms[platform].rust.some((mapping) => mapping.layer === 'raw') ? 'raw' : 'types');
    }).catch((reason) => { if (!controller.signal.aborted) setError(reason.message); });
    return () => controller.abort();
  }, [meta.snapshot, id, platform, attempt]);
  useEffect(() => {
    if (!id) return;
    setMemberQuery('');
    setMemberLimit(120);
    dialog.current?.scrollTo(0, 0);
  }, [id]);

  const row = data && (!id || data.row.id === id) ? data.row : undefined;
  const target = row && data?.platform === platform ? row.platforms[platform] : undefined;
  const allMembers = data?.members ?? [];
  const search = memberQuery.trim().toLowerCase();
  const members = allMembers.filter(member => member.name.slice((row?.name.length ?? 0) + 2).toLowerCase().includes(search));
  const enumCoverage = row?.enumCoverage?.[platform];
  const pathCount = new Set(target?.rust.map(mapping => mapping.path)).size;

  return <dialog ref={dialog} className="symbol-dialog" aria-label={row ? undefined : 'Symbol reference'} aria-labelledby={row ? 'symbol-detail-title' : undefined} onCancel={(event) => { event.preventDefault(); close(); }} onClick={(event) => { if (event.target === dialog.current) close(); }}>
    <div className="detail-panel"><div className="detail-top"><span><FileCode2 size={17} aria-hidden="true" />Symbol reference</span><button className="icon-button" onClick={close} aria-label="Close symbol details"><X size={20} /></button></div>
      {id && !row && !error && <div className="detail-skeleton" role="status" aria-label="Loading declaration"><span /><span /><span /></div>}
      {error && <div role="alert" className="error-message">{error} <button className="small-button" onClick={() => setAttempt(n => n + 1)}>Retry</button></div>}
      {row && <>
        {data?.parent && <button className="parent-link" onClick={() => open(data.parent!.id)}><ChevronLeft size={15} aria-hidden="true" />{data.parent.name}</button>}
        <h2 id="symbol-detail-title" aria-label={row.name}><CodeName value={row.name} kind={row.kind} /></h2>
        <div className="detail-meta">
          <span>{kindLabel(row.kind)} · {row.category} · {kindLabel(row.access)}</span>
          {target && target.status !== 'constants-only' && <StatusLabel status={target.status} />}
        </div>
        <div className="detail-target">
          <span><Monitor size={15} aria-hidden="true" />Target</span>
          <PlatformControl platform={platform} change={onPlatform} detailed />
        </div>
        {!target && !error && <div className="detail-skeleton" role="status" aria-label="Loading target"><span /><span /><span /></div>}
        {target && <div className="catalog-results" key={platform}>
          {target.status !== 'constants-only' && <section className="detail-section"><h3>Rust API {pathCount > 0 && <span>{number(pathCount)} {pathCount === 1 ? 'path' : 'paths'}</span>}</h3>
            {pathCount > 0 && target.status !== 'mapped' && <p className="status-explanation">{statusDescriptions[target.status]}</p>}
            {target.rust.length > 0 ? <><div className="layer-tabs" aria-label="Rust API layer">{['api', 'raw', 'types'].map((value) => <button key={value} aria-pressed={layer === value} onClick={() => setLayer(value)} disabled={!target.rust.some((mapping) => mapping.layer === value)}>{value === 'api' ? 'Ergonomic API' : value === 'raw' ? 'Raw calls' : 'Native types'}</button>)}</div>
              {target.rust.map((mapping, i) => mapping.layer === layer && <div className="mapping-card" key={`${mapping.path}-${mapping.receiver}-${i}`}>
                <div className="mapping-heading"><CodeName value={shortPath(mapping.path)} kind={['Getter', 'Setter', 'Method', 'Function'].includes(bindingKind(mapping, row.kind)) ? 'method' : row.kind} /><span className="binding-kind">{bindingKind(mapping, row.kind)}</span><CopyButton value={mapping.path} /></div>
                <CodeSnippet code={mapping.code ?? mapping.signature} language="Rust" />
                <div className="mapping-foot"><span>{mapping.signature.includes('unsafe fn') && <TriangleAlert size={14} aria-hidden="true" />}{mapping.signature.includes('unsafe fn') ? 'unsafe - native lifetime and thread rules apply' : mapping.layout ? `Size ${mapping.layout.size} B · alignment ${mapping.layout.align} B` : mapping.layer === 'types' ? 'Native type or constant' : 'Generated Rust API'}{mapping.receiver === 'const' ? ' · const view' : mapping.receiver === 'value' ? ' · owned value' : ''}</span>
                  <a target="_blank" rel="noreferrer" href={`${meta.projectRepository}/blob/${meta.projectRevision}/${mapping.file}#L${mapping.line}`}><FileCode2 size={14} aria-hidden="true" />Rust source <ArrowUpRight size={13} aria-hidden="true" /></a></div>
              </div>)}
            </> : <div className="detail-empty">
                <p>{target.status === 'unmapped' ? 'No bundled Sys binding matches this declaration.' : statusDescriptions[target.status]}</p>
                <a href={`${basePath}/rustdoc/source2rust_cs2/index.html`}>Browse the high-level CS2 SDK <ArrowRight size={13} /></a>
                <Link href="/docs/custom-bindings/">Generate a custom binding <ArrowRight size={13} /></Link></div>}
          </section>}

          {target.evidence.some((item) => item.status !== 'generated') && <section className="detail-section"><h3>Generator diagnostics</h3>
            {target.evidence.filter((item) => item.status !== 'generated').map((item, i) => <div className="diagnostic" key={i}><span>{item.status}</span><code>{item.declaration}</code><p>{item.reason}</p></div>)}</section>}

          {allMembers.length > 0 && <section className="detail-section">
            <h3>{enumCoverage ? 'Enum values' : 'Members'} <span>{enumCoverage
              ? `${number(enumCoverage.available)}/${number(enumCoverage.total)} constants available`
              : `${number(allMembers.length)} ${allMembers.length === 1 ? 'member' : 'members'}`}</span></h3>
            {allMembers.length > 8 && <label className="member-search"><Search size={15} aria-hidden="true" /><input
              aria-label={enumCoverage ? 'Filter enum values' : 'Filter members'}
              placeholder={enumCoverage ? 'Filter enum values…' : 'Filter methods, fields and nested types…'}
              value={memberQuery} onChange={(event) => { setMemberQuery(event.target.value); setMemberLimit(120); }} /></label>}
            <div className="member-list">
              {members.length === 0 && <p className="member-empty" role="status">No matching {enumCoverage ? 'values' : 'members'}.</p>}
              {members.slice(0, memberLimit).map(member => (
                <button key={member.id} onClick={() => open(member.id)}>
                  <CodeName value={member.name.slice(row.name.length + 2)} kind={member.kind} />
                  {member.constant && <code className="member-value" title={member.constant.type}>{member.constant.value}</code>}
                  <StatusLabel status={member.status} compact={!!enumCoverage} />
                  <ChevronRight className="member-chevron" size={15} aria-hidden="true" />
                </button>
              ))}
            </div>
            {members.length > memberLimit && <button className="small-button" onClick={() => setMemberLimit(n => n + 120)}>Show more members ({number(members.length - memberLimit)} remaining)</button>}
          </section>}

          {row.sources.length > 0 && <section className="detail-section"><h3>Native declarations <span>{row.sources.length} {row.sources.length === 1 ? 'source location' : 'source locations'}</span></h3>
            {row.sources.map((source, i) => <div className="source-card" key={i}><a className="source-heading" target="_blank" rel="noreferrer" href={`${meta.sdkRepository}/blob/${meta.sdkRevision}/${source.file}#L${source.line}`}><FileCode2 size={15} aria-hidden="true" /><span>{source.file}:{source.line}</span><ArrowUpRight size={13} aria-hidden="true" /></a>
              <CodeSnippet code={source.code ?? source.signature} language={source.file.endsWith('.proto') ? 'Protobuf' : 'C++'} />
              {source.condition && <details><summary><ChevronDown className="disclosure-chevron" size={15} aria-hidden="true" />Preprocessor context</summary><CodeSnippet code={source.condition} language="C++" /></details>}
              {(source.template || source.parseError) && <p className="detail-hint">{source.template ? 'Template declaration. Concrete instantiations have separate bindings. ' : ''}{source.parseError ? 'Syntax recovery was needed here; inspect the source.' : ''}</p>}</div>)}
          </section>}
          {target.evidence.length > 0 && <details className="evidence-details"><summary><ChevronDown className="disclosure-chevron" size={15} aria-hidden="true" /><ClipboardList size={15} aria-hidden="true" />Coverage report ({target.evidence.length})</summary>{target.evidence.map((item, i) => <div key={i}><span>{item.status}</span><code>{item.declaration}</code><p>{item.reason}</p></div>)}</details>}
        </div>}
      </>}
    </div>
  </dialog>;
}
