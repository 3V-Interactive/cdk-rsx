# Store lifetime: useful cleanup, not the large performance fix

This experiment keeps the **exact production Store instance** alive across IC
messages. It compares that with production `cdk_rsx::with_store`, which reconstructs
Store and the two backing capabilities on every scope. No collection algorithm,
storage format, dynamic validity check or allocator is changed.

The result supports one Store per actor lifetime, with scoped exclusive loans.
It **does not** support presenting this as the major collection optimization.
Cold single-operation reads barely improve because the collection still touches
the same durable regions. Large Map batches are essentially unchanged or slightly
slower. Reusing the host is most useful for avoiding repeated setup and retaining
already established immutable location facts.

## Actual wasm64 / PocketIC result

The exact PocketIC 16 executable matches the repository's current benchmark server:
SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
The runner uses an application subnet and server defaults. The final transformed
Wasm uses the repository's compiler, controlled retained-memory startup and
production transient allocator. All dependencies are production path dependencies;
no production source was edited.

There are 216 measured update calls: three trials, two host modes and 36 cases.
Each measured call has two timed passes. Every numeric counter/checksum agrees
exactly across the three trials. Each mode/trial has a fresh installation with one
root containing retained and stable Cells, two Maps, and two empty Blob builders.
The Maps contain the same 10,000 shuffled `u64`/`u64` entries. Handles are bound once
at initialization, and every operation uses the same owner-scoped Store API.

Rows are not restored from snapshots: the cached Store already contains location
facts from filling the Maps and earlier calls, while each `Read`/`Write` frame is
fresh. Both modes execute the same case order. Mutations and their revision
changes accumulate symmetrically across rows; measured replacements write the
same logical values. Thus “first pass” means the first timed pass of that message,
not an empty host cache or a fresh installation for that row.

Selected **total instructions per pass**, not instructions per item:

| Work | Backing | Operations / scope | Scopes / pass | First pass, reopen | First pass, cached | Second pass, reopen | Second pass, cached |
|---|---|---:|---:|---:|---:|---:|---:|
| Acquire only | — | 1 | 1 | 162,222 | 80,814 | 82,222 | 814 |
| Acquire only | — | 1 | 8 | 256,019 | 84,755 | 16,019 | 4,755 |
| Cell get | Retained | 1 | 1 | 167,774 | 165,301 | 87,774 | 5,301 |
| Cell get | Stable | 1 | 1 | 408,918 | 406,616 | 8,918 | 6,616 |
| Map get | Retained | 1 | 1 | 417,200 | 415,302 | 97,200 | 15,302 |
| Map get | Stable | 1 | 1 | 501,937 | 500,210 | 21,937 | 20,210 |
| Map get | Retained | 32 | 1 | 2,041,349 | 2,043,556 | 921,349 | 843,556 |
| Map get | Stable | 32 | 1 | 2,247,879 | 2,250,238 | 967,879 | 970,238 |
| Cell set | Stable | 1 | 1 | 568,854 | 485,973 | 8,854 | 5,973 |
| Map replace | Retained | 32 | 8 | 28,607,627 | 29,082,827 | 26,367,627 | 26,922,827 |
| Map replace | Stable | 32 | 8 | 29,336,603 | 29,803,147 | 27,016,603 | 27,483,147 |

Do not interpret the 82,222-instruction second single-scope acquisition as a fee
paid every time Store opens. Eight warm scopes together cost 16,019 instructions.
The first and second accesses can incur different mapping charges on this IC;
compare complete matched workloads. Likewise, the retained Cell's inner interval
increases from 5,782 to 84,717 instructions on its first pass when host reopening
is removed: some first-touch work moved into the collection interval. This is
consistent with the separately measured region-access behavior, not evidence of
an 80,000-instruction CPU regression in Cell.

After charges settle, repeated host-only scopes cost approximately 2,002 versus
594 instructions/scope in the eight-scope case. Keeping Store therefore removes
roughly 1,408 instructions/scope in that workload. It does not remove encoding,
resource descriptors, per-operation block authority, ownership bookkeeping or
durable data-region touches.

The retained first Cell get improves 1.47%; the retained first Map get improves
0.45%. The stable first Cell set improves 14.57%. Large 32-operation Map lookup
batches differ by about 0.1%, and eight-scope replacement batches regress 1.6–1.7%
on their first pass. Keeping transient caches changes their allocation/lifetime
and access path; this experiment does not isolate the cause of those regressions.

[All paired tables](artifacts/tables.md), [raw JSON](artifacts/results.json),
[raw CSV](artifacts/results.csv).

## What the counters include

- `first_body` / `second_body`: host acquisition/release plus Store read/write
  frame, collection work and frame finalization.
- `first_inner` / `second_inner`: Store frame and operation work after acquiring
  the host; excludes host acquisition/release.
