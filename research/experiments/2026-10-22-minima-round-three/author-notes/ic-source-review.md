# IC/source opportunities from accepted b20da386

Role: read-only source/performance advisor. Parent owns native/build leases,
Wasm artifacts, all26 actual comparisons and selection. No product edits,
builders, canister calls or nested agents. Prior reports/capsules stay frozen;
the protected user draft is never an input.

The reusable exact baseline is the previous final Main cohort. Its core normal
installed hash is5055592b1e1de7c277df596e19f689de3786fbb7c7ec9a59cd39eeec6562ef6f.
Relevant current Rust bytes match that artifact inventory; paper inputs are
checked against their separate paper manifest. A Git checkpoint alone is not
the exact-artifact provenance. Prior exact bounded profiles and reconciled
ledgers are reused, not freshly measured or generalized to unprofiled requests.

## Ranked opportunities

| Rank | Opportunity | Evidence and potential | Qualification boundary |
| --- | --- | --- | --- |
| 1 | Prove Collection-origin owner liveness from the actual borrow | Current Root::validate_block is79 prepaid static units per scalar read. Raw Block needs owner-table validation; Collection borrow does not, because only its Drop retires its private owner. Helps every collection byte access, especially many-call counters. | Preserve provider-root, range and raw owner checks. Avoid expanding16B capability to24B: previous cohort demonstrated aggregate ABI overhead. Source proof is not an exact predicted endpoint delta. |
| 2 | Frozen within-call grouped lookup | Repeated scalar reads revisit the same4KiB source granule and can acquire80k native stable-region fees; batching can retain one covering read per bucket/leaf. | Explicit bulk API/caller scratch; preserve input outputs and include sorting/preparation. Distant patterns can regress. Do not add a persistent/general Workspace payload cache. |
| 3 | Reuse identical SetSketch exponential terms within one call | Exact Main estimate profile:242266 static instructions,720k heap, zero native-stable fee. EstimateSums::add computes exp(-rank*log_base) for each interior register, including duplicate ranks. | A bounded local rank-to-f64 memo can reuse identical computed terms while adding in original register order. Histogram regrouping changes floating addition. Additional stack/static pages must be measured. No retained/global cache. |
| 4 | Collocate boxed frozen hot descriptors with Data | Main FrozenHashMap retains extra RO region120 first fault at self.len; FixedVec inline descriptor does not. Tables currently uses Option<Nyxus Box> for hash/set/sorted/prefix/Bloom. | An explicitly certifiable inline optional carrier could remove a pointer/page. Enlarging Data may instead move/add pages; preserve None/NotInstalled semantics and actual catalog/KEEP. This is a layout experiment, not guaranteed80k saving. |
| 5 | Single-span key-only / scan-tail reads | Map contains_key needs header+all keys, not value tail. Sorted leaf entered at slot0 needs all keys plus only remaining values. | One prefix read preserves first-read eligibility. An arbitrary first seek leaf must remain whole: keys/header then value in same4KiB can cost80k native stable fee. Existing scan(Some(randomstart)) limits measured opportunity. |
| 6 | Cheap conservative solver sign tests, unchanged bisection | Q/Exa exact estimate profiles have236358/356651 static units. Their score repeatedly evaluates exp_m1 during fixed log-space bisection. | Mathematically bounded signs far from root may skip expensive score loops while preserving original midpoint/branch sequence. Requires finite/floating-margin proof; near-root original evaluation/order remains exact. Changing powf to exp2 or using Newton is not assumed bit-identical. |

## Collection lifetime proof and lean capability design

Current Root::retire_owner is private and called only by Collection::drop.
Collection has no Clone/decoder; retire(self) consumes it. truncate_nodes needs
&mut Collection. A borrow of the actual Collection therefore excludes owner
retirement/reuse and physical Page release throughout a synchronous access.
Public Storage::validate/allocate do not retire owners. Root aliases can allocate
other owners/blocks but cannot retire this one. Its immutable private identity
and admitted directory association remain intact.

