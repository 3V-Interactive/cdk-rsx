# Thirteenth verification batch: remaining runtime joins

Authorized on 7 November 2026 from factory
`55819fcee8d77fe517dd467609c28f9182ad9b1a`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The
[risk research](../research/experiments/2026-11-07-after-batch12-risk-priorities/README.md)
defines the missing guarantees. Assignments below are work targets, not results.
The runtime-fix counter starts at **2**.

| Lane | Target and first new source contract |
| --- | --- |
| A | Populated module ownership: ChildMap take_first/clear partition, followed by a populated conversion/recursive-retirement join where tractable. |
| B | Packed deletion: actual generic branch-left rotation, merge/root-collapse miss and conservation of row/child ownership. |
| C | Minima physical mapping: actual cross-page HylixMemory byte translation, then mixed bulk issuance and physical partition. |
| D | Consuming migration: actual recursive target build, exact distribution/stream consumption and protection of unread source blocks. |
| E | Dirty owning Store: actual public record/cache-miss/guard and finish/provider contract, using a new compositional dispatch cut. |
| F | Hylix cache: actual shared dirty positions, victim detach/refill failure/retry and surviving payload relation. |
| G | Nyxus ownership: populated slab lists and actual slot/span ownership; derive final-page authority rather than assume a counter census. |
| H | Hylix allocator: release_slab coalescing, bins/tail and descriptor/token retirement under one extent/resource invariant. |
| I | Ashroot stable rows: actual Hylix adapter input/snapshot/displaced-owner lifetimes, refusal and fatal post-approval boundary. |
| J | Ashroot schema integrity: exact traversal produces rebuilt indexes/deferred FK checks; separate complete reverse-index dispatch and deletion frontier cut. |

Run A–D first, at most four active workers plus integration; start remaining
lanes as slots become free. Each lane gets its own factory worktree, SDK clone,
private mutable Rustup/Cargo/target/config/cache and fresh ignored output. Share
only authenticated immutable tools read-only. No nested agents, downloads,
implicit tool installation or borrowed mutable caches. Check each worktree's
actual top level immediately after creation. Integration provisions tools.

Read root/verification/workspace instructions, the architecture guide and each
lane's existing scope before authoring. Preserve exact production bodies where
possible, reconstruct staging, and check erasure/specialization. Every result
must retain source identities, complete obligations, actual exits, reachable
valid cases, explicit lower laws and a designated semantic negative plus source
control. Ordinary unit tests and source hashes do not prove runtime semantics.
Keep conditional, bounded, native and installed scopes visibly separate.

Do not repeat capped whole-object SAT callers with larger bounds or timeouts.
Qualify a smaller source-preserving invariant/library/dispatch bridge instead.
Unsupported frontend operations remain open; do not remove safety checks or
assume the operation being established. IDs and counters do not manufacture
physical ownership. Preserve exterior resources/bytes and ordinary Err effects.

All migrations remain one synchronous upgrade with DTS. Ordinary returned Store
errors may finish writes; consuming-conversion, retirement-invariant and provider
publication failures must reach the fatal boundary. Native caught unwinds are
not rollback. IC rollback is an explicit execution assumption. No journals,
continuation messages, denial modes or compatibility machinery.

Workers first report confirmed runtime issues privately to integration, with a
minimal engineering pointer. Integration coordinates product changes, source
review and appropriate native/installed plus matched instruction/work/latency/
memory qualification. Do not refactor runtime merely to satisfy the verifier.
User-facing runtime findings use only the counter. No push/deployment is needed.

Freeze clean authored source before qualification. Retain original ignored
reports/receipts until integration independently consumes them. Commit only
authored proof source, fixtures, locks, runners and concise scope notes under
verification (standalone application fixtures remain under tests). Integration
reviews contracts and original artifacts before merging, runs relevant combined
checks, preserves historical producer identities, then removes unused worktrees,
branches and generated output after checking root/SDK state, jobs and leases.

## Integration status

The following original cohorts were independently reviewed before merge. Their
qualifications retain the original producer identities; integration checks are
reported separately. These results do not establish whole-runtime correctness.

| Lane | Reviewed producer and merge | New checked scope | Remaining frontier |
| --- | --- | --- | --- |
| A | Producer `395a1be4468498492729ed39e4764e32571f00fb`; merge `ff97e54c4` | [ChildMap prefix removal](workstreams/store-childmap-batch13.md): arbitrary finite exclusive scalar projection, 60 goals, exact prefix/directory/pending/exterior effects; separate three-case public owning-key native cohort | Actual BTreeMap/RefCell/Context, physical ownership, populated conversion/recursive retirement and complete provider join |
| B | Producer `d513d77506546c52c997bccf447f4a3560831946`; merge `4dda0b48b` | [Packed opening/closing](workstreams/tree-deletion-batch13.md): seven actual native64 phase callers, 46 assertions and one reached cover under two concrete source layouts; separate finite strengthen/merge/collapse native cohort | Arbitrary layout/count/position, decoded owners, actual Arena and complete deletion composition |
| C | Producer `87cc0b663aec7625c78ca99536ab8791b3035cf9`; merge `fb1e508d1` | [Minima byte mapping](workstreams/minima-mapping-batch13.md): exact guard bridge plus complete projected read/write loops, 48 goals and exterior byte frames over arbitrary injective maps; separate three-case full-SDK native cohort | Actual mutable wrappers, physical map issuance/authority, fallible-provider and allocation/retirement refinement |
| E | Producer `cd9139e662f3f02f39e30b633f3c8bd7217847e1`; merge `943be4b7c` | [Dirty Store guards](workstreams/store-dirty-batch13.md): real miss/decode/native guard/dirty publication and flush/refusal joins, 21 assertions/three covers; separate three-case full public Store/Arena native cohort | Provider-entry seam, retained Context/heterogeneous finish, physical allocator/codec and general histories |
| F | Producer `5f1f6226e0129e71997740b6eee48d0b99b8b146`; merge `4fcb90e11` | [Cache eviction/refill joins](workstreams/working-set-load-batch13.md): selected actual eviction through failed refill, retry and finish, 25 assertions/two covers; separate fresh production-geometry native cohort | Outer State/FIFO producer, std HashMap/Pool, production geometry and arbitrary physical histories |

Semantic negatives and all declared source/erasure controls were admitted
only with their designated outcome. Integration replayed the 40 focused runner
tests and added enforcement of every authored tree-transport file pin; the
original B cohort already bound those contents through complete source receipts.
The integration cache negative now uses initial bytes coherent with its declared
dirty ranges; its original scope/result remains historical and the changed
control will receive fresh qualification in the main checkout. No generated
evidence is tracked and no product implementation changed. D continues its
builder proofs; G/H/I run in separate worktrees; J remains queued. Reviewed
A/B/C/F worktrees, branches and generated evidence were removed after
root/SDK/job/lease checks.
