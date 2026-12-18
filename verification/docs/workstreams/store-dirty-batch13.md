# Actual dirty Store guards — batch 13

Work starts at factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane advances actual Hylix
record guard/decode/flush composition. SDK code and runtime-fix counter **2**
are unchanged. Reviewed producer/results are recorded below; development
passes do not qualify later source edits.

## New connected source contracts

| Caller | Actual source and new guarantee |
| --- | --- |
| `guard` | Public Hylix Write body, complete FrameRecords.get cache miss, load/read_value/Codec decode, actual boxed publication, mutable snapshot borrow and dirty marking. Actual ModuleRef.write supplies its native DataMut pin. Scalar edit then natural Write Drop releases the original typed Record RefMut and actual Context loan while retaining the dirty edited snapshot. |
| `flush` | Same actual miss/guard/edit/Drop trace, then actual Buffered.flush callback body on that same snapshot/storage. The edited scalar and unchanged nested handle publish once, dirty clears, and a repeated clean flush performs no additional write. |
| `failure` | A lawful live Storage refuses the miss read after native guard acquisition. Error::Hylix propagates, no cache entry is published, both original native borrow and Context loan release, and a same-frame successful retry decodes/edits one dirty snapshot. |

The complete original get, guard and flush bodies remain staged. Only provider
callback entry is replaced: selected_get_in receives the caller's existing
Storage read borrow, and the public Write body calls that selected getter.
Buffered.flush uses the established direct-Storage entry projection. Reversing
the exact signature/call replacements recovers the original bodies; no decode
result, dirty snapshot, successful guard or flush outcome is supplied.

A genuine initialized typed PhysicalModule<Record<Row>, ()> Box supplies the
original observation pointer. Actual Store insertion/bind/root metadata and
ModuleRef.write resolution execute under the retained-directory target receiver.
The native Record interpretation/module tags are fixed fixture inputs, not
compiled ABI certificates. Global substitutes Nyxus allocation; the B11 live
range observer forwards allocation/deallocation and supplies only numeric
containment. It grants no pointer ownership. Original typed allocation and its
one actual descriptor supply that ownership independently.

The actual borrowed Context/Active and native DataMut/Deref/Drop bodies execute.
A fixture frame ends with the actual no-loans check and Active exit, without
calling finish or substituting a fake finalizer. Direct typed-cell observations
show the original Record is mutably borrowed during Write and unborrowed after
Drop. An entries shared loan safely observes the actual boxed snapshot. Neither
public Read nor complete heterogeneous FrameRecords.finish is a formal export.

The lower Image is one actual initialized four-slot byte allocation with checked
bounds/generations, exclusive writes, exact retirement counters and controlled
read refusal. It is not the production Arena. The two-byte Row codec is pure
and exact-size; ordinary Drop is inert, with one supplied nested stable-block
handle retired only by explicit HylixValue retirement. Guard/edit/flush preserve
that live block and an unrelated byte neighbor. Those laws, unique descriptor,
correct frozen interpretation, std/Any/RefCell/TypeId/Global/compiler/verifier and
native TLS semantics remain premises/leaves. No physical allocator/PageSource,
Rust alias-permission, arbitrary codec/module/history, Wasm or IC theorem is
inferred.

Context is retained in ManuallyDrop and the physical descriptor/Store directory
remain retained after boundary assertions. There is no final Context/owner Drop,
leak-freedom or complete provider-frame theorem. No reference into that retained
stack Context escapes a helper, and it is not used after its fixture ends.

## Bounds and independent controls

The current guard harness and both negative controls pass `keep_dirty`
to [the common guard helper](../../proofs/store-dirty/kani/support.rs).
Only the flush harness passes `flush_after_guard`. This static selection
keeps the two publication assertions out of the other harnesses. Both
assertions must be reachable and successful in `flush`. Admission rejects
an unexpected authored assertion even if Kani marks it unreachable.

All three positive callers range over every u8 scalar. They use one physical
module and one cached type, one nested allocation, one record and one neighboring
allocation in four initialized two-byte slots. Default unwind4 remains; fixed
six-slot observer loops use7 and the actual32-byte signature comparisons use
memcmp36. Every safety/unwinding check and normal90-second harness cap remains.

There are21 independently inventoried positive assertions and three reachable
covers: guard7/1, flush9/1, refusal/retry5/1. The two semantic negatives execute
the byte-identical guard helper and fail only their designated false no-decode
or dirty-discard assertion. Each includes all six helper assertions and one
reachable cover. The separate resealed source control changes actual dirty
publication from true to false and must fail canonical reconstruction. Original
artifact audit reconstructs stage/source fragments, full environment/commands,
manifest, tools, actual exits and complete source-authored check populations.

