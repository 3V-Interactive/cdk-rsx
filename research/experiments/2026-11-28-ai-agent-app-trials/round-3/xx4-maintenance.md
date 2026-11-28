# Maintenance desk assignment queue

A property manager needs one queue across properties to find assigned or
unassigned work due through a cutoff. V2 adds an Ashroot Hylix ordered index
on `(has_contractor, due)`, with the primary order ID as the tie-breaker.
The manager query caps page size at 12 and scans one extra candidate for a
continuation. The existing tenant query remains property-scoped and caps at 20.
The feature extends the ignored round-two maintenance desk in
`playground/xx4-round3/`. [Round two](../round-2/xx4-maintenance.md)

## How the app evolved

The persisted V1 root now names the precise V1 database type. V2 declares its
own root and explicitly admits that predecessor. The Hylix arena contract
remains shared and is reopened before binding either owner. On an admitted V1
root, the root converter takes the opaque V1 database and delegates to
`maintenance/memory/v2.rs`. That owner lists the three target tables in
destination order, with a `Reindex` mapping from each exact source table.
The V2 table declarations use the same Rust row types, key type and Hylix
backend as V1. The converter moves their primary rows and builds V2 indexes
during the one upgrade. It carries explicit row and edge work bounds and uses
`bytes: 0` under the current streamed migration contract.

