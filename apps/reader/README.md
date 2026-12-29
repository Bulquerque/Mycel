# Mycel Reader · R0.5

Open a fixed passage and check its signed revision in a browser. This developer preview uses a [synthetic fixture](../reader-export/fixture) with one genesis revision, one patch and a nested paragraph. The text 古𠮷野。 exercises a character outside the Basic Multilingual Plane. This sample makes no claim about historical sources.

## Run from the repository root

Use [Node 24](../../.nvmrc), npm and [Rust via rustup](../../rust-toolchain.toml). Install the browser target and matching wasm-bindgen CLI once.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
```

Start with one command.

```sh
npm --prefix apps/reader start
```

Open the printed URL, usually <http://127.0.0.1:5173/Mycel/reader/>. The first build needs access to package registries. Startup installs the locked npm dependencies, runs the Rust exporter, builds the WASM adapter and starts Vite. Use `npm --prefix apps/reader run dev` to repeat the build without reinstalling npm dependencies.

1. Choose **複製段落連結** to copy the fixed revision and nested block link. Open it in another tab.
2. Choose **驗證此版本** to load the evidence and WASM module. Rust verifies the signature and replays the state. The client compares document and revision IDs, state hash and ordered block text against the native export.
3. Change the last segment to `blk%3Amissing`. The page should report an unavailable passage and offer a route back.

## Reproduce the checks

```sh
cargo test --locked -p reader-export
cd apps/reader
npm ci --ignore-scripts
npm run build
npx playwright install --with-deps chromium --only-shell
npm run smoke
```

For an existing Chromium installation, skip the browser download and set `CHROMIUM_PATH` to its executable when running the smoke test. The [CI workflow](../../.github/workflows/reader.yml) runs the [browser check](smoke.mjs) against the production build under the Pages project prefix. It tests delayed evidence loading, a fixed nested passage, native and browser agreement, narrow-screen overflow, a missing block, a modified patch and an incorrect evidence ID.

## Scope

The [exporter](../reader-export/src/main.rs) writes [v1 resources](../../READER-API.en.md) to `public/v1/`. The view includes the exporter's `state_hash` for comparison. The [shared verifier](../reader-export/src/lib.rs) accepts one signed genesis revision and its single patch, each at most 64 KiB. The original object bytes go directly to Rust. The published fixture uses a public test identity and must never serve as a trust anchor.

The generated directory, `src/wasm/` and `dist/` are ignored. This smoke build does not deploy to Pages. Full collections and profiles follow in R0.6–R0.11. Portable offline quotation checks belong to R4.