A raw Block is deliberately different: Arena::allocate(id) can return a block
that outlives Collection, so a raw borrow must still validate root, domain, live
owner index/full generation and byte range before Memory access. Physical Page
ownership/generation is separately proved by owning capability lifetime; slot
metadata remains checked on release/reuse.

The engine implementer proposes an opaque16B CollectionBlockRef containing
&Collection plus an absolute block-base byte offset, constructed only after a
private directory lookup. This avoids both an extra kind flag/aggregate ABI
and a provider-side Page reload. Provider checks actual root equality and local
block range, then accesses the derived base. The offset must come only from
admitted Page state and obey claim/checked-address invariants. No pointer tags,
forged Rc, unsafe borrowed owners or external Page constructor are needed.

Collection::validate can become exact root comparison for an actual descriptor,
including empty/no-fetch operations. Decoded nonowning IDs and raw allocation
continue to use live-owner validation. All instrumentation wrappers must forward
the new collection path mechanically; they cannot silently fall back through
the old raw validation path. A source/native proof does not establish actual
Wasm scalar-pair lowering, page placement or complete endpoint savings.

## Remaining page origins constrain placement ideas

The common Main core scalar720k heap cost has five access/four dirty events:
regions17/33 originate in SDK panic/method state,15 in SDK stack,16 in Hylix
frame_begin context, and34 in Store directory resolution/Data RefCell borrowing.
These exact source origins are in the prior main-page-origins report. Merely
moving Minima Shared/fixture Provider Rc backing cannot be assumed to eliminate
34, which is already needed by Store/Data. No shared SDK/Store changes are
authorized; previous shared experiments remain rejected by Heavy qualification.

Frozen HashMap/Sorted/Set can touch descriptor page120 in addition. This is
retained owner metadata, not a scratch clearing page. Across layouts, a region
number alone is not an allocation identity. Any hot-descriptor collocation must
be selected from new exact fault origins and complete costs; larger inline
descriptors can move other objects and negate the apparent page saving.

## First-read and caching constraints

The pinned measured binary uses4KiB logical stable granules for first-read
selection and64KiB heap/native-stable charged regions. Every overlapping source
granule must be untouched; destination alignment is not a helper criterion.
First access and first dirty each cost80k in the selected configuration. Direct
reads still pay API/copy and destination-heap work. New physical execution starts
fresh trackers; DTS suspension resumes the same ones, restart begins a new epoch.

A full cold bucket/directory read is intentionally lean. Narrow header plus
payload reads on that same source granule can be worse even with fewer copied
bytes. For contains_key use a single header/key prefix. For sorted scan leaf0
or later leaf, one prefix ending after min(remaining,count) values is safe;
never read a poisoned/stale value tail. Keep arbitrary-seek first leaves whole.

General Workspace node caching has an ownership problem: Collection write_node
takes &self, and custom Storage wrappers may safely alias the underlying provider
through their own interior mutability. A shared Collection borrow is not a proof
that payload bytes cannot change. Frozen index payload is immutable behind its
private descriptor, so explicit frozen within-call grouping has a much stronger
proof. Cache or grouping lifetime must never cross await or a payload write.

## Exact estimator ideas

SetSketch memoization must preserve each original exp input, returned f64 term
and addition order. A small initialized associative cache or <=256-entry bounded
table with validity bits may work without heap allocation. Generic u16 rank
ranges require a bounded policy, not an unbounded table. Joint estimation can
share identical exp terms between its two sufficient-sum streams without
regrouping either stream. Page costs and zero initialization remain real work.

Exa score has mathematical form -r*alpha+sum(n*z/expm1(z)). Positive terms are
at most sum(n); for0<=z<1, z/expm1(z)>=1-z. Q has a related linear coefficient
after mathematical expansion, but its actual near-root loop must not be
rewritten/reassociated. Wide-margin sign classification could skip early score
loops while retaining baseline bisection points. No correctness/performance
claim is made before strict floating/error-bound tests and exact replies.

## Coordination and next review

