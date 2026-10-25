# Rechain idempotency: reuse owner-local metadata

Status: isolated native candidate `beb24ecb`, not selected. Base `74c53af1`;
no IC build. The production diff changes only `idempotency/mod.rs`.

An ordinary accepted Fourcans replay projects the same idempotency module eight
times: `records`, `max_records`, `records` during preparation; `chain`,
`expiration`, `expiration`, `records` during commit; then `expiration` in
`next_expiry`. The proposed change takes one detached owner-local record snapshot
per prepare/commit phase, reducing those eight module accesses to three. It keeps
every HashMap/Map operation and admission, the exact fingerprint and canonical
payload encoders, both writer reservations, expiry ordering and the 1,000-record
pruning bound. It changes no contract, persistent representation or SDK API.

This is a source operation count, not an instruction forecast. The older fine
heavy profile attributed 5.08% globally to module get and 2.57% to projection,
but has no Rechain cross-matrix and predates later runtime improvements. It
supports a cheap access experiment, not a claimed current Rechain percentage.
See [the original profile](instruction-profile/results-2026-10-18.md).

## Why the snapshot is valid

`idempotency/memory/v1.rs::new` alone assigns `chain`, `max_records`, `records`
and `expiration`. No setter or full-record edit exists in the idempotency module;
subsequent operations mutate the two collections' contents. A snapshot contains
their typed identities and immutable configuration, not copied collection data.
It is obtained afresh in commit, never carried through a prepared plan or another
reducer's callback. Nothing crosses an await or survives the method invocation.

`Bound::get` calls `ModuleRef::get` and the ordinary versioned Object reader.
Binding a snapshot's typed handle through `self.memory.bind` still enters the
normal `CollectionAccess` and collection metadata/liveness/schema admissions.
There is no admitted-pointer cache, raw handle shortcut or new persistent pin.
Full-record decoding does more field decoding than a single projection, so
duplicate/error paths can lose despite fewer accesses on accepted writes; they
must be measured too. Malformed stored records remain errors, not trusted input.

Validation order stays age, future time, fingerprint and retained duplicate,
explicit admission expiry, capacity, then business preparation. Metadata-free
preparation performs no module read. A commit without an identity must continue
skipping chain equality: the separate unrecorded maintenance chain intentionally
prunes the business chain's index. Each commit still reads fresh mutable
collection contents and prunes before inserting its new identity.

Motoko's `Idempotency` binds `MU.access(xmem)` once, then directly reads these
fields in its pure reducer and captured commit callback. Reusing a short scoped
Rust snapshot follows that access pattern while retaining RSX's independent
object and collection admission. Motoko's expiry buckets and the Rust flat expiry
index remain unchanged; this experiment does not replace their algorithms.

Source anchors: `cdk-rsx-rechain/src/idempotency/mod.rs::prepare_request` and
`commit_plan`, `idempotency/memory/v1.rs::State`, Store `binding.rs::Bound::get`,
`module/reference.rs::ModuleRef::get`, `object.rs::Object::get`, and Collections
`retained/hash_map.rs::HashMapView` / `retained/map.rs::MapView`.

## Cheap decision gate

The manual `tests/snapshot_probe.rs` includes the existing `core.rs` fixture,
avoiding a second schema/dispatch implementation. Population is committed before
timing. Each measured operation opens and returns from its own ordinary actor
write scope; the sequence includes the existing next-expiry selector. Eight
cases cover accepted writes, duplicate-before-business rejection, business
rejection, future/old/expired requests, capacity rejection, and the exact
1,003-record / 1,000-then-3 expiry boundary. Every result and final counter/index
is asserted; an untimed digest covers outcomes, expiry selectors, stats and
canonical block contents. Native timing is only a mechanism screen.

Build separate unchanged-control and candidate executables with the pinned
compiler, release profile, both content-freshness settings, one exclusive target
and 16 jobs. Alternate the saved binaries, retain all samples, and compare exact
digests before timings. Run the existing Rechain tests, including canonical hash
and fingerprint oracles, rejection purity, maintenance-chain ownership, reopening
and bounded expiry. Preserve the source diff showing encoders/framing untouched.
Only a useful result warrants a subsequent short matched IC screen.

## Native result

All 40 measured processes (ten ABBA blocks, 20 samples per arm) pass exact
outcome/state/content digest comparison in all eight cases: 320 case rows and
143,480 timed dispatches. Two untimed process warmups are excluded. Median
sequence wall times follow; these are native timings, not IC instructions or
throughput. Each row has 512 calls except the three-call expiry sequence.

| Case | Control ms | Candidate ms | Change |
| --- | ---: | ---: | ---: |
| Accepted replay write | 7.138152 | 6.970343 | −2.35% |
| Retained duplicate | 0.686537 | 0.689372 | +0.41% |
| Business rejection | 0.756467 | 0.732342 | −3.19% |
| Future timestamp | 0.505793 | 0.497138 | −1.71% |
| Too old | 0.503053 | 0.499138 | −0.78% |
| Explicit admission expiry | 0.698657 | 0.702848 | +0.60% |
| Capacity rejection | 0.830497 | 0.778917 | −6.21% |
| Bounded expiry, 1,003 → 1,003 → 3 → 0 | 0.104300 | 0.101770 | −2.43% |

The accepted improvement is modest and its sample ranges overlap. Future/old
requests return before the changed code yet their timings vary too; small
positive or negative native differences should not be treated as exclusive
mechanism costs. Duplicate and explicit-expiry increases are retained in the
result, not rounded to equality. No whole-Fourcans benefit follows from this
screen.

The unchanged existing gate passes 35 tests: 13 library, six archive, 15 core,
and one native composition test. It includes duplicate-before-business/expiry
precedence, pure capacity admission, metadata errors, separate maintenance chain,
1,000-record bounded pruning across reopening, opaque child ownership, committed
failure abort, and the frozen canonical block-hash/fingerprint oracles.
The manual screen validates all 640 accepted-case canonical blocks. The expiry
case's normal query limit returns 1,000 of 1,003 blocks; its digest additionally
includes the complete final tip hash. It does not claim to compare an unqueried
payload independently.

The ordinary control build took 41.795 s, the candidate build 26.206 s, and the
existing gate including compilation 16.605 s. Those builds have different cache
temperatures and establish no compile speedup. All 40 probe processes together
took 2.360 s wall time. Both binaries used the same exclusive native target,
release profile, 16-job ceiling and the pinned content-freshness settings.

[Receipt](qualification/rechain-idempotency-snapshot-2026-10-19/receipt.json),
[exact unchanged encoding/contract inputs](qualification/rechain-idempotency-snapshot-2026-10-19/source-proof.json),
[all comparison ranges and digests](qualification/rechain-idempotency-snapshot-2026-10-19/comparison.json),
[compact raw replay](qualification/rechain-idempotency-snapshot-2026-10-19/replay.tar.gz),
and [comparison driver](experiments/rechain-snapshot/compare-native.py).
The 29 KB archive contains logs and hashes, not another SDK/control source packet
or executable copy. Saved native binaries remain in the isolated tree's ignored
`rrt/tmp/rechain-snapshot` directory for review. No further build/run is needed to
assess this native result.
