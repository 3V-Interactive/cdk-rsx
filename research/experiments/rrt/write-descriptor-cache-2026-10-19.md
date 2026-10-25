# Reusing checked descriptors between ownership scopes

Candidate is isolated on phase-four `e44b8efd`; it contains no Cell value-root or
NativeMap changes. The [short IC screen](write-descriptor-cache-short-ic-2026-10-19.md)
passed and selected it for full-workload, lifecycle and SDK gates; production
integration remains pending. The matched native mechanism screen supports a
fixed cache; the first B-tree transfer was rejected for rotating-set regressions.

**Later gates:** [17 actual IC lifecycle checks](../../ver1/research/experiments/descriptor-cache-ic/README.md)
pass. The [populated SDK screen](performance/write-descriptor-cache-sdk-app-screen-2026-10-19/README.md)
preserves all outcomes and improves retained/stable cases, but regresses ten
large-heap cases (1.06% summed row-mean instructions; worst case 21.06%). This
blocks an overall nonregression claim and production adoption pending investigation.

## Behavior and authority

`Store::write` lends a bounded decoded-descriptor cache to its fresh Write and
returns it only after `finalize_disposals` succeeds. Read admissions, block and
object admissions, private-pool controls, scratch, placement and pending disposal
sets remain fresh. Detach/reattach and unowned-object retirement still resolve at
every existing scope boundary. Cached IDs do not own resources.

The selected cache is a lazy boxed array of 64 direct-mapped entries. It compares
the complete descriptor slot before returning a hit; unchanged checks then admit
Store identity, serial, owner, liveness and supported storage. A collision drops
only derived facts. Namespace identity is still checked before every lookup.
The native layout gate reports Descriptor 280 bytes, cache wrapper 8 bytes, boxed
array 18,432 bytes/alignment8, and Store<VecMemory> 256 bytes (control 248). The same
wrapper/array size and alignment expectations are compile-time assertions for
64-bit targets, including the completed Wasm64 screen build. No saved format changes.

The public backend `Memory` trait is now unsafe. Its value owns unique authority
over its complete byte domains for its lifetime and supplies truthful initialized
bytes; wrappers preserve that authority. Clones may deep-copy an image, while
shared counters do not permit payload writes. The IC platform's existing unsafe
retained/stable constructors already require exclusive domain authority. No new
lease, global epoch, journal or finalization mechanism is introduced. Ordinary
application root/module APIs remain safe.

This makes an existing trust boundary explicit. A safe copying Rc<RefCell<Vec>>
backend under the prior trait allowed two Stores to alias. The old persistent
control cache returned len = 0 after another Store committed len = 99; reopening saw 99.
After Read evicted the first Store's control entries, the old scope-local Write
saw a later len = 123, whereas reused decoded metadata kept len = 0. Both cases are
archived as historical negative probes, not supported alias behavior. The current
probe has no knowingly invalid unsafe Memory implementation.

All current repository implementers were audited. Wrappers own their Vec or a
unique Memory capability and share only telemetry/failure controls. Two fixtures
needed real corrections: the identity backend now deep-copies payload bytes when
cloned, and the sparse address-tag test backend now records every write and
reports a valid virtual length instead of discarding writes beyond len = 0.
Historical frozen qualification snapshots remain unchanged.

## Mutation-path audit

| Mutation | Descriptor coherence |
| --- | --- |
| Creation, reused slots, graph retains/releases, pool links, retirement and final reclamation | `save_descriptor` publishes the full record and updates its cache entry |
| Direct root/block edits and object writes | `publish_revision` or the object-write path updates the cached revision |
| Allocation-list head changes | `save_allocation_head` updates cached head and revision |
| Freeing the current root | Root-byte clearing also clears the cached root |
| Metadata/root replacement | `publish_blocks_checked` updates the exact cached meta fields |
| Fresh descriptor-page initialization | Only unused slots are initialized; there is no admitted identity to preserve |
| Reopen, native rollback restoration, new binary startup | Construct a Store with empty admissions |

