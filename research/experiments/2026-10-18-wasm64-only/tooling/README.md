# Wasm64-only tooling cleanup

Removed the wasm32 linker profile, application target CLI/environment selector,
dual-target builder tests and obsolete conditional smoke gate. Canisters use
`wasm64-unknown-unknown`; native tools and descriptor generation keep the compiler
host target. Pinned flags, inherited encoded-flag cleanup, output locking,
feature parity and exact artifact receipts remain. No compatibility selector or
single-value target enum was retained. `rust-toolchain.toml` already had no target
installation list, so its pinned compiler/components are unchanged.

Validation passed:

- Builder/unit/concurrency suite: **34 tests** (17.17 seconds).
- Shell Wasm/native profile and hostile inherited flags: **2 tests**.
- Wasm64 authoring compile checks: **3 rejected invalid contracts + 1 valid case**.
- SDK architecture/dependency policy check: passed.
- Python/shell syntax and owned-file whitespace checks: passed.
- External standalone final Wasm: **960,259 bytes**, pointer width64, 6-GiB
  ceiling; exact Candid and all artifact hashes checked. Independent workspace,
  custom library name, literal path metacharacters, ambient flags, untouched app
  sources, descriptor cleanup and fixed64 target metadata checks passed.
- The shared SDK/canister/tool source manifest was identical before/after this
  real build: **383 inputs**, manifest SHA256
  `256b5d3a4c5a88b37ecdd5b26f55bc46faa6fb43caa5fc81862ce3f17d544448`.

Final Wasm SHA256: `71f4ac723de61b46fd8b2bd49df0edc4058da178f0ad7c2a369fa394e2b02f05`.
Receipts: `standalone-report.json`, `standalone-build.json`,
`standalone-SHA256SUMS`, `tooling-source-before.sha256`,
`tooling-source-after.sha256`; logs sit beside this note. Exact Wasm remains at
`ver1/target/standalone-external/checked artifacts/external-all-features.wasm`.

No PocketIC/performance claim is made by this tooling check. Runtime lifecycle
qualification is the parallel lane. No commits made; only assigned tooling/config
files edited. No wasm32 or removed-selector references remain in active tooling
Python or shell scripts. Historical Markdown/evidence was not altered by this lane.