- `endpoint_interval`: raw argument parsing, both passes, and local result work
  between an initial entry counter and the final counter before reply. It excludes
  reply calls, preceding Wasm function-prologue work and final message accounting.
  It is **not** the complete IC endpoint charge.

These trusted research endpoints use a raw fixed-width protocol and direct
owner-scoped handles. They do not measure Candid, generated endpoint wrappers or
application field projection. Both alternatives have the same extra probe lease
and dispatch wrapper. They isolate host lifetime, not complete application UX.

The existing collection benchmark body includes host open, while its loop metric
excludes host open. This change cannot explain away the main repeated-operation
RSX-versus-mo:fast gap.

## Correct lifetime and safety boundary

Store's identity, actor owner and backing capacities can survive an ordinary
message. Only the owning Store grows the backing memories. Its three persistent
runtime caches contain **immutable** facts:

- descriptor-page location: at most 64 entries;
- owner-record location: at most 64 entries;
- validated append-only arena base: at most 64 entries.

Dynamic descriptor contents, block liveness/incarnations, authorization and
retirement candidates remain scoped to the existing `Read`/`Write` frames.
Retaining Store does not justify retaining these dynamic caches across mutations.
The Store value itself is 208 bytes in this wasm64 build, plus its bounded B-tree
cache allocations. Those transient cache allocation bytes are not instrumented.
No additional durable metadata is introduced.

The two host modes have identical persistent footprints after filling:
1,077,248 retained exposed bytes; 1,114,112 stable capacity bytes; 1,982 allocated
blocks; 1,474,560 allocated block bytes; two arenas. Retained exposed bytes are
adapter logical exposure, not the canister's entire Wasm capacity.

IC rollback restores the cached Rust object, allocator and durable state as one
Wasm execution state. Query cache mutations belong to the query snapshot and
are discarded. Binary replacement is different: controlled startup resets the
transient zone and restores binary data, so the cached Store and all startup-bound
service objects must be reconstructed after each upgrade. Only the rooted durable
graph is authoritative across upgrades.

The standalone prototype has a separate experimental loan flag and no async
calls. Production **must replace acquisition centrally**, maintaining one loan
flag observed by root access, storage statistics, lifecycle gates and the CDK's
async boundary. It would be unsound to add this cache while leaving a second
independent public path to acquire physical memories. The owned Store's existence
is not itself an active loan; only the synchronous borrowed scope blocks await.

## Qualification performed

All six fresh canisters passed:

1. Verified rooted Cells/Maps before and after measurement, including repeated
   independent query calls.
2. Trapped after writing both backing domains and allocating Map nodes; verified
   the checked Cell/Map values and Map lengths rolled back. The verification reads
   both Cells, key zero in each Map, and both Map lengths; it does not reread every
   one of the 10,000 Map entries.
3. Rejected nested Store access and verified subsequent calls still work.
4. Forced Blob growth in both domains, increasing combined arenas from two to ten (one to five per backing), then
   trapped. Exact allocation/capacity counters returned to their previous values.
5. Repeated the same growth successfully: retained exposure 5,320,704 bytes,
   stable capacity 5,373,952 bytes, and two 2,097,152-byte rooted builders.
6. Performed a real `install_code` keep-memory upgrade with populated caches.
   Post-upgrade explicitly checked that the runtime cache was empty, reopened and
   rebound the root, and then read and wrote the retained graph successfully.

This is a same-contract upgrade, not a schema-conversion test. The scope does not
qualify new async integration, stale resource handles after cross-message
retirement/reuse, or query-only population of previously untouched cache entries.
Those belong in production integration tests. A separate read-only review checked
lifetime/immutability reasoning and identified the central-host-authority caveat.
It also checked all manifest hashes, the Wasm hash, JSON/CSV agreement and exact
three-trial agreement for all 216 measurement rows.

## Reproduce

From the repository root:

```sh
bash research/experiments/next/host-lifetime/build.sh
bash research/experiments/next/host-lifetime/run.sh
python3 research/experiments/next/host-lifetime/analyze.py
```

The build script uses the already built repository Wasm transformer at
`bench/target/x86_64-unknown-linux-gnu/release/cdk-rsx-wasm`.
All target directories, Cargo cache and temporary files stay inside this repo.
The runner pins the PocketIC binary hash and checks the installed Wasm hash.
[Manifest](artifacts/manifest.json) records final source, compiler configuration,
transformer and Wasm hashes. Production source hashes were unchanged throughout
the final build/run. All 67 production crate inputs also match the frozen
[`final-source.tar.gz`](../../../archive/artifacts/2026-10-16-store-implementation/final-source.tar.gz)
from the preceding optimization pass; use that source snapshot if production
changes after this experiment. [Compiler](artifacts/toolchain.txt) and
[final Wasm memory profile](artifacts/probe.memory.json) record the exact build.

This is isolated research evidence, not an alternate supported Store or legacy
compatibility implementation.
