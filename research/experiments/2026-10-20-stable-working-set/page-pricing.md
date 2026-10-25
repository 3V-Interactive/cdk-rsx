# Stable page pricing: fresh PocketIC check

The native tracking charge is per newly accessed/dirtied **64 KiB region in an
execution**, not per stable API call. A five-byte span crossing a 64 KiB boundary
can therefore pay twice the region charge. The first stable read has a separate
wholly-untouched-4-KiB bypass, so the doubled read charge need not occur until an
overlapping read maps the native stable source. Every nonempty API call still
copies and pays its explicit `20 + requested_bytes` debit.

“Untouched” describes the current execution's access history, not empty or
zero-filled data. The probe commits 2 MiB of nonzero source data at installation,
before any timed update. The first-read helper can copy existing committed data
without mapping native stable memory. Destination-heap access/dirty fees still
apply unless already paid. An application can avoid a later overlapping stable
read by keeping the first copy in heap and reusing it: that copy is its read
buffer. Header and payload requests in different byte ranges can still overlap
the same 4 KiB source page and select the later mapped path.

## Fresh measurements

The unchanged direct [WAT](../../../ver1/canisters/stable-meter-probe/probe.wat)
and [runner](../../../ver1/canisters/stable-meter-probe/run.mjs) passed **44 cases,
132 updates**, with three identical instruction vectors per case. All vectors
match the previous independently recorded probe. An additional **four cases,
12 updates** use the same unchanged Wasm to test exactly five bytes. No new Wasm
or IC build was performed.

Each row shows consecutive stable API intervals in one update, with heap
preparation explicitly measured separately in that update. Reads use an already
dirty heap destination; writes use an already-read heap source. All three updates
per case reproduce the same vector, confirming that tracking history starts
again across executions.

| Stable operation | Instructions in execution order |
| --- | --- |
| Read same five bytes within one 64 KiB region | `244, 80,244, 244, 244, 244, 244` |
| Read five bytes at offset `65,534`, crossing two regions | `244, 160,244, 244, 244, 244, 244` |
| Write same five bytes within one region | `160,249, 249, 249, 249, 249, 249` |
| Write five bytes across two regions | `320,249, 249, 249, 249, 249, 249` |
| Read same eight bytes | `247, 80,247, 247, 247, 247, 247` |
| Read eight bytes crossing two regions | `247, 160,247, 247` |
| Write six distinct 4 KiB pages inside one 64 KiB region | `160,252, 252, 252, 252, 252, 252` |
| Write six distinct 64 KiB regions | `160,252` each |
| Read six wholly untouched 4 KiB pages, same or distinct 64 KiB regions | `247` each |

The read vectors are cheap/expensive/cheap because the first call copies directly
from PageMap without mapping the stable source; it marks the source 4 KiB pages
accessed. The second overlapping call selects native copying and maps one or two
64 KiB regions. Later calls reuse those mappings. A first write maps and dirties
its stable destination: 80k access plus 80k dirty per region, then no repeated
region fee for subsequent writes there in that execution. Identical bytes do not
skip the copy or first dirty charge.

Thus the boundary geometry is confirmed, but a 4 KiB and a 64 KiB request are
equal only in their tracking component when they cover the same new region set.
The copied-byte component still differs. This exact probe's warm read/write
intervals are `239+n` / `244+n`, including its 200-instruction timer charge and
dispatch scaffolding; these are not universal wrapper costs. Cold or relocated
heap buffers can independently add their own access/dirty fees.

## Exact artifacts and trace scope

Fresh raw evidence is confined to
[/rrt/tmp/stable-round4/page-check](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/receipt.json):

- [Receipt](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/receipt.json): all file hashes, commands' source identities, server process and measured vectors.
- [Unchanged probe results](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/results.json) and [exact request/replies](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/raw-calls.json).
- [Five-byte results](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/five-byte-results.json) and [exact request/replies](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/five-byte-calls.json).
- [Native trace, 133 entries](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/native-trace.json.gz) and [five-byte trace, 13 entries](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/five-byte-trace.json.gz), including one untimed no-op per instance.
- [Fresh source pins](/srv/shared/code/icrustmem/rrt/tmp/stable-round4/page-check/source-pins.json): all twelve prior IC file hashes still match.

All 144 measured packets/replies were independently decoded and matched to their
recorded operations/vectors. Trace raw/gzip hashes, successful outcomes and every
heap page-fee equation were checked. Native trace/viewer page lists describe
**heap** accesses, not stable source mappings. Complete instruction totals and
the returned per-operation counters include stable charges; do not present the
heap-only page lists as a stable-page trace.

The actual running server process at API `42653` was checked against executable
SHA-256 `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`,
PocketIC 16.1.0; client is `@dfinity/pic` 0.16.1. Probe Wasm SHA-256 is
`5467d9ac7ea9d89067a1bcaa5c6e17e24e2577784b583027574f199bb62f7ee9`.
Only owned instances `178` and `179` were traced and deleted. The shared server,
viewer and other traces were not stopped or cleared. This is a System API
diagnostic, not SDK, typed-working-set or Heavy16 qualification.

## Source explanation, distinct from the binary pin

Read-only IC checkout `ee8086a9773725fd1058832a9400297cf0990112` explains the
measured behavior; its revision is not a recovered build receipt for that
PocketIC executable. The [deterministic tracker](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/memory_tracker/src/deterministic.rs#L330)
charges newly accessed and newly dirty 64 KiB regions. The
[stable read replacement](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L613)
checks whether the entire requested 4 KiB-page range was untouched, then
[dispatches](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L742)
to the first-read helper or native copy. The broader cost formulas and lifecycle
scope remain in [ic-costs.md](../2026-10-20-stable-runtime/ic-costs.md).
