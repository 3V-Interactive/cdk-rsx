# Descriptor-page initialization: selected cache fix

The production change initializes unused descriptor slots directly instead of
calling `save_descriptor`. Fresh slots have no admitted identity, object read or
cached authority to invalidate. The same `Descriptor::encode` bytes are written
to the same offsets, in the same order. Live descriptor publication still uses
the existing cache and identity checks. No persisted field, format, allocation,
lifetime rule, compatibility adapter or runtime check was added.

Baseline SDK: `28a1d8dcd7bceddf49a771ad3f322eb59994a35c`, format 10. The exact
[baseline](evidence/source-baseline.json) and [selected source](evidence/source-cache.json)
inventories include SDK Rust source files, manifests, lockfile and compiler
configuration. The [patch](evidence/cache.patch) includes the regression test.
Shared kernel documentation is owned by the parent integration lane.

## Matched IC results

Both final artifacts were rebuilt with the pinned `nightly-2026-10-15` compiler
through `ver1/tools/build-app.py`, including native descriptor-derived Candid,
wasm64 compilation, preparation, memory-profile inspection and exact Candid
validation. The measured server is `pocket-ic-server 16.0.0`, application subnet.
This is metered IC instruction evidence from PocketIC, not mainnet latency.

| Artifact | Bytes | SHA256 |
| --- | ---: | --- |
| Baseline | 2,753,394 | `665db5d7c68b1d4ba14906c0889bcebb6c064050c4cd7df3150794318897945f` |
| Cache fix | 2,753,462 | `b7e7a61d8a9e8702fd0ecb4e1b6d0aea00ac997e2cb4c9484f7a4ab40dbf42f1` |

Artifact manifests and build receipts are under
[artifacts-baseline-actor](evidence/artifacts-baseline-actor/metadata.SHA256SUMS)
and [artifacts-cache-actor](evidence/artifacts-cache-actor/metadata.SHA256SUMS).
The local Wasm files are ignored build products; their hashes and build receipts
are versioned. Both artifacts use the same checked-in canister source.

Each metadata boundary flag ran on **three fresh canisters per artifact**.
Each canister warmed ten descriptors, ran an ordinary scope, created one resource,
then ran another ordinary scope. Three additional fresh canisters per artifact
ran the constructor control: fill the first page, then construct 64 more resources
in one scope, allocating the next page. All three repetitions have identical
instruction counts and matching counters for each scenario.

| Measured scope/phase | Baseline instructions | Cache fix | Change |
| --- | ---: | ---: | ---: |
| Ordinary scope before boundary | 365,731 | 365,731 | 0 |
| Create one resource across page boundary, complete measured call body | 1,787,481 | 1,489,638 | −16.6627% |
| Within that scope: resource creation | 611,089 | 419,516 | −31.3494% |
| Within that scope: reread ten warmed descriptors | 90,020 | 5,445 | −93.9513% |
| Ordinary scope after boundary | 368,165 | 368,165 | 0 |
| Construct 64 resources including a new descriptor page | 9,882,649 | 9,796,357 | −0.8732% |
| Create one resource without a new page | 1,254,531 | 1,254,509 | −0.0018% |

Counters and allocated/backing capacities match for the metadata and constructor
cases. Descriptor metadata is retained even when resource payloads are stable;
the cache results do not establish a reduction in stable pages accessed.

The ordinary Map screen has **150 cases per artifact**: ten key profiles, both
placements, five populations (1, 9, 32, 256, 4,096), with u64 values for every
profile and 1,024-byte values for five profiles. Profiles cover fixed key widths
8/64/110/111/112/128/200/512, a full variable key bounded to 108 UTF-8 bytes, and a
short variable key bounded to 508 UTF-8 bytes.

Each case runs **13 named operations × three repetitions = 39 measured calls**,
for **5,850 calls per artifact**. They cover actual query and update executions
of get hit/miss, value scans and key scans; insert, overwrite, remove, bounded
clear and refill. Repetitions share a case's canister: insert/remove pairs restore
the population, and clear/refill pairs restore the entries. These are repeated
operation samples, not three independent population builds. All expected values
are asserted, including each seed batch's final population.