Early findings were sent directly to root and engine/indexed/paper implementers.
No new source implementation is owned by this reviewer. Next independent review
will pin selected commits, inspect actual native/property/fault proof and then
compare parent-owned exact profiles. Baseline and candidate payload/API counts,
native stable fees, heap charges and complete endpoint instructions remain
separate. All26 family claims require their own matched operations, with new
bulk workloads separately labelled and measured against equivalent scalar work.

## Frozen candidate review

Engine430ece6988d580566ddab2d4efcf749249c45883 passes the independent source
screen. All sixteen commit/worktree/receipt file hashes and saved native
evidence hashes were rechecked. Eleven retained declarations and raw byte
access, owner validation, checked transfer, release and Drop bodies are unchanged
after comments/whitespace normalization. The four private Collection capability
constructors use admitted directory Pages. The whole live descriptor borrow
excludes the sole owner-retirement path and mutable truncation. Exact Root and
local/whole-request bounds remain; raw Blocks retain owner-generation checks.
Saved author-run native totals are322+1+5 passed, zero failures; this reviewer
did not execute native tests. See engine-430ece69-review.json.

Indexed provisional screen found no source correctness concern: sorted batch
requests retain original output positions and independently decoded duplicate
values; lower search bounds are monotone. A key-only hash query and slot-zero
scan tail each use one covering prefix, with no access to poisoned value tails.
Sorted index preflight makes the new difference comparisons nonnegative and
preserves high-water bounds. Bitmap/Prefix no-fetch exits retain Root checking.
The indexed author and engine reviewer own its final commit/native receipt.

Set/Q fa378a1e plus fixture aadaed77 passes the exact logical/input screen.
Per-register key order, scalar hash/rank/log expressions and every intermediate
increase remain unchanged. Set's initial page minimum gives a safe, weaker
cutoff throughout a rising batch. Q preflights every finite positive immutable
weight. The4096-key limit bounds increases to134217728/268435456, within u32.
Array preparation remains inside the measured fixture; count1 stays scalar and
count2..32 uses the bulk API with the same keys/results. The new test FailWrite
needed Collection-capability methods when composed with engine430; root fixed
that isolated integration gap in05150146 before final native qualification.
See set-q-batch-review.json. No numerical estimator approximation was added.

## Bounded old-profile origin refinement

Only three accepted paper profiles were mapped this round: PHOBIC, Set estimate
and Exa estimate, all from installed79602cb7. Each has720000 heap instructions:
regions17,33,15,34 have access+dirty charges, and region16 has one80000 read-only
charge. The first four fault at SDK/Store/TLS/retained-Data operations; these
fault sites do not identify ownership of every byte in their64KiB regions.

Region16 is not first faulted by scratch initialization in these paths.
Set/Exa fault at Collection::validate's Storage vtable-slot load (i64.load with
32-byte offset). PHOBIC faults at its BETA_Q32 high-knot table load. Exact raw operators
were checked, and the8196-byte source BETA table matches active Wasm data at
linear address1091824, entirely inside region16. Exact dynamic vtable/index
addresses are not recorded. Removing one first-fault site need not remove the
charge: a later operation may still touch the same region. The owner-borrow
candidate therefore has a CPU proof, not an automatic80000 page-saving proof.
See baseline-paper-hot-page-origins.json and paper-hot-origin-summary.json.

## RRT source reuse

For combined05150146, saved qualified Cargo root dependency graphs each contain
25 project package roots, with neither Minima crate present. All431 Nyxus and
451 Hylix manifest source records under those roots hash-match candidate Git
bytes; the changed-source intersection is empty, and application Cargo
manifest/lock bytes are unchanged from b20. Flat artifact source inventories
also archive inactive workspace packages, so their unrelated Minima drift is
not misrepresented as dependency drift. Reused installed binary hashes were
checked against their saved manifests. This is a source-only protection proof
backed by the prior actual rebuilt control-byte-equality receipt, not a new
Heavy execution or a new RRT build. See rrt-source-reuse-05150146.json.
