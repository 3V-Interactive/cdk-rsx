# Foundation proof map

Reassessed 4 November 2026 from factory `5e04d6c3` and SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This map separates checked source
contracts, conditional imports, runtime tests and unproved dependencies. A proof
count is not a percentage of CDK correctness.

The current [page authority](page-authority.md) has 148 complete reports for 25
actual methods, strict source correspondence, and explicit native64/physical
assumptions. Local buddy/bin checks and provider arithmetic are additional
qualified islands. The recent [native image bug](workstreams/native-image.md)
shows why a correct consumer does not establish its provider's admission contract.

The 5 November continuation adds a genuine native Vec byte-loan producer and
actual coalescing-step checks, with a separately proved logical partition model.
The [Astra](reviews/astra-foundation-20261104.md) and
[Claude Fable 5.1](reviews/claude-foundation-20261105.md) reviews inspected the
bottom layer independently at maximum effort. Neither review is solver evidence.
Their report-inventory and Kani tool-content findings led to stricter acceptance
gates; resource construction, root-loan composition and exported initialization
remain distinct proof obligations.

Fifth-batch smaller checks now include [actual built-in config admission and a
native64/PocketIC wasm32 header example](workstreams/targets-config.md), plus
[stable I/O bounds, operands and bounded byte windows](workstreams/stable-bytes.md).
The specific high-word acceptance divergence is executed, rather than only
source-derived; general wasm32 saved-format refinement remains open. The
[gate repairs](workstreams/gate-hygiene.md) require diagnostic logs and all local
Verus proof identities. New source-preserving proof work uses separately
qualified [indexed](workstreams/index-frontend.md) and
[permission-place](workstreams/perm-place-frontend.md) erasure fragments.
The [actual coalescing loop](workstreams/allocator-refinement.md) now has checked
control flow and real owning clients. [Global bins](workstreams/global-bins.md)
cover both native heap policies and a separate sequence/history theorem, still
conditional on initial representation and native/model correspondence.

## Dependency order

| Brick | Required guarantee | Current frontier | Downstream consumers |
| --- | --- | --- | --- |
| 0. Execution semantics | Rust/compiler memory semantics, target widths, IC memory/grow/rollback behavior | Explicit trust; native/wasm32/wasm64 config compilation and a specific actual wasm32 header witness do not prove general target refinement | Every later brick |
| 1. Physical bytes and capabilities | Live disjoint ranges, correct observations, byte/word correspondence, zeroing and byte preservation, resource construction/transport | Selected raw bodies checked on native 24-byte objects; actual native page observation and proof-side root/control/payload byte loans checked; typed-word/Wasm admission, growth and payload semantics open | Main/stable providers and typed access |
| 2. Address geometry and page authority | Checked arithmetic, exact runs, nonoverlap, Control protection, validation, reclamation and counts | 25 source-linked Pool methods checked conditionally; search completeness and some whole-function termination open | PageSource adapters and allocation engine |
| 3. Buddy spans and bins | Valid free forest, reserved/live/free partition, exact split/coalesce and local/global membership | Actual coalescing-loop fragment and owning clients checked; both heap policies' bin effects and separate global/partition history models checked; complete acquire/release/resource embedding remains open | Slab span ownership and direct allocations |
| 4. Slab slots | Disjoint live/free/bump slots, valid free chains, live counts, list membership and exact release | Geometry and local lists checked for both policies; ordinary Heap class-zero bump/one-free reuse checked; other slots, release and liveness open | Allocator/GlobalAlloc, owning values |
| 5. Allocation facade | Layout/alignment, zeroed allocation, failure preservation, resize prefix, ownership token consumption | Geometry/pointer feasibility and native tests; full composition open | Runtime heap and Nyxus |
| 6. Stable storage | Exclusive lease, rounded growth, byte-range bounds, allocation ownership, codecs and flush discipline | Full-domain capacity/I/O bounds and scalar operands checked; actual adapter byte effects checked over explicit finite windows; exclusive resource, general byte refinement, arenas/codecs/flush open | Hylix and Minima |
| 7. Owning containers | Element initialization/drop, unique ownership, iterator/borrow lifetime and structural invariants | Runtime/compile tests; no general formal layer | Engine collections and module values |
| 8. Store ownership | One root, private module identity, generation/epoch safety, attachment retirement and scoped access | Compiler/runtime protections; formal refinement open | Application memories and upgrades |
| 9. Admission and upgrades | Signature checked before interpretation; converters preserve ownership and retire old data exactly once | Checked runtime lifecycle rules; application/domain proof open | Restored modules and services |
| 10. Ashroot and protocols | Primary/index/FK correspondence, bounded encoding, exact retry bytes and durable workflow identities | Extensive tests/benchmarks; formal invariants open | Application integrity and orchestration |

```mermaid
flowchart TD
    T[Execution semantics and trusted primitives] --> P[Physical bytes and capabilities]
    P --> A[Main-memory page authority]
    A --> B[Buddy spans and bins]
    B --> S[Slab slots and allocation facade]
    S --> N[Nyxus ownership and collections]
    P --> C[Stable capacity and byte access]
    C --> H[Hylix arena and working set]
    C --> M[Minima stable blocks]
    N --> M
    N --> O[Store module ownership]
    H --> O
    M --> O
    O --> U[Signature admission and synchronous upgrades]
    U --> R[Ashroot integrity and application state]
```

