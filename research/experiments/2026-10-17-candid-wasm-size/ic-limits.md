# IC limits for the Candid Wasm-size reproduction

Source research checked on 2026-10-17. This file records platform constraints and
experiment interpretation, not a change to the SDK or Candid implementation.
The fixture's measured results belong in its accompanying report.

An 11 MB Wasm file is a size symptom, not sufficient evidence of an IC module
validation failure. Measure the decompressed code section and capture the actual
installation rejection separately from upload failures.

## Identify the measured release

The repository's runner downloads PocketIC **16.0.0**. Its
[release notes](https://github.com/dfinity/pocketic/releases/tag/16.0.0)
identify IC source commit `fc21803c3c3a8dd452b3b58b959751c41fecb89c`.
That is a real [dfinity/ic release-preparation commit](https://github.com/dfinity/ic/commit/fc21803c3c3a8dd452b3b58b959751c41fecb89c),
dated 2026-09-01. The PocketIC publication repository's tag commit
`a980c334fab1b21b0b8a6bba38e1a10836e7258b` is a different identity.

Current IC master checked for comparison is
`ef2369f7abab66b2254995e73355002a8130987f`, dated 2026-10-16. Source statements
below use the PocketIC release's IC revision unless explicitly marked otherwise.
These source identities do not prove the revision deployed on a particular live
subnet. Record the actual PocketIC executable version and SHA-256 with each run;
the repository's previous campaigns recorded
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.

## Limits relevant to this fixture

| Quantity | Release-source limit | Meaning for this experiment |
| --- | ---: | --- |
| Decompressed Wasm module | 100 MiB = 104,857,600 bytes | Includes code, data, names and other sections. |
| Decompressed Wasm code section | 12 MiB = 12,582,912 bytes | Compression does not remove this constraint. |
| Defined Wasm functions | 50,000 | Includes generated/internal functions, not only endpoints. |
| Exported update/query/composite-query methods | 1,000 | Count SDK-provided methods too. |
| Combined public method-name lengths | 20,000 bytes | Counts method names after the `canister_* ` prefix. |
| Exported custom sections | 16; 1 MiB aggregate content/name bytes | Embedded `candid:service` contributes to this budget. |
| Ordinary application-subnet ingress | 2 MiB payload | Avoid confounding code size with a single upload's message limit. |
| Wasm upload chunk | 1 MiB | The default chunk store accommodates 100 such entries. |
| Wasm64 linear heap | 6 GiB | Runtime address-space limit, unrelated to module/code bytes. |

The [release embedder configuration](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/embedders.rs#L20)
defines the function/export/custom-section limits and its
[module-size constant](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/embedders.rs#L116)
defines the 100 MiB maximum. These limits are separate; staying below one does not
establish installability.

The [release validator](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/validation.rs#L66)
sets the code limit to **12 MiB**. Its
[actual check](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/validation.rs#L1803)
compares `wasmparser::Payload::CodeSectionStart.size` against that limit, rejecting
strictly greater sizes. Record that parser field for an exact comparison rather
than assuming the code-section payload range has identical framing. The same
validator also bounds individual function instruction count and complexity at
1,000,000 and locals at 10,000; large specialization can encounter another limit
before the total code limit.

The [current source constant](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils/validation.rs#L68)
also says 12 MiB, as does the live
[resource-limit documentation](https://docs.internetcomputer.org/references/resource-limits/#wasm-module-limits)
table. The [error guidance](https://docs.internetcomputer.org/references/execution-errors/#wasm-module-code-section-too-large)
still describes 10 MiB for code. Treat that documentation discrepancy explicitly:
the measured PocketIC result is decisive for this experiment, and a reported
failure from another network/release needs its actual error message.

The [interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#webassembly-module-requirements)
also describes the public export and metadata limits. It does not define a
separate Candid schema-count limit in these module requirements. Candid decoding
and encoding execute as canister code; Candid service text is custom-section
metadata. Neither should be confused with Wasm function types or the Wasm
function table.

The [release chunk-store implementation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replicated_state/src/canister_state/system_state/wasm_chunk_store.rs#L12)
defines the 1 MiB chunk unit. The
[Wasm64 memory constant](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/types/types/src/lib.rs#L500)
sets the 6 GiB heap limit. These byte quantities are distinct from 64 KiB Wasm
growth pages, host OS pages and replica memory-tracking regions. Module-size
checks do not measure those memory costs; the codec instruction-counter
experiments described below include charges incurred during their intervals.

## Compression and installation

The [release Wasm decoder](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/decoding.rs#L66)
accepts raw Wasm or gzip, checks the claimed uncompressed size and verifies the
decoded size. Code validation receives the decompressed module. A much smaller
gzip file can solve upload size while still failing code-size validation.

PocketIC's [release client](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/packages/pocket-ic/src/nonblocking.rs#L1263)
automatically switches ordinary install helpers to chunked installation once
Wasm bytes plus init-argument bytes reach 2,000,000. Its
[threshold comments](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/packages/pocket-ic/src/nonblocking.rs#L61)
reserve room below the 2 MiB ingress ceiling for encoding overhead. Direct
`install_chunked_canister` calls return the rejection, making them useful for a
failure-capturing harness. Record the path used and retain the exact error code
and message; do not reduce all failures to a boolean called "too large."

## Fixture controls and interpretation

Use the unchanged workspace compiler, release profile, SDK lifecycle and
`cdk-rsx-wasm` transformation. Compare endpoint counts with one medium DTO graph
shared across endpoints against distinct medium DTO graphs per endpoint. Keep
method names short and track exported metadata so those limits do not obscure
code growth. Ordinary echo methods force both argument decoding and reply
encoding without adding business algorithms or artificial padding.

Record raw and prepared module bytes, code/data/custom bytes, parser code size,
function count, public method count and name bytes, embedded Candid bytes, gzip
bytes, toolchain/profile identity and artifact hashes. Shared versus distinct
schemas tests specialization growth; it does not by itself prove which macro or
codec layer causes that growth, nor prove a historical regression against an
earlier Candid release.

Install representative below-limit artifacts through the real chunked management
API and call first/middle/last endpoints with nonempty nested values. If a larger
fixture fails, retain the rejection and verify the nearby smaller artifact still
installs. A gzip installation of the same failing artifact distinguishes the
compression hypothesis where useful. Later decode-only and encode-only variants
can attribute the slope, but are not prerequisites to reproduce the size symptom.

No source changes, vendoring or optimization of Candid are justified by these
platform limits alone. The next decision should use the fixture's measured
growth and installation outcome.

## Interpreting the codec instruction counters

The optimization follow-up brackets the existing SDK decode and encode helpers
with `ic0.performance_counter(0)`. These are measured IC instruction-counter
deltas, not native CPU instructions, wall time or cycle balances. The release
[counter helper](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L202)
reads the remaining-instructions global, and the
[System API implementation](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L3426)
converts it to executed-message instructions. The
[counter syscall](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L857)
also charges for its own work. Preserve the raw adjacent-counter control rather
than assuming its subtraction produces a complete correction for instrumentation.

The same instruction budget includes memory-tracking charges. The release
[deterministic tracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L330)
charges once on first mapped access and once on first mapped write during an
execution. It tracks 64 KiB regions, charging their constituent OS pages; the
[default overhead](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L141)
is 5,000 instructions per OS page. On the measured Linux configuration, sixteen
4 KiB OS pages produce an 80,000-instruction access charge and a separate
80,000-instruction write charge. This is not an unconditional fee for every
allocation or every 64 KiB Wasm growth operation.

Consequently, code changes can alter instruction counts through generated Wasm,
allocation behavior, stack/data placement and which phase first touches a
region. An encode interval can change even when only decoder source changed.
An approximately 80,000-instruction difference suggests a placement question,
but does not by itself attribute the difference to one tracked region. Report
actual interval counts without subtracting modeled page charges.

Fresh installations and matched call order make the comparison interpretable.
Keep the first update separate from repeated updates: decoding constructs or
reuses Candid's schema cache, but the original `IDLBuilder::new` explicitly
clears the type and documentation environments before encoding. Encoding
therefore reconstructs its type graph even after the echo decoder used the same
schema. Other type-name/id state and allocation state can persist. An earlier
version of this paragraph and preserved baseline receipt metadata incorrectly
said decoding warms the encoder's type graph; the measured intervals and counts
are unaffected. See the [source correction and structural review](candidates/structural-ic-review.md).
Preserve per-call observations as well as medians; repeated updates need not
have identical allocation state.

## Measuring cache residency

The pinned PocketIC client exposes `canister_status(...).memory_metrics.wasm_memory_size`.
The release's [execution-state accounting](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replicated_state/src/canister_state/execution_state.rs#L405)
converts the linear memory's current Wasm page count to bytes; the
[page conversion](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/replicated_state/src/canister_state.rs#L652)
uses 65,536-byte Wasm pages. This reports the grown memory extent, not exact live
Rust allocations, resident OS pages or newly tracked regions. An unchanged count
can hide cache growth within already allocated pages. Measure it before and
after repeated endpoint sweeps without changing the instrumented canister, and
describe that limited observation separately from exact retained header bytes.

This fixture's [runtime allocator](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs)
uses the fixed [2 MiB, 16 MiB) transient arena and retains allocations across
messages. Its initial Wasm extent already covers that arena. Flat status values
therefore do not show that a cache consumes no space: retained headers, expected
type graphs and allocator overhead can occupy this 14 MiB arena without any
`memory.grow`. That bounded SDK arena is separate from the replica's Wasm64 limit.
