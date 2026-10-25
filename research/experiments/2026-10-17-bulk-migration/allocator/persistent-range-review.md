# Original consuming Map: persistent address diagnosis

This is a native address trace of the rejected original consuming candidate
`6c8f9990839637badef9fdd8a98ada9b6f39571e`, not the later hold-Index policy
`2c0564e`. It makes no new performance acceptance claim. The original actual IC
gate had 18 higher, 33 lower and 9 equal ordinary operations; matching slab
capacities did not satisfy that gate. Root also rejected the hold-Index policy.

The research-only wrapper snapshots the exact original SDK into an ignored
directory. It adds no instrumentation to SDK source. Both ordinary source-
preserving conversion and consuming conversion run against that same snapshot
and the same source bytes. Its 190-file snapshot manifest has SHA-256
`e030e7bf46203fe1b701540f0e89ad0444405f63fd2b80ff57b67eea1b5a183b`.
The Store and Map consuming files are pinned by `prepare.py`; the complete
inventory is [native-ranges-sdk.sha256](evidence/native-ranges-sdk.sha256).

The fixture matches the IC flat root, map creation order, scalar population,
256-entry payload seeding scopes, keys `4*i`, and the additional 16,384 adopted
values at 49,152 changed values. Source and target values use the same byte
formula and canonical tuple conversion. Each operation starts from an independent
restored post-conversion image and uses the same generated field projection and
`Actor::update` scope as the typed IC endpoint. Tracing starts after reopen and
binding, and includes write-scope finalization. Correct target values/absence,
lengths, adopted alias identity and an adopted value are checked outside tracing.

Twelve native operations pass: ordinary/consuming × maximum insert/midpoint
remove, at retained 100, retained 49,152 and stable 49,152 values. All six pairs
have exactly equal complete target allocation shapes before and after each
operation: allocation sizes, initialized lengths, node counts, key extents and
slab capacities. Addresses/incarnations intentionally differ. The large backing
extent changes from 955,990,528 to 549,995,008 bytes, matching the IC fixture.

The wrapper records backing `read`, `with_bytes` lends and `write` ranges, then
classifies allocation headers, descriptor pages, group controls, buddy tables,
live-start authority, target index nodes and payloads from buddy/block images.
Classification uses live intervals before/after the operation; residual free
fragment locations are labelled separately. It does not observe Rust scratch,
transient allocation, the replica's actual tracking sets or IC instructions.
For retained ranges, page unions include the backend's 64-byte anchor; its
16-MiB base is aligned to both reported units. Stable ranges use their own
physical offset. These 4-KiB/64-KiB unions are diagnostics, not charged costs.

| Case / operation | Backing | Accessed 4-KiB union | Written 4-KiB union | Accessed 64-KiB union | Written 64-KiB union |
| --- | --- | ---: | ---: | ---: | ---: |
| retained100 / maximum | retained | 18 → 18 | 14 → 14 | 4 → 4 | 3 → 4 |
| retained100 / remove | retained | 37 → 35 | 33 → 32 | 8 → 6 | 8 → 6 |
| retained49152 / maximum | retained | 50 → 48 | 36 → 37 | 14 → 12 | 10 → 10 |
| retained49152 / remove | retained | 46 → 45 | 40 → 40 | 19 → 17 | 18 → 16 |
| stable49152 / maximum | stable | 41 → 44 | 31 → 34 | 9 → 12 | 7 → 10 |
| stable49152 / remove | stable | 40 → 40 | 37 → 37 | 16 → 17 | 15 → 16 |

“Accessed” is the union of reads, lends **and writes**. Shared retained metadata
for the stable cases is exactly equal: four accessed 4-KiB pages, two written
pages, one 64-KiB region. Category unions overlap and must not be added.

Stable49,152 maximum insert performs 29 reads / 66,350 bytes and four lends /
10,928 bytes in both variants. Writes increase from 86 / 137,410 bytes to
87 / 137,418 bytes. The additional touched write pages are in buddy state
(one → two), live-start authority (one → two) and a free fragment. Target
payload writes remain 26 pages / three 64-KiB regions. Stable midpoint remove
has exactly equal calls/bytes and 37 written pages, but a different spread of
addresses. This distinguishes allocator/structural placement from the earlier
rejected deferred-payload-capacity mechanism. It does not fully explain the
IC's +484,178/+160,009 instructions or exclude transient heap effects.

Retained100 maximum insert has exactly equal calls/bytes: nine reads / 42,304
bytes, three lends / 4,112 bytes and four writes / 43,868 bytes. Its largest
write is 43,344 bytes. Exact ranges are half-open:

| Path | Slab block / capacity | Logical payload-write range | Actual retained range | Actual 64-KiB regions |
| --- | --- | --- | --- | --- |
| ordinary | 1,458,688 / 65,536 | [1,458,752, 1,502,096) | [18,236,032, 18,279,376) | 278 |
| consuming | 221,696 / 65,536 | [221,760, 265,104) | [16,999,040, 17,042,384) | 259, 260 |

Both slabs expose 65,472 payload bytes and the resulting tail contains 21
entries. Actual address = `16MiB + 64 + logical_offset`. Whole-scope written
regions change from `{256,259,278}` to `{256,257,259,260}`. This is a concrete
payload-alignment difference consistent with the measured +84,055 instructions
and the pinned release's dirty-region charge; it is not complete page telemetry
or a deduction that every extra instruction has that cause. The measured
regression remains disqualifying.

Directly inheriting the source tail does not predictably fix that case. The V1
tail contains 20 entries, keys 320 through 396, at index block 73,216. Its slab
is block 156,160, capacity 65,536 / payload 65,472. Repacking 21 uniform target
records there would write actual `[16,933,504,16,976,848)`, again crossing two
64-KiB regions (258 and 259). No further handoff policy is implemented here.

## Reproduction

Prepare reconstructs from baseline `1eadee2` and the driver's versioned complete
source patch, verifies its hash, then verifies the complete 190-file snapshot.
It does not need the original candidate branch or read the live driver SDK:

```sh
python3 research/experiments/2026-10-17-bulk-migration/allocator/native-trace/prepare.py
source ver1/tools/env.sh
export CARGO_TARGET_DIR=/absolute/path/to/allocator-native-target
export CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo build --offline --locked --release --manifest-path research/experiments/2026-10-17-bulk-migration/allocator/native-trace/Cargo.toml
```

Before integration, `--driver-source /absolute/path/to/driver/source` selects
the peer's archived patch folder. The checked patch hash and final SDK hash are
the same. This reconstruction was also verified against the direct `6c8f999`
snapshot, and reproduces exactly the frozen SDK used by the recorded binary.

Run the resulting native binary with `100 retained`, `49152 retained` and
`49152 stable`, redirecting stdout to each corresponding `native-ranges-*.json`.
Recompute the comparisons with
`python3 research/experiments/2026-10-17-bulk-migration/allocator/native-trace/analyze.py`.
The analyzer also reads the committed gzip receipts. Raw JSON duplicates and
the ignored SDK/build target are omitted. The fixture/lockfile/binary hashes
are recorded in [native-ranges-provenance.json](evidence/native-ranges-provenance.json);
the binary is reproducible, not versioned. Logs, compressed full events and
target block inventories, and the recomputed category/union comparison are
preserved under `evidence/native-ranges-*`.
