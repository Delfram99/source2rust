'use client';

import { Select } from '@base-ui/react/select';
import { Check, ChevronDown } from 'lucide-react';
import { useLayoutEffect, useRef } from 'react';

interface Option {
  value: string;
  label: string;
  count?: number;
}

export function CatalogSelect({ label, value, valueLabel, options, disabled, onChange }: {
  label: string;
  value: string;
  valueLabel?: string;
  options: Option[];
  disabled?: boolean;
  onChange: (value: string) => void;
}) {
  const clip = useRef<HTMLSpanElement>(null);
  const measure = useRef<HTMLSpanElement>(null);
  const selectedLabel = valueLabel ?? options.find(option => option.value === value)?.label ?? value;

  useLayoutEffect(() => {
    const clipElement = clip.current;
    const text = measure.current;
    if (!clipElement || !text) return;

    const resize = () => clipElement.style.setProperty('--value-width', `${text.getBoundingClientRect().width}px`);
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(text);
    return () => observer.disconnect();
  }, []);

  return <div className="catalog-filter">
    <Select.Root value={value} items={options} disabled={disabled} modal={false} onValueChange={(next) => { if (next) onChange(next); }}>
      <Select.Trigger className="catalog-select-trigger" aria-label={label}>
        <span className="catalog-select-label">{label}</span>
        <Select.Value ref={clip} className="catalog-select-value" title={selectedLabel}>
          {selectedLabel}
          <span className="catalog-select-measure" ref={measure} aria-hidden="true">{selectedLabel}</span>
        </Select.Value>
        <Select.Icon className="catalog-select-icon"><ChevronDown size={15} aria-hidden="true" /></Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Positioner sideOffset={6} align="start" alignItemWithTrigger={false} className="catalog-select-positioner">
          <Select.Popup className={`catalog-select-popup${label === 'Subsystem' ? ' subsystem-popup' : ''}`}>
            <Select.List className="catalog-select-list">
              {options.map((option) => <Select.Item key={option.value} value={option.value} className="catalog-select-option">
                <Select.ItemText>{option.label}</Select.ItemText>
                <span className="catalog-select-meta">
                  {option.count !== undefined && <span className="catalog-select-count">{option.count.toLocaleString('en-US')}</span>}
                  <Select.ItemIndicator className="catalog-select-check"><Check size={14} /></Select.ItemIndicator>
                </span>
              </Select.Item>)}
            </Select.List>
          </Select.Popup>
        </Select.Positioner>
      </Select.Portal>
    </Select.Root>
  </div>;
}
