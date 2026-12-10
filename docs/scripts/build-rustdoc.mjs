import { execFileSync } from 'node:child_process';
import { cp, mkdir, rm, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { resolve, relative, isAbsolute } from 'node:path';

const siteRoot = fileURLToPath(new URL('../', import.meta.url));
const repoRoot = resolve(siteRoot, '..');
const targetDir = resolve(repoRoot, 'target/docs-api');
const generatedDocs = resolve(targetDir, 'doc');
const publicDocs = resolve(siteRoot, 'public/rustdoc');
const headerFile = resolve(targetDir, 'rustdoc-head.html');
const pages = process.argv.includes('--pages');
const basePath = pages ? process.env.PAGES_BASE_PATH : process.env.NEXT_PUBLIC_BASE_PATH;
const faviconBase = encodeURI(`${basePath ?? ''}/rs-favicon`).replaceAll('&', '&amp;');
const faviconTag = `<link rel="icon" type="image/png" sizes="32x32" href="${faviconBase}.png">
<link rel="icon" type="image/svg+xml" sizes="any" href="${faviconBase}.svg">`;
const rustdocFlags = process.env.CARGO_ENCODED_RUSTDOCFLAGS !== undefined
  ? process.env.CARGO_ENCODED_RUSTDOCFLAGS.split('\x1f')
  : (process.env.RUSTDOCFLAGS ?? '').split(/\s+/).filter(Boolean);

// Keep generated API docs isolated from the workspace's normal Cargo output.
for (const [parent, directory] of [[targetDir, generatedDocs], [siteRoot, publicDocs]]) {
  const path = relative(parent, directory);
  if (!path || path.startsWith('..') || isAbsolute(path)) {
    throw new Error(`Generated documentation path is outside its parent: ${directory}`);
  }
}

const packages = [
  'source2rust-cs2',
  'source2rust-sdk',
  'source2rust-sys',
  'source2rust-runtime',
  'source2rust-host',
  'source2rust-macros',
  'source2rust-abi',
  'source2rust-keyvalues-serde',
];

await mkdir(targetDir, { recursive: true });
await writeFile(headerFile, `${faviconTag}\n`);
await rm(generatedDocs, { recursive: true, force: true });
execFileSync('cargo', [
  'doc', '--locked', '--no-deps', '--target-dir', targetDir,
  ...packages.flatMap((name) => ['--package', name]),
], {
  cwd: repoRoot,
  stdio: 'inherit',
  env: {
    ...process.env,
    // Cargo's encoded form preserves the header path when the checkout contains spaces.
    CARGO_ENCODED_RUSTDOCFLAGS: [
      ...rustdocFlags, '-D', 'warnings', '--html-in-header', headerFile,
      '--extend-css', resolve(siteRoot, 'app/site-scale.css'),
    ].join('\x1f'),
  },
});

// This crate's README links to the license files relative to its rustdoc page.
await Promise.all(['LICENSE-APACHE', 'LICENSE-MIT'].map((name) => cp(
  resolve(repoRoot, 'external/keyvalues-serde', name),
  resolve(generatedDocs, 'keyvalues_serde', name),
)));

// Stable rustdoc does not generate the root index linked by its help page.
await writeFile(resolve(generatedDocs, 'index.html'), `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta http-equiv="refresh" content="0; url=source2rust_cs2/index.html">
  <title>Source2Rust API</title>
  ${faviconTag}
</head>
<body>
  <p><a href="source2rust_cs2/index.html">Open the Source2Rust CS2 API reference.</a></p>
</body>
</html>
`);

if (pages) {
  for (const icon of ['rs-favicon.svg', 'rs-favicon.png']) {
    await cp(resolve(siteRoot, 'public', icon), resolve(generatedDocs, icon));
  }
  console.log(`GitHub Pages site generated in ${generatedDocs}`);
} else {
  await rm(publicDocs, { recursive: true, force: true });
  await cp(generatedDocs, publicDocs, { recursive: true });
  console.log('Rust API reference generated in public/rustdoc/.');
}
