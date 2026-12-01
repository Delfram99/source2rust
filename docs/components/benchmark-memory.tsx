import { cache } from 'react';
import { ChevronRight } from 'lucide-react';
import { readMemoryMeasurements } from '@/lib/benchmark-memory';
import { BotMemoryChart } from './benchmark-bots';
import styles from './benchmark-memory.module.css';

const measurements = cache(readMemoryMeasurements);
const signed = new Intl.NumberFormat('en-US', { signDisplay: 'exceptZero', minimumFractionDigits: 2, maximumFractionDigits: 2 });

export function BotMemory() {
  return <BotMemoryChart series={measurements().bots} />;
}

export function FirstSysMemory() {
  const { pairs } = measurements();
  const limit = Math.max(2, 2 * Math.ceil(Math.max(...pairs.map(({ difference }) => Math.abs(difference))) / 2));
  const ticks = [-limit, -limit / 2, 0, limit / 2, limit];

  return (
    <figure className={`not-prose ${styles.figure}`} aria-labelledby="first-sys-rss">
      <figcaption className={styles.figureHeader}>
        <span className={styles.title} id="first-sys-rss">First Sys connection relative to an idle server</span>
        <p className={styles.subtitle}>30-second RSS change on the Sys server minus the change on its paired idle server.</p>
      </figcaption>
      <div className={styles.differencePlot}>
        <div className={styles.differenceHeader} aria-hidden="true">
          <span>Pair</span>
          <div className={styles.direction}><span>Below idle</span><span>Above idle</span></div>
          <span>Diff. (MiB)</span>
        </div>
        <div className={styles.runRows}>
          <div className={styles.guides} aria-hidden="true">
            {ticks.map((tick, i) => <i key={tick} data-zero={tick === 0} style={{ left: `${i * 25}%` }} />)}
          </div>
          {pairs.map(({ run, difference }) => (
            <div className={styles.runRow} key={run} role="img"
              aria-label={`Run ${run}: ${signed.format(difference)} MiB relative to idle.`}>
              <span>Run {run}</span>
              <span className={styles.track}>
                <i className={styles.bar} data-negative={difference < 0}
                  style={{ width: `${Math.abs(difference) / limit * 50}%` }} />
              </span>
              <span className={styles.delta}>{signed.format(difference)}</span>
            </div>
          ))}
        </div>
        <div className={styles.deltaAxis} aria-hidden="true">
          {ticks.map((tick, i) => <span key={tick} style={{ left: `${i * 25}%` }}>{tick > 0 ? '+' : ''}{tick}</span>)}
        </div>
      </div>
      <details className={styles.details}>
        <summary><ChevronRight className="size-4" aria-hidden="true" />Show paired readings</summary>
        <table>
          <caption className="sr-only">RSS change after 30 seconds, in MiB</caption>
          <thead><tr><th scope="col">Pair</th><th scope="col">Idle (MiB)</th><th scope="col">Sys (MiB)</th><th scope="col">Diff. (MiB)</th></tr></thead>
          <tbody>{pairs.map(({ run, idle, connected, difference }) => (
            <tr key={run}><th scope="row">Run {run}</th><td>{signed.format(idle)}</td><td>{signed.format(connected)}</td><td>{signed.format(difference)}</td></tr>
          ))}</tbody>
        </table>
      </details>
    </figure>
  );
}