Arrows are required contracts, not completed proofs. Memory and execution
capabilities also constrain every intermediate layer, not only the immediate
child shown. Bounded Wire parsing and executor/task lifecycles are further
branches: they must establish their own arithmetic, resource and scheduling
contracts before protocol/workflow proofs consume them.

Main memory and stable memory are parallel foundations. Hylix/Minima are not
proved by a Nyxus heap theorem. Minima and Hylix sharing stable memory must consume
one physical capability, not two independent assumed allocators. Minima additionally
keeps its allocation authority in Nyxus-owned Vec/Rc data, so it needs both
branches. Upgrade proofs
retain the existing one synchronous upgrade/DTS policy; no continuation protocol
or migration-denial flags are introduced.

## What a downstream proof may consume

A brick exports a versioned contract tied to actual source, target, preconditions,
postconditions and trust leaves. Its consumer proves the preconditions, preserves
exclusive ownership, and uses only the exported guarantees. Source body erasure
or verbatim staging must connect each algorithm to production. A mathematical
model without that connection remains a design model.

Use inductive state transitions for arbitrary histories: establish an initial
invariant, preserve it for every admitted operation, and derive the public result.
A short history is a bounded result. Metadata integrity alone does not grant a
payload permission, prove aliasing/liveness, or justify a stale pointer release.
A local link update alone does not establish global list membership.

Cross-verifier imports remain explicit assumptions until producer/model/target
correspondence is checked. Our current bridge refreshes actual-source Kani
producers and rejects wrong models before each Creusot consumer. This does not
create a shared proof kernel. Each new bridge must add equally explicit gates.

The next handoffs must connect actual adapters, not just matching function names:

| Producer to consumer | Obligation at the handoff |
| --- | --- |
| Pool to runtime `PageSource` | Exactly owned live run, correct address/alignment, pinned payload and exclusive release token; numeric run metadata alone is insufficient |
| Buddy to slabs | Reserved/live/free partition; acquired span belongs to one slab; release consumes the exact live span and preserves neighboring slots |
| Slabs to Nyxus `Allocator` | Requested initialized length, layout, failure behavior, resize prefix and exact deallocation; dirty reused slots must be initialized by the caller |
| Stable capacity to Hylix/Minima | One exclusive physical lease, checked byte access and coherent capacity observations; unchanged cached length on lease failure does not imply unchanged physical memory |
| Engines to Store | Owning edges and generations, exact destruction, loan scope and frame publication/discard; Minima needs retained metadata and stable payload contracts |
| Store to upgrades/Ashroot | Signatures before typed interpretation, private owner identities, migration/drop exactly once, then index/FK and policy invariants |

Concrete next consumer sources include platform `wasm.rs` and `memory/region.rs`,
Nyxus `allocator.rs`, Hylix `arena.rs`/`working_set.rs`, Minima `storage.rs`, Store
`scope.rs`/`backend.rs`, and memory-ABI admission. Counts, checked casts and local
list proofs must not be promoted into those broader ownership guarantees.

## Tool assessment

The installed pins remain the working baseline: Creusot 0.14.0 with reviewed
local frontend patches, Kani 0.68.0 and Verus 0.2026.11.02. No worktree installs
or updates shared tools. Even Kani help/version must use the isolated environment.

