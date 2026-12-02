'use client';

import { useCallback, useLayoutEffect, useMemo, useRef, useState, type FocusEvent } from 'react';
import { defaultRangeExtractor, useWindowVirtualizer, type Range } from '@tanstack/react-virtual';

export function useWindowRows<T extends HTMLElement>(keys: string[], estimateSize: (index: number) => number) {
  const body = useRef<T>(null);
  const [margin, setMargin] = useState(0);
  const [focused, setFocused] = useState<string>();
  const indices = useMemo(() => new Map(keys.map((key, index) => [key, index])), [keys]);
  const rangeExtractor = useCallback((range: Range) => {
    const visible = defaultRangeExtractor(range);
    const index = focused === undefined ? undefined : indices.get(focused);
    return index === undefined ? visible : [...new Set([...visible, index])].sort((a, b) => a - b);
  }, [focused, indices]);
  const getItemKey = useCallback((index: number) => keys[index], [keys]);
  const virtualizer = useWindowVirtualizer<HTMLElement>({
    count: keys.length, estimateSize, getItemKey, overscan: 8, scrollMargin: margin, rangeExtractor,
  });

  useLayoutEffect(() => {
    let width = 0;
    const update = () => {
      if (!body.current) return;
      setMargin(body.current.getBoundingClientRect().top + window.scrollY);
      const nextWidth = body.current.clientWidth;
      if (width && width !== nextWidth) virtualizer.measure();
      width = nextWidth;
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(document.body);
    window.addEventListener('resize', update);
    return () => { observer.disconnect(); window.removeEventListener('resize', update); };
  }, [virtualizer]);

  const onFocusCapture = useCallback((event: FocusEvent<HTMLElement>) => {
    setFocused((event.target as HTMLElement).closest<HTMLElement>('[data-virtual-key]')?.dataset.virtualKey);
  }, []);
  const onBlurCapture = useCallback((event: FocusEvent<HTMLElement>) => {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setFocused(undefined);
  }, []);

  return { body, virtualizer, margin, onFocusCapture, onBlurCapture };
}