## Separate full-SDK native execution

The standalone native fixture uses actual public Store/Actor/Hylix APIs, an
actual Hylix Arena over VecMemory, u64's SDK codec, complete provider TLS and
natural native Core/provider teardown. Three fresh processes use values0/1/255.
Each checks native/cached guard exclusion, repeated read aliases, ordinary
callback Err completing/publishing an edit, later successful edits and queries.
This finite native lifecycle is separate from the two-byte formal Row/Image
projection and does not prove arbitrary full-frame or installed-IC behavior.
Symbolic native module/Arena tags are not ABI qualification.

Ordinary Store Err may finish writes. Consuming conversion/invariant/publication
failure must reach the fatal boundary; a native caught panic is not rollback.
Migrations remain one synchronous upgrade with DTS. This lane adds no journal,
continuation messages, denial mode or runtime bookkeeping.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_dirty.py all
python3 -B tests/verification/run.py test_store_dirty
python3 verification/tools/store_dirty.py audit --output /original/output --seal-sha256 ORIGINAL_SEAL
```

## Development diagnostics

The first `7e0b410da` probe retained unwind4 for the32-byte signature comparison;
its ordinary unwind assertion rejected that insufficient domain. `eb5ef9221`
retained the established checked memcmp36 domain, but its larger public Write →
public Read/reopen → flush composition reached the unchanged90-second cap.
No partial report was admitted. The reduced `bfdc8482e` guard probe first stopped
at obligation parsing because generic-call commas appeared inside an assertion;
`4afb15716` moved observations into locals and passed the actual guard boundary
in15.8s. `a2ebe7e2f` then joined the reduced boundary to actual flush/clean retry
in25.4s. `d8c6ccc3b` passed refusal/retry in33.9s. Those are development source
identities, not fresh results for this later runner/native/notes closure.

Native `facb55641` initially omitted Arena.format's explicit contract argument.
`62616a2c2` compiled and executed its first case successfully, but an incorrectly
copied expected sentinel rejected its output; the following runner fixes the
sentinel. These are fixture/admission repairs, not runtime defects. Full
Context/FrameRecords/provider composition remains an explicit frontier; no
larger whole-frame SAT rerun is retained as a new method.

Only authored proof source, Cargo fixture/lock, runners, tests and concise notes
are committed. Raw reports, receipts, binaries, copied stages and caches remain
ignored until independent review and cleanup.

## Reviewed original cohort

Qualified producer `cd9139e662f3f02f39e30b633f3c8bd7217847e1`, SDK unchanged
at the pin above. Root independently reconsumed all seven original artifacts:
complete source/stage/manifest/tool/profile/environment/command declarations,
actual process exits, all source-authored obligations/checks and native compiler,
dependency and executable records. No proof or native case was re-executed by
that audit.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `guard-body-3ab544b8` | Resealed dirty-publication mutation rejected | `e701b35b0e3c773db9171368980daf2229bf8dd1a3e641a92649d3a201481d9a` |
| `guard-ba2c5c4a` | Seven assertions and one reached cover | `39ed50bf24817356642aadeaff4e9977e5ef55902045d1ea2742a385090e86f8` |
| `flush-6b68f66d` | Nine assertions and one reached cover | `83ec874d7377edf26e793774ef6da6c83544e1b374e5185c6f798c43cba4185c` |
| `failure-b374ab8b` | Five assertions and one reached cover | `30b296795a3ec3bce7053eb5ffefccff269caa3035a60c7afc80eeefcafe5269` |
| `decode-negative-2e72b76d` | Only designated false no-decode assertion fails | `554d00f5dd6530c502521431ec7a1119855f00c849e8ccb82113035bb00bc526` |
| `dirty-negative-290ea90f` | Only designated false dirty-discard assertion fails | `90c7cbdb313c68f9843a41d644b7489a43d5d30b97edd8e96d75610758bbf465` |
| `native-c1f1d06e` | Three fresh public Store/Arena processes pass | `c20974dd60e46bfb1e994966a35d331593a56a7628309f3174f31afc68bf9dda` |

Original directories have prefix `verification/tmp/store-dirty-` under
`playground/verification-20261107-13/e-store/`. Original map
`verification/tmp/store-dirty-final-map.json` has SHA-256
`12c945a95a04e6f47cc786f435173926412b8d052a692137f8a53fb9a5c28969`.
The guard, flush and failure proof times were respectively 16.542, 28.310 and
32.233 seconds; these are original bounded proof timings, not runtime costs.
Eight focused admission tests passed. Complete Context/heterogeneous finish,
provider-entry/physical authority and arbitrary owning histories remain open.
Reviewed generated output is removed during worktree cleanup.
