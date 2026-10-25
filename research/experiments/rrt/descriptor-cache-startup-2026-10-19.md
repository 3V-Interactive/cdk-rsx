# Descriptor-cache demand at the SDK root boundary

The SDK application's actual generated root constructor touches **three distinct
descriptor keys in heap mode**, and **six in retained/stable mode**, across
three Write scopes. Every observed descriptor key is inserted into the cache;
the resulting live resource counts are also three/six. The trace observes no
additional constructor-temporary descriptor keys. This measures the constructor
and service binding, rather than inferring cache demand from final live counts.

| Actual root::create feature | Write scopes | Distinct get/insert/decode keys | Live resources |
| --- | ---: | ---: | ---: |
| heap | 3 | 3 | 3 |
| retained | 3 | 6 | 6 |
| stable | 3 | 6 | 6 |

The heap benchmark still creates its persistent root and marker module, then
bypasses root::with in its ordinary heap endpoints. The fixed cache therefore
retains an 18,432-byte allocation populated during installation even though
those endpoints need no subsequent Store Write admission. Reducing its fixed
capacity alone did not resolve the independently measured SDK regression.

A simpler general boundary exists before adding adaptive cache policy:
module/actor.rs finishes initialize_actor and open_actor by draining root
retirement work. upgrade_actor converges through open_actor for both the current
contract and completed conversion. All Write scopes have finalized at that
point. Dropping only decoded descriptor admissions there releases startup
scratch; it does not touch persistent bytes, ownership, disposal queues,
schema/revision checks or the Store control-byte cache. Binding afterward takes
an immutable Store and performs reads. Generated runtime restoration occurs
later, and its first actual update can allocate/reuse the ordinary 64-entry
cache. No per-command branch or new public API is needed.

The SDK agent owns the separate startup-cleanup implementation and qualification.
Frozen source `c12487e6` implements the two private-boundary calls and plain
descriptor-cache drop. Independent read-only review finds no blocker: the cache
contains raw derived IDs, has no owning destructor, and the 64-slot representation
and ordinary Write path are unchanged. The owner reports three focused native
checks passing; the actual SDK regression screen is still pending. The packet
records the exact reviewed source hashes and diff.
This trace does not prove that the proposed cleanup resolves IC address costs.
On same-version opening, Store starts without admissions; typed installation
still rejects incompatible contracts before interpreting saved state. Conversion
can reuse admissions throughout installation, releasing them only after its
final successful open/drain. Traps retain the existing IC rollback boundary.
The startup helper must never move disposal/finalization outside Write scopes.

The [probe](experiments/descriptor-cache-capacity/boot.py) invokes the actual
app-scenarios root::create with Store<HybridMemory<VecMemory, VecMemory>> and the
unchanged heap/retained/stable features. It records cache get/insert, descriptor
decode and Write start/end keys under a cfg-only trace, then restores frozen
5388e6d2 storage source. There is no native DID extraction, Wasm build or IC run.
The trace's own native allocations mean its addresses/timings are not IC address
or footprint evidence. Initial compilation was 16.595 seconds, followed by
7.862 and 5.664 seconds for the two feature variants, using the pinned compiler,
both content-freshness flags, four jobs and the lane's exclusive native target.

The [packet](qualification/descriptor-cache-startup-2026-10-19/receipt.json)
preserves raw events, the exact instrumented storage snapshot and binary/source
hashes. All 307 tracked SDK/application source/config inputs checked afterward
match the exclusive checkout commit; the producer's only temporary production
edit is the separately recorded instrumentation. No independent whole-source
pre-run snapshot is claimed. This is source/constructor evidence, separate from
the fixed-capacity timings, actual IC lifecycle gate and SDK nonregression gate.
