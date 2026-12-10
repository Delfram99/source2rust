# Source2Rust documentation

The local documentation site includes the plugin guides, the Sys API catalogue, and the Rust API reference.

## Run locally

Use Node.js 24 or newer and the repository's [Rust toolchain](../rust-toolchain.toml). Run these commands from the `docs/` directory.

```sh
npm ci
npm run dev
```

Open [localhost:3000](http://localhost:3000). Edit guides in [content/docs](content/docs/) and set their sidebar order in [meta.json](content/docs/meta.json).

## Build

- `npm run build:api` regenerates rustdoc after changes to Rust documentation comments.
- `npm run build` builds the full site, including rustdoc, in `out/`.
- `npm start` serves the built site at [localhost:8080](http://localhost:8080).
