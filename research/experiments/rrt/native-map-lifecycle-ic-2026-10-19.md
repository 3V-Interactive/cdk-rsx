# NativeMap actual IC lifecycle qualification, 2026-10-19

All ten focused lifecycle checks pass for the frozen `b0cf7ebd` primitive and
`e757e488` adapter on the accepted phase4 Store. The fixture contains exactly the
six Collections files from that candidate; all other crate files match
`e44b8efd`. It contains neither the rejected direct Cell optimization nor a
descriptor-cache experiment. This qualifies the mechanism's tested lifecycle
paths; it does not establish application throughput, full capacity or combined
SDK regression results.

The [receipt](qualification/native-map-lifecycle-ic-2026-10-19/receipt.json)
indexes the complete raw checks, canonical binaries/interfaces, source snapshot,
build logs, native test and existing pic-js host. Three ordinary canonical
modules were built through the native `root::candid()` path with matching feature
sets. All three have the same public DID and different Wasm hashes. Their 322
guarded source inputs stayed unchanged. Both Cargo checksum freshness and content
fingerprints were enabled, with one owner of the warm target and 16 build jobs.
No diagnostic observer or new PocketIC client is used for this gate.

The owning module persists a `NativeMap<u32, Head>`. Each 512-byte Head slot owns
three aliases of one immutable 2,000,000-byte ByteSlot and a `ValueSlot<LargeData,
384>` whose 4,136-byte native slot selects its external Cell fallback. LargeData
also owns a separate 2,000,000-byte payload. The application root only composes
the original benchmark module and this opaque lifecycle module. This is a fresh
fixture root layout; it is not an upgrade from the earlier metered matrix's
application layout.

| Actual IC check | Result |
| --- | --- |
| Two saved Heads and full payloads | All three complete 2 MB aliases and fallback bytes match independent patterns; exact resource identities agree |
| Duplicate owning references | Inbound counts are 6 aliases / 2 fallback owners, then 3 / 1 after detaching one Head |
| Last remove and reattach in one write | Values and identities survive moving key 1 to key 2; transient copies remain valid |
| Marker replacement | Existing entry changes while preserving owning data and aliases |
| Late endpoint trap after `root::with` | Published map changes, new resources and memory growth roll back; prior values, identities, bytes and logical memory size remain exact |
| First changed-binary KEEP | Revision changes, saved values/ownership survive, transient captures reset and a post-KEEP write succeeds |
| Same-size incompatible contract | Fresh installation works; KEEP rejects nested `u64` to `i64` marker change with `SchemaMismatch`, retaining old module/state/memory size |
| Second changed-binary KEEP | Return to original binary preserves saved state; post-KEEP writes and full payload checks succeed |
| Last detach and resource reuse | Captured non-owning aliases reject after retirement, remain stale after cleanup/repopulation, and new incarnations remain live |
| Bounded cleanup with live empty owner | Three four-payload retirement batches each drain in 44 calls at budget one; last final cleanup drains in 11 and reports zero pending |

The native focused test separately checks unchanged live-resource counts and
stable allocated-block counts after warming repeated empty-owner churn. Actual
IC verifies bounded progress and stale/liveness behavior, not a live allocator
byte census: management logical memory size is only a rollback check here.
`lc_reclaim` calls `root::reclaim` directly, so the budget-one assertions include
no ordinary update's automatic eight-unit maintenance prepass.

The successful three-stage canonical replay took 0.813, 36.087 and 35.466 host
seconds, 72.367 seconds total. The first base build had already completed before
a copied ValueSlot filename caused host packaging to fail; its logs/receipt are
preserved and its uncaptured wall time is not folded into that total. The fix
changes two artifact basenames only. The native focused test compiled in 27.11
seconds and ran in 0.07 seconds. The complete actual IC lifecycle sequence took
4.063 host seconds. These times are separate from IC instruction or cycle costs;
no such performance measurement is claimed for expected traps or upgrades.

Motoko Takt's ordinary map-held records do not expose a private Cell identity per
head. NativeMap pursues that implementation direction while retaining Store's
explicit alias multiplicity, scope finalization, stale-incarnation rejection and
checked root contracts. This fixture supplies evidence for those Rust-specific
obligations; it does not compare Motoko and Rust lifecycle costs. The separate
[head mechanism screen](native-map-heads-ic-2026-10-19.md) retains its singleton
regression and synthetic-workload limits. The separate [populated SDK regression screen](native-map-sdk-regression-2026-10-19.md)
now passes behavior/memory checks with explicitly retained tiny instruction
increases accepted as no material regression. Real Takt adoption remains a
separate application gate.
