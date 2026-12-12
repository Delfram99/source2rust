'use client';

import { useId, useState } from 'react';
import type { BotSeries } from '@/lib/benchmark-memory';
import styles from './benchmark-memory.module.css';

const phases = [
  { label: 'Empty server', tick: 'Empty' },
  { label: '30 bots', tick: '30 bots' },
  { label: '5 s after kick', tick: '+5 s' },
  { label: '30 s after kick', tick: '+30 s' },
];
const format = new Intl.NumberFormat('en-US', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const x = (index: number) => 9 + index * 82 / (phases.length - 1);

export function BotMemoryChart({ series }: { series: BotSeries[] }) {
  const titleId = useId();
  const [phase, setPhase] = useState<number | null>(null);
  const readings = series.flatMap((stack) => stack.readings);
  const bottom = Math.floor(Math.min(...readings.map((v) => v.low)) / 100) * 100;
  const top = Math.max(bottom + 100, Math.ceil(Math.max(...readings.map((v) => v.high)) / 100) * 100);
  const ticks = Array.from({ length: 1 + (top - bottom) / 100 }, (_, i) => bottom + i * 100);
  const y = (value: number) => 24 + (top - value) / (top - bottom) * 69;

  return (
    <figure className={`not-prose ${styles.figure}`} aria-labelledby={titleId}>
      <figcaption className={styles.figureHeader}>
        <span className={styles.title} id={titleId}>Server memory before, during and after a 30-bot session</span>
        <p className={styles.subtitle}>Points show median process RSS in MiB. Select a point to see the lowest and highest run medians.</p>
      </figcaption>
      <div className={styles.panels}>
        {series.map(({ label, readings }) => {
          const selected = phase === null ? null : readings[phase];
          const points = (key: 'low' | 'median' | 'high') => readings.map((v, i) => `${x(i)},${y(v[key])}`);
          const band = [...points('high'), ...points('low').reverse()].join(' ');
          return (
            <div className={styles.panel} key={label} role="group" aria-label={label}>
              <div className={styles.panelHeading}>
                <span>{label}</span>
                {selected && <span className={styles.rangeReadout}>Range {format.format(selected.low)} - {format.format(selected.high)}</span>}
              </div>
              <div className={styles.trend} role="radiogroup" aria-label={`Compare phases for ${label}`}>
                {ticks.map((tick) => (
                  <span key={tick} className={styles.gridline} aria-hidden="true" style={{ top: `${y(tick)}%` }}>
                    <span>{tick.toLocaleString('en-US')}</span>
                  </span>
                ))}
                <svg className={styles.drawing} viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
                  <polygon points={band} className={styles.band} />
                  {phase !== null && <line x1={x(phase)} x2={x(phase)} y1="22" y2="95" className={styles.phaseGuide} />}
                  <polyline points={points('median').join(' ')} className={styles.trendLine} />
                </svg>
                {readings.map((v, i) => (
                  <label key={phases[i].label} className={styles.point} style={{ left: `${x(i)}%`, top: `${y(v.median)}%` }}>
                    <input type="radio" name={`${titleId}-${label}`} checked={phase === i} onChange={() => setPhase(i)}
                      aria-label={`${phases[i].label}: median ${format.format(v.median)} MiB, range ${format.format(v.low)} to ${format.format(v.high)} MiB`} />
                    <span className={styles.pointMark} />
                    <span className={styles.pointValue}>{format.format(v.median)}</span>
                  </label>
                ))}
              </div>
              <div className={styles.phaseAxis} aria-hidden="true">
                {phases.map(({ tick }, i) => <span key={tick} data-selected={phase === i} style={{ left: `${x(i)}%` }}>{tick}</span>)}
              </div>
            </div>
          );
        })}
      </div>
    </figure>
  );
}