The new order table selects its old property `Restrict` and contractor
`SetNull` relations as well as the previous tenant schedule index. The
additional manager index uses the same boolean field the nullable relation
clears. Consequently, removing a contractor must move affected order IDs
between assignment groups and keep the old property index consistent. Current
V2 roots reopen and bind through their own selector.
[Versioned migration guide](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#versions-and-migrations) ·
[Maintained two-image converter](../../../../tests/canisters/ashroot-probe/src/fleet/memory/v2.rs)

The native V1/V2 tests passed on their first invocation. Their inherited Wire
maximum fixtures repeated 2,501 and 2,721 encoded bytes, with allocation
thresholds of 94,208 and 103,584 bytes respectively. The same 4 KiB byte limit
and 112 KiB allocation budget apply to the public tenant query. The default
transport remains IC Wire 0.34.0. V2 adds a new endpoint and uses the prior
optional assignment extension on the old endpoint, so the original V1
generated client can keep making the tenant calls.

## First diagnostic and correction

The first canonical V1 build passed. V2's first Wasm build reached the
restoration branch, where the direct `v1::Memory::CONTRACT` expression failed:

```text
error[E0284]: type annotations needed: cannot satisfy `root::memory::v1::Memory<_>: 'static`
```

The `module_memory!` marker has a defaulted generic parameter. Use the
fully qualified `<v1::Memory as ModuleMemory>::CONTRACT` to select the
concrete version when comparing the retained module tag returned by
`Store::root_contract()`. The generated hook checks the complete catalog
before this callback runs. The two-image Ashroot fixture uses this form.
The native checks had passed because this branch only runs on the Wasm target.
The first build logs remain in
`tmp/ai-app-trials-round3/xx4/installed.2Rhh9S/`.
[Maintained root restore wiring](../../../../tests/canisters/ashroot-probe/src/root/mod.rs)

## What the agent needed

- The two-image Ashroot fixture supplied the working end-to-end pattern. It
  showed which layer selects the installed root contract, which layer opens
  Hylix, and which owner has authority to consume and replace the database.
  The guide describes each piece and links the domain converter. A short
  worked Hylix-only recipe joining those pieces would save moving between
  the root and domain files of the larger fixture.
- `Reindex` requires the exact same associated key, row and backend types.
  Reuse the original row types instead of deriving new lookalikes. Version
  the table markers and projections, and include the source files supplying
  the shared interpretation in the V2 policy.
- Freeze a predecessor's child types to its exact version before switching
  the current runtime aliases. Keep the root's upgrade hook concerned with
  attachment movement and the target's owner memory file concerned with
  mapping, limits and policy. Check both the predecessor upgrade and the
  current-version reopen on the installed artifacts.
- Rebuild an index test from data written to V1. First validate recovered
  entries, exact cutoff and tied-cursor order. Then check a relation action
  that changes the new projected key, fresh assignments, and reads through
  the old client. That distinguishes the initial backfill from normal
  write-path maintenance.
- This was a day-two task by the original author. The round-two baseline,
  bounds, strict record equality adaptation, and client runner were carried
  forward. New work was concentrated on the new query, its schema and the
  versioned lifecycle. Compare friction at those integration points.

## Installed result

Eight checks passed against the prepared wasm64 pair and PocketIC 16.1.0.
V1 was populated with two rentals, one contractor and four orders spanning
both properties. The new client read V1 with the nested assignment field
absent. After V1-to-V2 KEEP, both generated clients decoded the same 76-byte
tenant reply. Exact old values and the cursor survived, and V2 exposed two
present assignments.

The rebuilt manager index returned assigned IDs `[17, 23]` by day and
primary ID. A one-record page returned ID 17 and a cursor that resumed at
23. The unassigned queue through day 3 was `[25]` and through day 8 was
`[25, 19]`. A tenant was denied the manager queue and a request for 13
entries was refused. `Restrict` still protected the referenced property.
Removing contractor 80 cleared exactly two links. The assigned queue then
returned no rows at that cutoff and the unassigned queue returned
`[17, 23, 25, 19]`.

Fresh assignments built a populated wide-key index. The tenant maximum case
returned 20 96-byte summaries with maximum-width keys and due values, a
continuation and present assignment fields in a 2,721-byte reply decoded by
both clients. A second KEEP from V2 to the same V2 image retained the new
index page of 12 records. A subsequent reassignment changed both the manager
index and the tenant view served through the V1 client.

The full V1 client bundle, including the descriptor and both JavaScript runtime
sidecars, is byte-identical to the delivered V1 bundle from round two. Both
round-three receipt `rustflags` used the same order for the equal-length Cargo
home and SDK remap prefixes, and both emitted compiler identity
`11404ce4c719458252ce414eeaa661c5beb993cdd3f62c358ea2a5a88ff21611`. The pair
used the snapshot's deterministic remapping with the ordinary environment.

## Provenance and reproduction

Unified commit `4c57b5943ff45130649d3e46429c7601939cbaa8`, SDK Git tree
`087b314d4f2d7a8b0a4a1b9f403a340497304803`, Rust `nightly-2026-10-15` commit
`7df81381d027710708209f36b98d11b1c88f8d2e`. Built from the frozen snapshot and
the relocated app's own seeded Cargo registry. Both receipts contain 1,606
source paths, including 1,589 under the snapshot SDK. The SDK subset digest is
`76a2fb60af15044196f17bfedb01eea5406d356c0c75f87c6fae453eafb36253`, hashing
entries in SDK-relative path order as `<sha256> <bytes> <SDK-relative path>\n`.
The complete shared source receipt SHA-256 is
`251e66572e42c9a5b9c954726a8f11cc66ed213b8265866875663f3f1bc42e49`.
The installed runner verified 1,626 input and output records per variant.
The PocketIC binary SHA-256 is
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Version | Canonical prepared Wasm SHA-256 | Generated client SHA-256 |
| --- | --- | --- |
| V1, default features | `dda89ac49edc7e451ca41ccd3309fc759887aeafafff62f0c9ff90858980d927` | `8031db8dadb8c26c402dac20e09f62cf93814890dca047a6b11599da67c9b9ed` |
| V2, feature `v2` | `4ad9aaca6340e6cd8e461750a745ed035ccb9581ec17e693966e18935c5f2379` | `ca52ffa9467aef9aa4735fb30434a7f173d1184d266835834a28893903daa222` |

Initial native V1 and V2 tests took 21.08 and 2.42 seconds respectively. The
first canonical V1 took 93.3 seconds before the V2 compile error. The final
warm-target canonical builds took 41.4 and 52.1 seconds. The first installed
call passed at 19:06:27 UTC, migrated views at 19:06:35, and the repeated KEEP
and post-restore write at 19:06:37. These are wall-time observations from a
concurrent app trial.

From the repository root, seed the lane's private Cargo registry, then run
`bash playground/xx4-round3/run.sh` with the prepared snapshot. The runner
sources the snapshot environment, makes fresh receipt directories and uses
the pinned binary. The accepted local evidence is under
`tmp/ai-app-trials-round3/xx4/installed.AYO13l/`.
