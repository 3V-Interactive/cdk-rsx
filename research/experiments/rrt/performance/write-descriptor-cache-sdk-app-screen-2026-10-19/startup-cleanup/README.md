# Release startup admissions: large penalty removed, small costs remain

Source `c12487e6` releases the 64-entry descriptor cache at successful actor
installation boundaries. It removes the large heap penalties from the original
cache candidate, but still fails the strict SDK nonregression gate. It remains
isolated; no heavy RRT build or new upgrade qualification was launched.

A private Store helper drops only decoded descriptors after `drain_root` in
`initialize_actor` and `open_actor`. Converted and same-version installations
converge through `open_actor`. The following service binder has only immutable
Store access; runtime restoration happens later. Generated Wasm init/KEEP and
direct native ActorMemory paths therefore reach the same cleanup. Ordinary root
calls use their already bound Actor, not `open_actor`; the SDK's per-scope Store
`reopen` is a different function and does not clear this cache. The first normal
write lazily allocates the full 64-entry cache and retains normal reuse.

There is no public API, Store field, saved-layout, owning-edge, finalization,
rollback or hot-path change. Descriptors contain plain IDs and metadata without
persistent owning Drop behavior. The helper releases transient scratch only.
The [independent review](../../../descriptor-cache-startup-2026-10-19.md) and
constructor trace are recorded in commits `18f48969` and `69275162` respectively.
The trace finds three constructor write scopes, with three descriptor keys for
heap and six for retained/stable.

## Matched populated application result

All 2,568 calls across 96 rows at N=100/N=100,000, three trials, preserve exact
business actions, results, population and inspected state against phase four.
Reported memory capacity is identical everywhere; each instruction total repeats
exactly in all trials. All 349 source guards, fresh canonical DID equality,
artifact markers and ordinary/observed smoke checks pass. The qualified unchanged
runner and upstream control are reused. No no-op count is subtracted.

| Control | Sum of row-mean instructions | Worst row | Regressing rows |
| --- | ---: | ---: | ---: |
| Retained | −0.53910% | +0.004884% | 6 |
| Stable | −0.51247% | +0.130002% | 6 |
| Ordinary heap | +0.007881% | +0.083023% | 6 |
| Upstream stable | Exact | Exact | 0 |

Every N=100,000 heap row is now exactly equal to phase four. At N=100, heap
previews add 549 instructions per call; distributed transfer/checkout add 1,722
per 32-call interval and mixed adds 1,123. Fixed transfer/checkout rows are exact.
Retained preview rows add 38 per call at N=100 and 80 at N=100,000; stable previews
add 1,050 per call. All other retained/stable rows improve. These small residuals
are not the former 80,000-instruction tracking quanta.

WABT decoding of the existing startup/uncleared-64 heap artifacts again finds
identical globals, all nine query/update wrapper texts, all 373 defined direct
callees and element table text. Forty-four indirect-call operators limit this
comparison; it is not a complete dynamic or memory-address trace. Together with
the source-only lifecycle change, this supports allocation state as the reason
for the residual costs. It does not prove a specific free-list/address cause.
The large charge reduction alone does not authorize silently accepting the
remaining deterministic regressions.

## Gates and cost

Three focused native tests pass: 64-entry layout; initialization followed by
normal cross-scope cache reuse with unchanged saved bytes/stats; and typed
conversion plus same-version installation. The release test compilation takes
45.00 s and execution reports 0.00 s (94 unrelated tests filtered). The first
attempt had a test-only unqualified Result alias error, fixed before source
freeze. No runtime change was needed for that error.

The warm observer takes 0.087 s; complete canonical retained/stable/heap builds
15.847/9.184/5.667 s; PocketIC execution 22.299 s; report audit 0.132 s. Compilation
uses two exclusively owned warm targets and both content-freshness controls.
These shared-host stage times are not a controlled build-speed comparison.
Targets were released after completion. No Chat/Fourcans target was used.

[Receipt](receipt.json) contains all rows, commands, hashes, guards and the
independent-review references. [`packet.tar.gz`](packet.tar.gz) includes raw
results, stage/Cargo provenance, focused logs, the source patch, scripts, and the
unique heap artifact used by the no-build WAT comparison. Other prepared binaries
remain in the ignored frozen run directory. The uncleared-64 comparison input
is preserved by the preceding fixed-capacity packet.