Creusot is the preferred source-preserving deductive path for loops/resources;
its [erasure check](https://guide.creusot.rs/erasure.html) compares normalized
bodies, while trusted functions bypass that check. Keep strict mode, wrapper
body audits and bad-body controls. Verus has
[tracked pointer permissions](https://verus-lang.github.io/verus/verusdoc/vstd/raw_ptr/index.html)
and a useful [verified allocator case study](https://github.com/verus-lang/verified-memory-allocator),
but that allocator lacks aligned allocation/realloc and reports poor comparative
performance. It is proof-design research, not a replacement for our engine.

Kani's [function contracts](https://model-checking.github.io/kani/crates/doc/kani/contracts/index.html)
provide experimental composition machinery. Our pinned span and stable examples
emit internal clause-depth argument warnings; their passing results are
[not yet qualified for reuse](composition.md). Direct source assertion checks
remain separate. Current documentation also describes an
unsoundness risk when modifies expressions panic. Its
[loop-contract limitations](https://model-checking.github.io/kani/reference/experimental/loop-contracts.html)
include unchecked side effects in specifications, alias/modifies inference gaps
and decreases-clause bugs. New experiments must qualify the exact pinned feature
and specification fragment before relying on it; passing an unchecked stubbed
consumer is insufficient. Full-domain fixed-word checks remain useful, while
repeating the previous arena-history timeouts is not a new result.

The tool watchlist has several distinct uses, rather than one replacement:

- [RefinedRust](https://plv.mpi-sws.org/refinedrust/) targets safe and unsafe Rust
  through a Rust model and proofs checked by Rocq/Coq. Its
  [2026 follow-up](https://2026.splashcon.org/details/oopsla-2026/110/Bringing-Foundational-Verification-to-Real-World-Rust-Code)
  adds traits, closures and iterators and reports a real page-allocator case.
  This makes it a candidate for a small physical-provider/ownership pilot;
  compatibility with our custom compiler and actual sources is unqualified.
- [VeriFast's Rust reference](https://verifast.github.io/verifast/rust-reference/intro.html)
  offers separation-logic contracts for unsafe Rust. Any pilot must explicitly
  account for overflow, unwind and aliasing options before claiming soundness
  for our execution model.
- [Aeneas](https://github.com/AeneasVerif/aeneas) currently emphasizes a safe
  Rust subset. It is a candidate for later pure collection/codec algorithms;
  unsafe support is under development, so it does not close our raw-pointer gap.
- Wasm semantic frameworks could address target refinement. First establish a
  minimal real compiled load/store/growth case and its connection to the
  [IC system API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory).
  A Rust native theorem or IC source reading alone does not verify that binary.

These are source-research findings, not new installed or qualified verifiers.
Every alternative needs a small actual-source compatibility/refinement trial
before any claimed coverage. Current web documentation does not qualify features
of our installed pins.
Compiler or verifier updates do not silently qualify the custom production
compiler, wasm32/wasm64 layout or IC binary.

## Priority after these checkpoints

1. Construct and transport an actual provider capability: exposed control bytes,
   independently observed physical size, representation, exclusive payload ranges
   and growth frames. The full-control-page word permission currently includes
   Store roots: it must be split/refined to compose with a live root loan. The
   native byte pilot does not instantiate the original typed-word `PhysicalState`.
   A trusted Wasm admission function alone would add an assumption, not close this
   proof; require explicit single authority and checked caller/transport premises.
2. Export the Store initialization handoff from actual `claim`: exact zero requests
   and freshly grown zero bytes, followed by an initialized-payload guarantee that
   the allocation adapter can consume. Local range precondition checks and a
   metadata frame do not establish that exported theorem. Keep any clean-state
   bookkeeping ghost-only and distinguish it from proving the physical memset.
3. Establish the complete buddy initial invariant and preserve it across acquire
   and release, including reserved/live/free coverage and global bin membership.
   Connect the checked source-step footprints to the logical partition model,
   live counter and whole control flow. The model's finite-history induction does
   not establish that every real allocator call satisfies its transition relation.
4. Compose owned spans into general slab free chains and slot transitions, then
   the allocation facade's zeroing, resize-prefix and failure guarantees. Existing
   local list/bitmap/byte checks can supply only their narrow stated premises.
5. Prove retained-region admission and owning-container initialization, mutation,
   iterator loans and destruction against Nyxus's allocator contract. A safe
   container API does not independently verify its unsafe allocator implementation.
6. Build the parallel stable branch from byte access into Hylix's arena/working-set
   coherence and Minima's physical mapping/generation authority, joining the Nyxus
   metadata obligations where needed.
7. Lift those contracts into Store privacy, attachment/drop and frame lifetimes;
   then signature-before-interpretation and synchronous upgrades; then Ashroot
   index/FK integrity. Wire parsing and executor/task lifecycles have their own
   consumers and must not inherit an unrelated allocator theorem.

This is a dependency order, not a requirement to leave every pure upper-layer
lemma idle. Independent arithmetic/codecs can be checked in parallel, provided
their ownership and execution assumptions remain unresolved premises until their
actual producers are qualified.

## Recommended follow-up split

After the [fourth batch](parallel.md#fourth-batch-integration), the lowest useful
independent producers for four isolated worktrees are:

1. **Usable physical resource:** refine the checked native byte split into
   aligned typed-word permissions while preserving a live root loan. Establish
   a single real authority and explicit transport premises before any Wasm
   constructor claim. Treat relocation and empty provisioning separately.
2. **Store initialization handoff:** export exact zero-request events and fresh
   growth cleanliness from actual `claim`, then connect the allocation adapter
   to initialized payloads. Keep ghost state and actual byte-zero semantics
   distinct; do not silently turn a new trusted predicate into a physical proof.
3. **Whole buddy refinement:** connect packed free words, live-span identities
   and counters to the checked partition model; prove actual acquire/release
   footprints and global bin membership. Reuse local source checks without
   assuming the complete algorithm or repeating timed-out arena unrolls.
4. **Stable byte ownership:** connect checked capacity and lease arithmetic to
   exact read/write bounds, actual import operands and byte frames, with one
   physical stable-memory owner shared by Hylix/Minima.

Each workstream first inventories its source and proposes a minimal contract.
Qualified checkpoints include source linkage, complete reports, reachable cases,
designated negatives, concise notes and reproducible runners. No raw reports,
binaries, archives or copied SDK trees are committed. The integration owner
reviews producer/consumer compatibility and runs the combined checks before
cleanup. Confirmed runtime bugs are repaired with appropriate native/IC and
performance qualification; proofs do not justify performance-changing rewrites.
