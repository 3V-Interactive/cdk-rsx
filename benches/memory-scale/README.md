# IC main-memory scale probe

This is a raw generated wasm64 diagnostic, not a Rust allocator, ordinary SDK
endpoint, collection or upgrade benchmark. It isolates raw memory tracking
from the SDK allocator and does not establish an SDK heap-size limit.
The experiment asks whether IC main-memory metering for a small working set
changes when the previously committed population grows from 100 MiB to 500 MiB
and 2 GiB.

The tiny Wasm has one 64 KiB scratch page for arguments/replies. Payload begins
at byte 65,536. `configure` grows main memory once to payload plus scratch.
Earlier committed `populate` updates fill every payload byte with nonzero `1`
in chunks of at most 16 MiB. Complete non-overlapping byte coverage and exact
call counts are recorded, and the first/last word of every chunk plus 32 spaced
words are independently queried. This is initialized logical canister memory,
not a claim about physical resident RAM, compression or OS page-cache contents.

Each measurement interval has one no-op update beforehand. The host uses
Postcard for the probe's raw Nat64 arguments and fixed tuple replies. A body counter
starts after decoding/bounds checks and ends after the requested loads/stores.
A second counter runs after replying and records sum/count/last in globals.
That second measure includes the complete raw endpoint through reply plus small
observer overhead and the IC's prepaid basic-block tail. It is not cycle pricing.
Scratch access is on page zero, so it does not prepay accesses to payload regions.

Cases cover no payload access, one word, 32 repeated/near/spaced words, a 1 MiB
sequential read, analogous writes, and 32 spaced reads/writes in separate actual
updates. No observer query, status, snapshot or other call intervenes between
those 32 updates. All checksums match a host oracle; writes set words to `2`
and are independently read back after the interval. Queries that execute the
read observer must leave committed counters unchanged. Three trials use the
same persistent state, with the oracle retaining prior writes.

Configure/growth and population instruction totals are reported separately.
The steady-state cases perform no growth or initialization. Region counts are
predictions from exact addresses at 64 KiB granularity, not fault telemetry.
Whole calls also touch the scratch region; a single read's result cannot be
interpreted as pure CPU time or as a collection's lookup cost.

Use the pinned workspace toolchain and the existing PocketIC 16 Rust client:

```sh
source tools/env.sh
export CARGO_TARGET_DIR="$PWD/benches/tmp/memory-scale-target"
cargo test --locked --release --manifest-path benches/memory-scale/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET"
cargo build --locked --release --manifest-path benches/memory-scale/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET"
export POCKET_IC_BIN=/absolute/path/to/pocket-ic-16
export TMPDIR="$PWD/benches/tmp/p4"
mkdir -p "$TMPDIR"
MEMORY_SCALE_BIN="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/ic-main-memory-scale"
"$MEMORY_SCALE_BIN" 100 /absolute/path/to/fresh-results/100
"$MEMORY_SCALE_BIN" 500 /absolute/path/to/fresh-results/500
"$MEMORY_SCALE_BIN" 2048 /absolute/path/to/fresh-results/2048
```

Run cohorts sequentially with a short repository-local `TMPDIR`. Each process
deletes its canister and PocketIC instance before returning. No snapshots are
created. The output records actual canister memory/limit settings, generated
Wasm and PocketIC server hashes, compiled source hashes, initialization coverage,
raw samples, checksums and instruction counter deltas. Source/configuration is
reviewed against the pinned IC implementation before the large cohorts.
