# Source2Rust documentation

Documentation site built with [Fumadocs](https://www.fumadocs.dev/) and Next.js.
It is a separate, private npm package; the Rust workspace does not depend on it.
The initial app was generated with the official Fumadocs static export template.

## Local development

Use Node.js 24 or newer and the Rust toolchain pinned in `../rust-toolchain.toml`.
From this directory:

```sh
npm ci
npm run dev
```

Open [localhost:3000](http://localhost:3000).
The root immediately redirects to `/docs/`, including on static hosts and when
JavaScript is disabled. There is no separate landing page.

## Write documentation

- Add Markdown/MDX pages in `content/docs/` with `title` and `description` frontmatter.
- Set sidebar order in `content/docs/meta.json`.
- Use relative MDX links, such as `./first-plugin.mdx`, in Markdown links.
- In JSX components such as `Card`, use route paths, such as `/docs/first-plugin`.
- Label code fences with their language, such as `rust`, `toml` or `sh`.
- Configure site navigation in `lib/layout.shared.tsx`.
- Keep Quick Start focused on installation and the first successful load.
  Put configuration and maintenance details in `content/docs/server-setup.mdx`.
- Use the built-in `Steps`/`Step`, `Callout` and `Cards`/`Card` components for
  procedures, prerequisites and related guides. They are available in MDX.
- Use `Accordions`/`Accordion` for optional reference details and troubleshooting.
  Keep essential instructions visible outside collapsed sections.
- Use `Tabs`/`Tab` for platform differences. All OS tabs use
  `items={['Windows', 'Linux']}`, `groupId="rs-server-platform"`, `persist`,
  and explicit `value="Windows"` / `value="Linux"` panels so the selection is shared.
  Keep common instructions outside the tabs.
- Use `Files`/`Folder`/`File` for directory layouts, opening the relevant folders
  with `defaultOpen`. Keep unrelated files out of the example.
- Group related source files with `CodeBlockTabs`, `CodeBlockTabsList`,
  `CodeBlockTabsTrigger` and `CodeBlockTab`. Give each file its own value and
  a language-tagged code fence; code tabs do not share the OS selection.
- Set a page's `icon` frontmatter to `Rocket`, `Settings2`, `CircleHelp`, `Hammer` or `Plug`.
  Add named icon imports to `lib/source.ts` when introducing new sections.
- The built-in `clerk` table of contents follows heading depth (`##`, `###`).
  Use `###` for real subsections; a page containing only `##` has a straight track.
- Brand colors are shared theme variables in `app/global.css`, with separate
  light and dark values for readable orange highlights.
- Logo and favicon assets are in `public/`; their URLs respect the deployment base path.
- The game selector uses Fumadocs' popover with CS2 selected and the other games
  disabled. Game icons in `public/games/` come from Valve's official Steam
  Community pages for [CS2](https://steamcommunity.com/app/730),
  [Deadlock](https://steamcommunity.com/app/1422450) and
  [Dota 2](https://steamcommunity.com/app/570). Game names and icons belong to Valve.

Fumadocs generates syntax highlighting, the sidebar, table of contents and search
index at build time. Search runs in the browser; hosting needs no Node.js server.

## Sys API catalogue

The [Sys API catalogue](content/docs/sys-catalog.mdx) maps S2SDK declarations to
the bundled bindings for each target. Normal builds validate the SDK gitlink,
binding configuration, native binding inputs, both coverage reports and the generated Rust sources against
`data/sys-catalog.json.gz`. They export static search indexes and symbol
details; Python and an application server are unnecessary for hosting.

After updating S2SDK or regenerating Sys, refresh the snapshot from `docs/`
with initialized submodules and Python 3.12+ on Windows or Linux:

```sh
python -m pip install -r scripts/catalog/requirements.txt
python scripts/catalog/build_catalog.py
python -m unittest discover -s scripts/catalog
npm run build:catalog
```

The importer reads declarations from tracked headers and protobuf schemas.
Overloads share a symbol page. Source files list parser notes where syntax
recovery was necessary. Generated bindings without an exact source match
are browsable under **Scope → Generated bindings**.

## Rust API reference

The **Rust API** navigation link opens the CS2 SDK's rustdoc reference in a new
tab. The common SDK and supporting public crates are available in rustdoc's crate
navigation. This reference is built from the same checkout as the guides; it does
not depend on the crates being published on docs.rs.

`npm run dev` and `npm run build` first run `npm run build:api`. The script runs
`cargo doc --locked --no-deps` for the seven public SDK crates with warnings denied,
then copies the generated reference to `public/rustdoc/`. It uses
`../target/docs-api/` for Cargo artifacts and requires no C++ SDK submodules.
Both generated directories are ignored by Git.

Rustdoc uses the site's SVG favicon and its 32×32 PNG fallback through its HTML header option,
including nested API pages. The favicon URL respects `NEXT_PUBLIC_BASE_PATH`;
changing the deployment prefix requires rebuilding both guides and API docs.

After changing Rust API comments during a dev session, run `npm run build:api`
again. Rustdoc has its own API search; Fumadocs search covers the guides.

## Verify and build

```sh
npm run types:check
npm run build
npm start
```

The static site, including rustdoc under `out/rustdoc/`, is exported to `out/`.
`npm start` serves it at `http://localhost:8080`.
Use `npm start -- --port 3000` to choose a different port.
Generated output, dependencies and caches are ignored by Git. Commit
`package-lock.json` to keep installs reproducible.

## Prepare for GitHub Pages

For a project site at `https://delfram99.github.io/source2rust/`, set
`NEXT_PUBLIC_BASE_PATH=/source2rust` **when building**:

```sh
NEXT_PUBLIC_BASE_PATH=/source2rust npm run build
```

In PowerShell:

```powershell
$env:NEXT_PUBLIC_BASE_PATH = "/source2rust"
npm run build
Remove-Item Env:NEXT_PUBLIC_BASE_PATH
```

Upload the contents of `out/` with GitHub's Pages artifact action when deployment
is configured. For a custom domain at its root, leave the variable unset.
The same build-time setting configures Next.js asset paths and the static search
request. Pages use trailing slashes so direct links resolve to `index.html`.

To preview a prefixed build locally, serve the parent directory with the exported
site mounted at `/source2rust/`. For the default `npm start` preview, build with
the variable unset.

Deployment is not enabled by this setup. Repository Pages settings and a workflow
can be added when the documentation is ready to publish.
