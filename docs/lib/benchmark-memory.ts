import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { strFromU8, unzipSync } from 'fflate';

const summary = 'summary.csv';
const firstUse = 'first-use.csv';
const phases = ['empty', 'with_bots', 'after_5s', 'after_30s'];
const stacks = [
  ['vanilla', 'Clean CS2'],
  ['metamod', 'Metamod only'],
  ['sdk', 'SDK core'],
  ['sdk-sys', 'SDK + unused Sys'],
];

export type BotSeries = {
  label: string;
  readings: { low: number; median: number; high: number }[];
};

function readRows(file: Uint8Array) {
  const [header, ...lines] = strFromU8(file).trim().split(/\r?\n/);
  const columns = header.split(',');
  return lines.map((line) => {
    const cells = line.split(',');
    return Object.fromEntries(columns.map((key, index) => [key, cells[index]]));
  });
}

function mib(row: Record<string, string>, key: string) {
  const value = Number(row[key]) / 1024;
  if (!row[key]?.trim() || !Number.isFinite(value)) throw new Error(`Invalid benchmark value: ${key}`);
  return value;
}

export function readMemoryMeasurements() {
  const zip = readFileSync(join(process.cwd(), 'measurements/cs2-linux-x64-memory.zip'));
  const files = unzipSync(zip, { filter: ({ name }) => name === summary || name === firstUse });
  const botRows = readRows(files[summary]).filter((row) => row.workload === 'bots');

  const bots: BotSeries[] = stacks.map(([stack, label]) => ({
    label,
    readings: phases.map((phase) => {
      const row = botRows.find((entry) => entry.stack === stack && entry.phase === phase);
      if (!row) throw new Error(`Missing benchmark: ${stack}/${phase}`);
      return { low: mib(row, 'min_rss_kib'), median: mib(row, 'median_rss_kib'), high: mib(row, 'max_rss_kib') };
    }),
  }));
  const pairs = readRows(files[firstUse]).map((row) => ({
    run: row.block,
    idle: mib(row, 'idle_change_kib'),
    connected: mib(row, 'first_use_change_kib'),
    difference: mib(row, 'difference_in_changes_kib'),
  }));

  return { bots, pairs };
}
