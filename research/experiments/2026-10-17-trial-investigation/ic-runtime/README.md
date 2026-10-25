# Current SDK scope probe

This small public-API kernel probe uses SDK `976a31e317b35953af70900d293b7ef6d938d47f` unchanged. It is not an application benchmark and does not instrument/copy SDK source. Each owner keeps its own opaque state. Constructors create empty state; unmeasured seed calls populate two identically shaped services, one retained and one stable, with scalar `7`, a 32-entry `Map<u64,u64>` and one 8-byte Blob.

The runner creates three independent seeded canisters on one ordinary PocketIC16 application subnet, restores that canister's saved snapshot before every sample, verifies result checksums and committed counters, and reaps its server. Query reads and update-based immutable reads are labelled separately. There are 246 samples in 82 groups. This is a fixed small fixture, not scaling or broad qualification.

Every measured result is `[complete_root_scope, entry, inner, exit, checksum]`. Entry starts before `root::read/with` and ends at the first counter inside its closure. Inner ends after the selected public service method(s). Exit ends after the root call has returned, including Store finalization and local frame cleanup. The four timestamps make `total = entry + inner + exit` exact. The extra counter calls and case dispatch are included. Argument decoding, reply encoding, returned-vector allocation, seed, snapshot loading, metric queries, verification and host transport are outside these intervals. No transport codec is benchmarked.

Read cases are empty, bound number-returning method, scalar getter, Map handle getter, Map hit with repeated getter, Map hit reusing one getter, Map miss, and whole-record getter selecting the same scalar. Repeats are 1 and 32 in the same scope. Write cases add scalar same-value replacement, Map same-value replacement, addition/removal of an extra alias to an already retained Blob, new 8-byte Blob plus attachment, and detachment of that Blob's last alias. The extra-alias cases change ownership multiplicity without changing allocated/live/capacity counters; allocation+attachment and last-detachment remain composite SDK paths, not exclusive allocator/ownership costs. Last-detach preparation runs in a separate untimed update.

Reproduce from repository root (only this lane and standard Cargo caches receive outputs):

```sh
source ver1/tools/env.sh
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
python3 ver1/tools/build-app.py --manifest-path research/experiments/2026-10-17-trial-investigation/ic-runtime/probe/Cargo.toml --out-dir research/experiments/2026-10-17-trial-investigation/ic-runtime/artifacts --offline --locked
cargo build --manifest-path research/experiments/2026-10-17-trial-investigation/ic-runtime/runner/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET" --release --offline --locked
POCKET_IC_BIN=/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic ver1/target/x86_64-unknown-linux-gnu/release/trial-ic-runtime-probe-runner
python3 research/experiments/2026-10-17-trial-investigation/ic-runtime/analyze.py
```

The canonical builder produced the prepared artifact and receipts under `artifacts/`; its final log is `build.log`. `results.json` contains all samples, state counters, artifact/server hashes and cleanup receipt. `summary.csv` and `analysis.json` are derived by `analyze.py`. `source/manifest.json` pins downloaded primary IC source to the cached PocketIC16 client's packaging revision, separately from the measured executable hash. A private wasm64-only timing helper is diagnostic harness code; application service authoring stays on the ordinary generated bindings.

`layout.json` is a separate native64 `size_of` control produced by `cargo run --manifest-path research/experiments/2026-10-17-trial-investigation/ic-runtime/probe/Cargo.toml --bin layout --target "$ICRUSTMEM_HOST_TARGET" --release --offline --locked`. It exercises no Store behavior and makes no IC instruction attribution.
