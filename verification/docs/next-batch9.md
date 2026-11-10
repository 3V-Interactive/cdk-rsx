# Verification batch 9 proposal

Assessment: 6 November 2026, factory
`36cd38189716d40d7d3b6640d75b469ee5e8ad5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Four isolated agent audits and an
integrating assurance review cover the foundation and upper consumers. The
[research packet](../../research/verification/experiments/2026-11-06-after-batch8/README.md)
contains source anchors, contracts, controls, assumptions and feasibility limits.
This is researched work ready for a subsequent implementation batch, not new
formal qualification. Historical results remain in [batch 8](../../research/verification/qualifications/batch8.md).
Its subsequent authorized implementation and actual qualifications are recorded
separately in [batch 9](../../research/verification/qualifications/batch9.md).

## Current status

The latest complete core closes 197 reports/779 goals/3,168 leaves at
`af6f9673`, with 18 controls; the changed owning caller has its separate
`fb091872` qualification. The final query at `8f8924cb` proves 15 new reports/
86 goals/437 leaves against mandatory qualified upstreams. Six-role composition
passes at consumer `1b9d5607`; 664 verification-tool tests pass there. These are
overlapping source scopes, not a sum, coverage percentage or whole allocator
theorem. Twenty core original-derived files/25 goals remain unproved and
excluded; query adds one unproved Clone file/goal. No historical output is
reconsumed or rerun by this research.

| Area | Current useful boundary | Principal remaining gap |
| --- | --- | --- |
| Physical providers | Real fixed native owner, committed claim chain, actual sparse metadata query | Same-image byte callback loans; moving growth and Wasm world origin remain separate |
| Buddy/slab | Supplied-owner order-six/seven buddy span; supplied class-0/15 slab transitions | Same span into a typed slab, owned free cells and issued tickets, complete release |
| Allocation/containers | Fixed selected-direct ordinary/hinted resize; retained-region projections | Full entry/backend and first allocation-backed owning container contract |
| Stable engines | Supplied stable lease, local Hylix dirty identities, Minima generation components | Pooled bytes, clear-before-publication, actual borrow/map/page partition |
| Store/upgrades | Directory/epoch metadata and source-generated admission | Physical binding/loans, emitted ordering, owner-local conversion and tree retirement |
| Ashroot/protocols/runtime | Ashroot admit/charge seed; substantial product tests | Actual index delta, planner traversal, parsing/publication, executor and workflow invariants |

## Ten proposed first contracts

Each row names an intentionally small export. A supplied physical resource is
an explicit precondition, not a completed production provider proof. The
feasibility gate must run before large proof authoring; the fallback retains
its narrower name and scope.

| ID | First contract and downstream value | First acceptance/control and fallback |
| --- | --- | --- |
| B9-1 | **Actual VecMemory sparse byte callbacks.** Connect actual bounds/check_range to metadata and payload of the same owned image; end metadata loans before mutable payload reborrow. Export exact read/write slice origin, rejected-call noninvocation and normal-return frames. | Construct sparse Store/Runtime/free windows from actual saved-image invariants; no growth/reentry. Check reachable rejection/empty cases, mutable callback writes after ordinary Err and full owner rejoin. Wrong origin/frame/invocation and altered-body controls. Concrete closures first; general region trait remains open. |
| B9-2 | **Buddy span into actual slab initialization.** Extend the supplied-page existing-bin ownership result to requested order0/1 and initialize the header on those same 256/512 bytes. | New intermediate split-bitmap/summary facts and final rebin proof are required; the actual code rebins once after splitting. Class0 owns header32+payload224; the old 512-byte slab projection cannot cover it. Class15 retains its 96-byte tail. Write the header before typed references and preserve the exact complement. Wrong-origin controls assert false facts about valid references. Small-order span alone is the named fallback. |
| B9-3 | **Slab-owned free cells and returned tickets.** Move permissions from the slab owner into live tickets and back; first prove prepend onto a nonempty chain, then a selected bump step. | Supply at least three free nodes for pop-two/nonempty-release, with another live loan; reject lost tails, duplicate tickets and neighbor changes. Fixed class-0 owner first. Supplied-span premise remains until B9-2 composes; final release waits for complete span reassembly. |
| B9-4 | **Hylix pooled Buffer ownership.** Prove actual slot acquire/drop, initialized-byte access and disjoint live buffers before map/FIFO reasoning. | Real 512-byte slots/u128 masks; fresh initialization, nonzero reuse, full pool and neighbor loan. False initialization/free-bit/frame controls. Supplied backing is a named fallback if Pool::new exceeds the normal cap; reuse does not promise zero bytes. |
| B9-5 | **Minima clear before same-page publication.** Connect actual 64-KiB clear effects to reused-page publication into Collection and Hylix destinations. | Dirty reuse and already-owned neighbor; all sixteen 4-KiB writes, no early sink exposure and preflight rejection. Ordering needs a trace/body control, not final zeros alone. An exclusive-Authority fallback leaves actual Rc/RefCell borrowing open. |
| B9-6 | **Store physical cell through binding and scoped loans.** Connect one real initialized module cell/directory identity to actual bind and guard construction/drop. | Concrete write/read, competing loan, stale epoch and retirement refusal, with neighbor frames and exact raw/guard-body controls. First gate complete caller translation; separately proved rejection and loan fragments remain unjoined if that gate fails. |
| B9-7 | **Startup admission before typed restoration.** Connect root-generated admission to the canonical emitted lifecycle wrapper, including KEEP guards and publication ordering. | Install/current/predecessor/reject and restore failure. Reject admission bypass or reordered restore/publication in the actual emitted program. Native generated checks plus matched-target executions are an explicit fallback, not a Wasm semantics theorem or merely textual-order proof. |
| B9-8 | **Ashroot exact index replacement.** Prove actual apply removes the old entry and adds the new entry under explicit projection/storage laws, with the equal-key optimization preserved. | Absent/equal/changed keys and unrelated entries; wrong-key/removal controls. Prove the checked equal-key branch excludes both calls, or use an erased call trace; body-mutation rejection is a separate admission control. Backend coherence, uniqueness, batch swaps, custom-index laws and full FK integrity remain separate. |
| B9-9 | **Tripwire nested windows and publication.** Prove actual checked nested arithmetic preserves the original source window, then one concrete SliceSource initialization/publication caller. | Empty/reversed/overflow/out-of-window cases and actual-source origin. Partial-write Err publishes nothing; another initialized returned slice must not be mistaken for the destination. Start with scalar windows if dynamic Source dispatch is unsupported. |
| B9-10 | **Executor method-registry identity.** Prove actual get/remove/reuse rejects stale IDs, preserves unrelated live contexts and retires exhausted generations. | Inline plus one overflow slot with constructed ordinary histories; exhaustion uses a separately admitted well-formed high-generation seed, not billions of replayed steps. Stale removal/live-count/free-list controls. A selected actual transition is the fallback; future polling/callback cleanup is not inherited. |

## Dependency order and worktree split

Use at most four workers alongside integration; no nested workers. Start B9-1,
B9-2, B9-4 and B9-5. These own separate source shadows and state their supplied
physical premises. Agree on the span/resource interface before a B9-3 consumer
imports B9-2; B9-3 may begin independently under the existing supplied span.
As slots free, start B9-3, B9-6, B9-8 and B9-9. B9-7 and B9-10 are independent
small runtime-boundary lanes and can replace a blocked primary. The order is
about dependencies and review capacity, not a rule that every upper-layer proof
waits for a whole allocator theorem.

Source/result assurance belongs to every lane. Freeze one new producer and its
immediate consumer; refresh their complete affected report scopes, imported
goals and controls. The current fixed af6/fb/aeb map intentionally rejects a
changed core or contract. Review a new explicit map after proving the changed
producer; do not weaken pins or assume a broader contract to reuse old results.
Unchanged sources may be freshly qualified at new output IDs with new
independently approved seals. Keep those producer identities distinct from the
consumer and preserve complete external native/control dependencies.

## Reserves and design frontiers

- **Full direct allocation entry and Nyxus grow_zeroed:** first qualify Repeat
  initialization and generic PageSource/closure correspondence. A selected suffix
  is not the full entry. Preserve initialized prefix, exact zero tail, refusal
  and retirement; keep actual Nyxus backend admission separate.
- **First SharedSlice<u8>:** fixed normal-return construction, initialized prefix,
  one clone and final exact release under a real supplied allocation. The common
  counter/resource and aliasing bridge need a first feasibility gate; a successful
  allocator stub cannot establish production constructor ownership.
- **Native relocation/Wasm world:** a quiescent moving Vec must reconstruct new
  permissions; the pinned old-base contract cannot admit it. A single erased
  nonduplicable Wasm world resource needs a VM primitive origin before Pool can
  issue physical Runtime/PageSource tokens. Stable authority is separate.
- **Ashroot planner edge:** consume checked admit/charge in one actual callback
  transition before scan/cursor closure. Preserve sticky refusal, immediate
  Restrict and intermediate nullable/deleted union accounting; final-output
  disjointness follows only after the real filter.
- **Rechain/Reactor/Takt:** accepted-prefix acknowledgement, delivery debt and
  logical/physical call accounting are useful separate source contracts. Exact
  retry bytes, identity, uncertainty and fairness are not consequences of memory
  safety. Complete scheduling/liveness and cryptographic assumptions stay open.
- **Comparison trust reduction:** try strictly erased actual Run equality with
  derive/trait goals inventoried; retain the explicit qualified cross-verifier
  bridge if the installed frontend cannot prove it. No trusted replacement.
- **Collections, Wire/codecs, compression and crypto:** element/drop/topology,
  decoder initialization and arithmetic/cryptographic soundness retain their own
  proof obligations. Differential tests, source-bound arithmetic scripts and
  actual-target measurements keep their distinct meanings.

## Acceptance and product policy

Use installed qualified tools, normal caps, complete source-known obligation
inventories, strict erasure where applicable, real valid callers and independent
per-case logical/body controls. A solver timeout, frontend rejection or model-only
result remains a recorded frontier. Do not repeat unchanged large HashMap or
whole-arena unrolls with larger budgets by default. Do not revive the unqualified
Kani modular-contract path or introduce a general proof framework for these
small exports.

Keep ghost resources/annotations erased, with no runtime owner registry, scans,
extra metadata, journal or representation change for proof convenience. A real
runtime fix requires separate SDK review and relevant native/IC plus matched
instruction, latency, work and memory qualification. User-facing runtime reports
remain counter-only; the confirmed count is **2** and research adds none.

Preserve private module memory, no loan/view/guard across await, IC rollback and
one synchronous DTS upgrade. Qualify that complete upgrade against the actual
deployment budget; do not add continuation migrations or partially migrated
call-denial modes. Keep authored source and notes, remove generated evidence
after review, and clean merged worktrees. Research authorizes no installations,
push, external upgrade or deployment.
