import { copyFile, glob } from 'node:fs/promises';
import { join, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

// Next's static router requests dotted segment filenames. On Windows the
// exporter can emit the same segments as nested directories.
if (process.platform === 'win32') {
  const docs = fileURLToPath(new URL('../out/docs/', import.meta.url));
  for await (const path of glob('**/__next.*/**/*.txt', { cwd: docs })) {
    const parts = path.split(sep);
    const segment = parts.findIndex(part => part.startsWith('__next.'));
    const name = parts.slice(segment).join('.');
    await copyFile(join(docs, path), join(docs, ...parts.slice(0, segment), name));
  }
}
