# Raw snapshot and anchor lifetime boundaries

Baseline: `28a1d8dcd7bceddf49a771ad3f322eb59994a35c`, Store format 10.
This candidate changes no persisted layout, format or migration contract.

The earlier public-API repros are recorded in
`research/2026-10-17-possible-bugs-verification.md` (C3 and E1). The original
probe source and log were read from the parent checkout's ignored
`playground/bug-triage-2026-10-17/root-check/` without editing that checkout.

## Chosen boundaries

`Module::update` and `ModuleRef::update` give trusted infrastructure both a
detached record snapshot and its raw writer. They now remember that exact
record resource's `ResourceMeta.revision`. If the callback changes its snapshot,
writeback checks the revision. A mismatch triggers a cold comparison of the
current record encoding with the original snapshot's saved bytes. A conflicting
value aborts the execution with `Busy`, so a successful nested alias write
cannot be silently replaced by the older outer snapshot. An unchanged outer
snapshot does not write back and preserves nested updates.

The revision is the existing resource revision, not a new payload counter. The
cold comparison allows a nested constructor to retain that same record without
changing its value; retention and allocation metadata alone do not conflict.
Independent child and collection writes preserve the fast path. Bound record
edits keep their existing exclusive execution borrow; generated field access and
collection operations gain no guard, field, wrapper or extra check.

`request_disposal` treats the registered owner-root anchor as an immortal
disposal boundary. Its existing root identity test now returns success without
marking the anchor or propagating intent through it. This agrees with accepting
raw retaining edges to the anchor: reclamation may release those edges without
poisoning the queue. Explicit anchor retirement remains forbidden. The immortal
anchor and the actor graph it retains remain live.

Rejected alternatives were removing writer access from raw snapshot callbacks
(which obstructs nested construction and collection use), adding checks to
every ordinary object/field mutation, rejecting anchor retention on every edge
publication, or installing rollback machinery. The selected changes use the
existing dynamic record revision and existing lifetime-boundary root check.

## Verification

Eight focused Store tests in `tests/raw_lifetimes.rs` pass. The stale root probe
uses a public `Object` alias; the stale child probe uses nested public
`ModuleRef::update`. Each proves that the inner write succeeds and is observable
inside the callback before the outer changed snapshot aborts. Both root/child
placements run, and each abort is retried from the complete restored image.
The native test host restores both arenas and reconstructs Store caches; no
caught-abort Store is reused. Controls exercise unchanged snapshots, constructor
retention of the current root/child, persistently attaching the new alias parent,
retired/reclaimed-and-reused identities, duplicate anchor counts, bounded reclaim
across reopen, no-op explicit disposal and forbidden explicit retirement.
A passing Collections regression separately constructs and edits nested modules
and Maps while writing changed root/child snapshots. The final focused native
total is nine tests.

The IC fixture uses generated actor lifecycle hooks and typed endpoint
descriptors. Its raw Store probes are test infrastructure, not an application
service example. The checked final artifact is built by `ver1/tools/build-app.py`
with the pinned compiler, `cdk-rsx-wasm` transform and Candid validation. Its
SDK source inventory is identical before and after the build. The standard
`pocket-ic = 16.0.0` Rust client drives its installed Wasm.

The final PocketIC 16 run passes on the 793,490-byte checked wasm64 artifact,
SHA256 `c2e73f2c85b8e3ebc99228034598b7a6a8c251826b0e6254e2b34d29112dac82`.
Two root and two child conflicts trap with `Busy`; after every trap, retained
and stable values remain zero and the installed executable marker remains one.
Unchanged root/child snapshots and both metadata-only retaining constructors
succeed. Constructor cleanup drains in three one-unit scopes. The two anchor
retaining occurrences drain in two one-unit scopes, leaving no retired resource
or anchor inbound reference. Explicit anchor retirement traps and preserves
state; a subsequent root/child update succeeds. No IC instruction measurement
was taken.

Final focused native and IC execution results are recorded in `evidence/`.
`native-initial-guard.txt` is the earlier full Store/Collections run before the
cold comparison refinement, pinned by `source-initial-guard.sha256`. All 672
executable tests in 98 targets passed. Its subsequent Collections doctest failed
with rustdoc E0463 (`can't find crate for cdk_rsx_store`) while using the toolchain's isolated
artifact directories. This is not reported as a successful complete Cargo run.
The parent integration lane owns the final full native gate.

`ic-fixture-lookup-failure.txt` records an earlier fixture failure after all
rollback, constructor and anchor checks had passed. Its last control reused a
`find_resource` lookup for a root Object after constructing another active
Object with a different schema. That API correctly checks only the first active
resource of a kind. The fixture now uses that initial alias only before those
constructors, and its final usability control updates the known root and child
directly. The failure's fixture inputs and artifact hashes are retained beside
the log; the final checked artifact and IC result supersede it.

## Performance scope and limits

The C3 check adds one existing-record metadata lookup to a raw callback and a
second lookup only when its detached record changed. These usually read the
scope's descriptor cache; a callback that evicts the entry can cause a descriptor
read at writeback. A revision mismatch also decodes/encodes the current record
before deciding whether it conflicts. This cold work does not run for ordinary
independent child operations. The guard uses existing metadata/cache machinery
and adds no persisted fields, normal-operation writes, field-access checks or
graph scans. The E1 change replaces the result of an existing root identity
branch and adds no lookup. Ordinary bound
operations use unchanged paths. Actual raw callback instruction cost has not
been measured here, and neither a native IO count nor a source-path argument is
an IC instruction benchmark. The parent integration gate owns representative
normal-operation performance qualification.

On the IC, these failures must trap to obtain whole-execution rollback. A
returned business error is not rollback. The IC researcher reviewed this
interpretation and the immortal-anchor policy before execution. Native image
restoration is test-host support only. These probes use valid public APIs and
truthful codecs; they do not test malformed bytes, invalid codec contracts,
arbitrary damaged metadata, a multi-message transaction or an upgrade failure.

## Reproduction

From this checkout, use the shared pinned caches and the existing PocketIC 16
server. Clear inherited Wasm flags for native Cargo commands.

```sh
source ver1/tools/env.sh
export RUSTFLAGS='' CARGO_ENCODED_RUSTFLAGS=''
export CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
lane=research/experiments/2026-10-17-store-next/lifetimes
cargo test --offline --locked --manifest-path ver1/Cargo.toml \
  --target x86_64-unknown-linux-gnu -p cdk-rsx-store \
  --all-features --test raw_lifetimes
cargo test --offline --locked --manifest-path ver1/Cargo.toml \
  --target x86_64-unknown-linux-gnu -p cdk-rsx-collections \
  --all-features --test raw_updates
python3 ver1/tools/build-app.py --manifest-path "$lane/ic-fixture/Cargo.toml" \
  --offline --locked --out-dir "$lane/evidence/artifacts" --name raw-lifetimes
export POCKET_IC_BIN=/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic
cargo run --offline --locked --manifest-path "$lane/ic-runner/Cargo.toml" \
  --target x86_64-unknown-linux-gnu -- \
  "$lane/evidence/artifacts/raw-lifetimes.wasm" "$lane/evidence/ic-result.json"
```