The narrow get_mut sites follow admission with no intervening admission of a
different resource: their byte closures cannot safely reenter the mutable Store;
allocator/private-control paths remain under the same owning resource. Graph
operations that cross resources re-read canonical records and use full saves.
The focused regression deliberately collides slots differing 64 across both
backings and alternating owners, then changes roots/revisions and adds/removes
counted cross-storage edges. It also tests scope-finalization retirement,
detach/reattach, descriptor serial reuse, abort restoration and reopen.

## Native mechanism screen

Raw-Store microbenchmark, not application time or IC instructions. Each case has
100,000 fresh ownership scopes, either one rotating resource or16 touched per
scope. Resources are populated before measurement, reopened, then given an
untimed no-op update. Read and metadata-edit bodies use identical work. Five
independent timing-process pairs alternate binary order; separate counter builds
measure actual descriptor misses/decodes, explicit backend traffic and host heap
allocation calls/bytes. Every process verifies metadata/revisions, reopen and
budget 1 retirement cleanup. These rotating sets test admission churn, not
resource-creation throughput.

Preliminary ratios below are median candidate/control nanoseconds. This stage
preceded the explicit unsafe trait and final collision/layout regression additions;
runtime cache logic is the same. Exact frozen-source receipts follow separately.

| Working set / touched per scope | B-tree reused read/edit | Fixed fresh read/edit | Fixed reused read/edit |
| --- | --- | --- | --- |
| 1 / 1 | .582 / .700 | 1.794 / 1.504 | .367 / .575 |
| 16 / 1 | .570 / .866 | 1.717 / 1.351 | .321 / .621 |
| 16 / 16 | .151 / .486 | .711 / .745 | .122 / .412 |
| 64 / 1 | .209 / .417 | 1.219 / 1.164 | .107 / .249 |
| 128 / 1 | 1.295 / 1.202 | 1.233 / 1.161 | .986 / .944 |
| 1024 / 1 | 2.112 / 1.906 | 1.215 / 1.143 | .989 / .951 |

360 preliminary processes passed. In hot 16/full, reuse reduces 1.6M descriptor
misses to 16. The fixed cache uses 36 heap allocations versus 300,035 for the
scope-local baseline. In 1024/one, fixed reuse intentionally misses all 100,000
lookups; backend traffic is unchanged and heap calls are 200,008 versus 200,007,
including the one initial box. B-tree reuse instead made 280,983 heap calls and
allocated 342.95 MB cumulatively versus 49.60 MB. These are transient host allocator
traffic, not persistent resource counts or live memory. The persistent resource
and block inventory stays identical throughout each measurement.

The fixed cache retains 18 KiB of transient metadata, even if the working set is
one resource. Its first allocation/initialization and IC first-region charges can
matter. This host screen does not predict IC savings; final selection needs a
matched normal short workload and unchanged cleanup/upgrade behavior. It does
not establish overall SDK nonregression. Hot-set gains are not universal hit
rates for RRT, and the 128/1024 cases deliberately collide all64 cache slots.

## Focused qualification

58 native tests pass: Store invariants 27, raw alias/lifetime checks 8, native Cell
set 3, new cross-scope descriptor regressions 2, Memory unit tests 6, typed-root
admission 1, identity backend tests 10, and layout 1. Three Memory compile-fail docs
pass, including the unsafe-implementation requirement; locality bench compilation
passes. The final expanded collision regression and layout assertions were also
rerun directly. No full SDK suite, application build or IC lifecycle gate was
performed in this research tree before the source freeze.

Source is frozen at `5388e6d2`. The [native packet](qualification/write-descriptor-cache-2026-10-19/receipt.json)
contains all 360 raw timing/counter processes, original producer/source snapshots,
binary/dependency hashes and focused final-source logs. Its replay script verifies
artifact provenance, every five-pair median and unchanged persistent write traffic.
Root and IC source reviews found no blocker. The provisional Wasm build passed in
356.635 seconds with all 362 source guards unchanged and explicit frozen-interface
exceptions. Its 64-bit footprint assertions passed Wasm64 compilation. Ordinary
and observed short screens preserved exact work and zero tails, reduced complete
entry instructions by 12.39%, and completed in 17 rather than 20 rounds. This
selected the candidate for further gates, not production integration; the screen
does not replace a fresh canonical interface build.
