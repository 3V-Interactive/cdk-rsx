# Generic LZ4 / gzip benchmark source

Worktree: `/srv/shared/code/newstack/playground/lz4-generic-20261030/code`, branch
`experiment/lz4-generic-gzip-20261030`, starting from factory `62fd6147` and SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. This extension changes benchmark code
only; reusable LZ4, SDK and orchestration sources are unchanged.

The canister adds exact `flate2 = 1.1.10`, defaults disabled, `rust_backend`
enabled. Setup directions are 0/1 LZ4 compression/decompression, 2/3 gzip level
1 compression/decompression, and 4/5 gzip level 6 compression/decompression.
All compressors use an initialized caller-owned destination of
`floor(rawBytes * 110 / 100) + 64`, including LZ4 for matched buffer capacity.
Decoder output spans have exactly `rawBytes`. Cohorts, canaries, post-clock
full-output checks and the 64 MiB admission bounds remain enabled.

Gzip writes through `flate2::write::GzEncoder<&mut [u8]>` and
`GzDecoder<&mut [u8]>`. Every measured logical operation creates and drops its
own gzip state, including internal allocations and `finish`. Decoding uses
`write_all` to consume exactly one input member (a trailing suffix yields
WriteZero), `finish` to require stream completion and validate CRC/ISIZE, and
requires the exact output slice to be exhausted. Compression's local post-clock
check uses the corresponding codec; these checks remain in the complete update
cost, alongside the existing tracing, Wire, reporting and cleanup costs.

The runner supports `--codecs lz4,gzip-1,gzip-6` (all three by default) and
`--sizes none` for custom-only corpus runs. `--batches 1,32` selects both desired
operation counts; cohort remains default. A custom manifest is a JSON array of
`{name, raw}` rows with paths relative to its file. An optional `encoded` path
supplies a reference LZ4 block. Exact raw files, independently generated gzip
level-1/6 references, hashes and reference origins are archived.

Default compression-before-decompression row ordering retains the first
independently verified actual Wasm-compressed output per input/codec and stages
those exact bytes for following decompression rows. Decompression-only or
decompression-first rows use the independent host reference and record that
origin in `encodedInput`. Gzip Wasm output is independently decoded using Node
zlib `gunzipSync`; LZ4 keeps its registry `lz4_flex` oracle. Compression output
records include `compressedBytes` from the actual Wasm sample, never host gzip
reference size. Every full-cohort logical output is checked in the canister.

Prepared checks: matrix choices, custom-only selection, batch 1/32, direction
mapping and unique labels; native gzip roundtrips at both levels including
empty/1/32/2048/65536-byte inputs; truncated streams, CRC/ISIZE errors, trailing
suffixes and wrong output sizes; staged batch-1/32 cohorts in both directions.
The original installed-Wasm LZ4 correctness gate remains separate and unchanged.

Agent checks completed: `node --check` for runner/matrix/test files and
`git diff --check`. No Cargo/build/test command or server was started by this
agent. Root owns lock resolution, native tests, canonical build and actual IC
measurement. Root's first native attempt found a test-only Vec reference type
mismatch; the source now compares matching references. No performance claim is
made before root's fresh artifact and receipts.
