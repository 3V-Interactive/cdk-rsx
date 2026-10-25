# Indexed and frozen collection optimization, b20 round

Base: b20da38610a9717f021a39816e6dca63bc93c960. Worktree: minima-next-20261022/worktrees/indexed. No shared SDK/Store edits, no Wasm builds, no nested agents. Original reports/archives remain frozen.

Ranked before implementation:

1. Remove duplicate authority validation on actual payload paths in BitmapSet and FrozenPrefixSums. read_at validates the genuine Collection authority before exposing bytes. Retain owner validation for all zero-fetch answers and preserve batch output/visitor rejection ordering. Current scalar distant32 endpoints: Bitmap838015.375, prefix1309043.28125; these totals include page/protocol work, so this is an instruction hypothesis rather than a measured CPU saving.
2. Replace per-request node division in FixedVec/SlotArena group-boundary scans with one remaining-records boundary per group, using nonnegative sorted-index differences so no overflow is introduced. Slot distant32 grouped775920.15625 versus scalar837176.8125; distant groups can lose to scalar in other populations, so preserve full endpoints and do not claim a universal grouping win.
3. Add explicit frozen bulk lookup APIs with bounded transient preparation, immutable within-call node reuse, original result positions, duplicate handling and early-stop/error semantics. Sorted build+verify8192 costs87250438.375; frozen map51176739.25 and set49179692. The existing endpoint verifies every key by scalar reads. Bulk changes require a separately named equivalent-work lane including sorting/preparation, never a replacement claim for existing scalar APIs. No persistent node cache or borrowed state across await/KEEP.
4. Share the prepared second XXH64 lane for paper batch callers. Existing one-key pair hash retains exact arithmetic/output; independent reference vectors cover both APIs. No change to frozen_hash.rs separate pinned word hash.

Deferred: page120 first access in boxed frozen descriptors is real, but changing fixture Option<Box<_>> to inline is application placement. A library-only field reorder cannot remove the requirement to read a separately boxed self. No fixture layout edits in this candidate. Broad generic caching/allocator/SDK changes are out of scope.

Safety obligations: root/domain/live generation/exact owner checks remain at storage access; zero-fetch paths still validate. Slot IDs retain foreign-owner, generation and full header checks. Error preflight precedes effects; provider write failures still abort. Hash bytes, scalar results, visitor/input ordering and stable representation remain exact. Scratch is synchronous and transient.

Native evidence pending. Root owns all canonical Wasm/PIC selection; no IC improvement claimed from source/native traffic alone.

Implemented/frozen: shared helper4a8942ac, library/tests4f5ddae9, separate sorted-kind9 glue8bb6598d. Worktree is clean. No retained layouts changed.

Native qualification:304 package tests/doctests passed, one existing ignore; six new integration tests cover arbitrary-order/duplicate/missing bulk results,1000-byte multi-level keys, poisoned unread tails, Slot u64::MAX stale suffixes, foreign-provider rejection and partial read-failure output. Core fixture1 model test passed with every operation/owner-release check retained. Full locked offline metadata, scoped rustfmt and git diff checks passed. Native lock released; no Wasm/PIC build/run.

Read traffic proven by tests: arbitrary-order8192-key lookup plus duplicates/misses is bounded by33 leaves times height2 (plus the allowed terminal proof), rather than scalar per-key directory+leaf fetches. This is native byte/call structure, not an IC instruction/page saving. New HashMap membership reads2048B foru64/u64 instead of a full4096B bucket; sorted scans fromslot0 withlimit3 read2072B, and a trailing2-value leaf reads2064B. Each is one covering source-node read, never header then payload.

NewAPI scope: FrozenSortedMap::get_many is the only new collection API. It internally sorts an index permutation, retains original output positions and decodes every requested stored value. Kind9 actor request/output stay the same, but its before/after comparison is equivalent business work through different collection APIs; input/output preparation and sorting are charged. HashMap::contains_key is not exercised by current core map.get rows, so no IC claim for that prefix narrowing is inherited from other functions.