**All 5,850 matched instruction counts are exactly equal.** Every saved Map
counter/capacity snapshot also matches, including allocated bytes, block counts,
retained/stable backing and IC Wasm/stable capacities. This screen is raw Store
kernel qualification through typed SDK endpoints; it is not a claim about every
application service or collection family. The parent owns broader qualification.

Original receipts: [baseline metadata](evidence/ic-baseline-metadata/results.json.gz),
[baseline Maps](evidence/ic-baseline-maps/results.json.gz), and
[cache candidate](evidence/ic-cache-actor/results.json.gz). Full per-call comparisons
are in [operations.csv](evidence/comparison-cache/operations.csv), with
[metadata phases](evidence/comparison-cache/metadata.json),
[constructors](evidence/comparison-cache/constructors.json),
[memory differences](evidence/comparison-cache/memory-deltas.json) and
[summary](evidence/comparison-cache/summary.json).

## Native behavior and exact bytes

The original raw Store reproducer uses 63/64 existing resources and two choices
of first warmed descriptor. At the page boundary it writes 65 descriptors and
rereads nine warmed descriptors; the inline first cache entry survives. The
selected implementation preserves all 65 writes and needs zero rereads. The
non-boundary controls retain one write and zero rereads.

Four deterministic complete images, each 1,327,616 bytes, are **byte for byte
identical** before and after the change. Reopening them preserves every original
resource's identity, kind and liveness. [Image hashes](evidence/descriptor-images.json)
record the comparison; binary images are ignored local outputs.

The native Map behavior probe exercises 40 profile/value/placement combinations
at 513 entries, including hits/misses, ordered scans, overwrite, remove, complete
bounded clear, refill, reopen, detachment/reclamation and stale-handle rejection.
The first baseline run used standalone raw resources. The selected run also
attaches the probe resources through the typed actor root; both pass. These
native reads/bytes are not IC instruction or syscall measurements.

The new production regression checks that creating a second descriptor page
preserves ten live scope admissions, admits the new resource, and creates no
unused cache entries. It reopens the memory and verifies every existing identity.
The focused test passes; the same compiled Store unit-test binary also passes
all **61 unit tests**. Native evidence:
[baseline probe](evidence/native-baseline.txt),
[selected probe](evidence/native-cache.txt),
[focused regression](evidence/sdk-cache-regression.txt),
[complete Store unit suite](evidence/sdk-cache-unit-suite.txt).

## Reproduction and limits

Source the worktree's `ver1/tools/env.sh`; clear native `RUSTFLAGS` and
`CARGO_ENCODED_RUSTFLAGS`; use the explicit host target, `CARGO_BUILD_JOBS=6`,
`CARGO_INCREMENTAL=0`, and dev/test debug=0. Build the probe with the canonical
application builder. The PocketIC example accepts artifact path, output directory
and `metadata`, `maps` or `both`; `POCKET_IC_BIN` must point to PocketIC 16.
For the source baseline, build the same probe against the pinned SDK commit.
The native baseline reproducer requires `BASELINE=1`; `IMAGE_DIR` optionally
captures its deterministic images.

Reproduce the comparison without duplicating either original baseline receipt:

```sh
python3 compare.py evidence/ic-baseline-maps/results.json.gz \
  evidence/ic-cache-actor/results.json.gz evidence/comparison-cache \
  --baseline-metadata evidence/ic-baseline-metadata/results.json.gz
```

Two earlier harness runs are explicitly superseded: one tried a separate raw
owner in actor mode and correctly trapped `WrongOwner`; the second used signed
opcode literals for a `nat32` argument and correctly rejected Candid decoding.
The repaired owner/root setup and explicit u32 opcodes produced the passing
receipts above. Neither failure was a Store defect. A duplicate queued native
run was canceled and contributes no additional test count.

The IC peer reviewed the matched results and metering interpretation. No stable
page, dirty-page, wall-time or mainnet latency improvement is claimed. Map
geometry changes remain a separate experiment and are absent from this fix.
