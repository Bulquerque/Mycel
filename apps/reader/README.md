# Mycel Reader · R0.8

Browse 23 revisions of the Mycel specification, open the source file at its original Git commit and verify the imported text in your browser.

## Run from the repository root

Use a full Git clone, [Node 24](../../.nvmrc), npm and [Rust via rustup](../../rust-toolchain.toml). For a shallow clone, run `git fetch --unshallow` first. The build reads historical blobs from the local repository. The static client needs no Git installation.

Install the browser target and matching wasm-bindgen CLI once.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
```

Start with one command.

```sh
npm --prefix apps/reader start
```

Open the printed URL, usually <http://127.0.0.1:5173/Mycel/reader/>. The first build needs access to package registries. Startup installs the locked npm dependencies, runs the Rust exporter, builds the WASM adapter and starts Vite. Use `npm --prefix apps/reader run dev` to repeat the build without reinstalling npm dependencies.

1. **協定歷史** opens the latest imported revision. Use **選擇修訂版本** to switch snapshots. The full SHA under **Git 提交** links to the original file.
2. Choose **複製段落連結** and open the link in another tab. It pins the selected revision and block.
3. Choose **驗證此版本** to fetch the evidence and WASM module. Rust verifies and replays the history. The client compares the result with the displayed text, IDs, state hash and source metadata.

The **測試文集** tab (`#/demo`) keeps the [synthetic example](../reader-export/fixture) from R0.5. Its nested paragraph 古𠮷野。 exercises a character outside the Basic Multilingual Plane. Change the final block segment of its copied link to `blk%3Amissing` to test recovery.

## Protocol import

The [signed records](../reader-export/fixture/protocol.json) pin the [initial Traditional Chinese draft](https://github.com/MycelLayer/Mycel/blob/54568a253bc4916ff1d4f0c636637de37f7f74d1/PROTOCOL.md) and 22 subsequent English snapshots. To inspect the English lineage, run the following and read from the oldest commit up.

```sh
git log --follow --format='%H' --name-status 51b1a26ec6613c1b6a66beee07be35287bb5a921 -- PROTOCOL.en.md
```

The English path began as `protocol.md`, became `PROTOCOL.en.md`, moved temporarily to `README.md` and returned to `PROTOCOL.en.md`. Moves with identical file contents remain distinct. Each Mycel parent points to the previous imported snapshot. Intervening Git commits and parallel translations are outside this chain. New commits do not enter it automatically.

The [importer](../reader-export/src/specification.rs) reads each UTF-8 blob with `git cat-file blob` and preserves the entire Markdown file in one block, `blk:source`. The signed patch records the full Git SHA, path and subject via `set_metadata`. The timestamp copies the Git author time in Unix seconds. The exporter reconstructs each patch and revision and checks the replay against the original text and metadata.

A single-use import key signed these Mycel objects. The records contain its public key, revision IDs and signatures. The private key was discarded. Builds require no signing key. Future imports need separately signed records. Verification establishes consistency with the signed import. It makes no claim about the original Git author's identity, Git signatures or group acceptance. History leaves author and editor unset.

## Reproduce the checks

```sh
cargo test --locked -p reader-export
cd apps/reader
npm ci --ignore-scripts
npm run build
npx playwright install --with-deps chromium --only-shell
npm run smoke
```

For an existing Chromium installation, skip the browser download and set `CHROMIUM_PATH` to its executable when running the smoke test. The [CI workflow](../../.github/workflows/reader.yml) runs the [browser check](smoke.mjs) against the production build under the Pages project prefix. It compares all exported snapshots with Git and tests pinned links, delayed evidence loading, browser replay, the nested sample and narrow screens. Negative cases include a missing block, modified patch, conflicting ID, changed Git SHA and incomplete ancestry.

## Scope

The [exporter](../reader-export/src/main.rs) writes [v1 resources](../../READER-API.en.md) to `public/v1/`. The browser passes the original object text to the [Rust verifier](../reader-export/src/lib.rs). This preview accepts a linear history of up to 64 revision and patch pairs, one patch per revision, at most 64 KiB per object and 4 MiB for the serialized verification input.

The generated directory, `src/wasm/` and `dist/` are ignored. This local preview does not deploy to Pages. The [Daodejing sources](../../docs/reader/DAODEJING-01.en.md) are documented separately. Group profiles and portable offline quotation checks remain future work.
