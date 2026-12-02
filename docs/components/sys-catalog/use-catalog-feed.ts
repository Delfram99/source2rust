'use client';

import { useCallback, useEffect, useMemo, useState } from 'react';
import { selectFiles, selectSymbols } from '@/lib/sys-catalog/client';
import type { FileEntry } from '@/lib/sys-catalog/catalog-types';

interface Feed {
  key: string;
  view: string;
  symbols?: Awaited<ReturnType<typeof selectSymbols>>;
  files?: FileEntry[];
}

export function useCatalogFeed(snapshot: string, view: string, query: string) {
  const [attempt, setAttempt] = useState(0);
  const [limit, setLimit] = useState(80);
  const key = [snapshot, view, query, attempt].join('|');
  const [feed, setFeed] = useState<Feed>();
  const [failure, setFailure] = useState<{ key: string; message: string }>();
  useEffect(() => {
    let active = true;
    setFailure(undefined);
    const params = new URLSearchParams(query);
    const request = view === 'files'
      ? selectFiles(snapshot, params).then(files => ({ key, view, files }))
      : selectSymbols(snapshot, params).then(symbols => ({ key, view, symbols }));
    request.then(value => {
      if (!active) return;
      setLimit(80);
      setFeed(value);
    }).catch(() => {
      if (active) setFailure({ key, message: 'Could not load the current results.' });
    });
    return () => { active = false; };
  }, [key, snapshot, view, query]);
  const current = feed?.view === view ? feed : undefined;
  const fresh = current?.key === key;
  const error = !fresh && failure?.key === key ? failure.message : undefined;
  const symbols = current?.symbols;
  const allFiles = current?.files;
  const data = useMemo(() => symbols && { ...symbols, rows: symbols.rows.slice(0, limit), total: symbols.rows.length }, [symbols, limit]);
  const files = useMemo(() => allFiles && { files: allFiles.slice(0, limit), total: allFiles.length }, [allFiles, limit]);
  const loadMore = useCallback(() => setLimit(count => count + 80), []);
  const retry = useCallback(() => setAttempt(count => count + 1), []);
  return {
    key: current?.key,
    data,
    files,
    loading: !fresh && !error,
    error,
    hasMore: fresh && (data?.total ?? files?.total ?? 0) > limit,
    loadMore,
    retry,
  };
}
