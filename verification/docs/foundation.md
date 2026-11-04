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

## Dependency order

| Brick | Required guarantee | Current frontier | Downstream consumers |
| --- | --- | --- | --- |
| 0. Execution semantics | Rust/compiler memory semantics, target widths, IC memory/grow/rollback behavior | Explicit trust; real wasm32 compilation is not a target proof | Every later brick |
| 1. Physical bytes and capabilities | Live disjoint ranges, correct observations, byte/word correspondence, zeroing and byte preservation, resource construction/transport | Raw primitives trusted; aligned native word permission; empty provisioning, relocation and payload semantics open | Main/stable providers and typed access |
| 2. Address geometry and page authority | Checked arithmetic, exact runs, nonoverlap, Control protection, validation, reclamation and counts | 25 source-linked Pool methods checked conditionally; search completeness and some whole-function termination open | PageSource adapters and allocation engine |
| 3. Buddy spans and bins | Valid free forest, reserved/live/free partition, exact split/coalesce and local/global membership | Bitmap primitives and local bin effects checked; complete span transitions open | Slab span ownership and direct allocations |
| 4. Slab slots | Disjoint live/free/bump slots, valid free chains, live counts, list membership and exact release | Layout geometry checked; complete slot transitions and liveness open | Allocator/GlobalAlloc, owning values |
| 5. Allocation facade | Layout/alignment, zeroed allocation, failure preservation, resize prefix, ownership token consumption | Geometry/pointer feasibility and native tests; full composition open | Runtime heap and Nyxus |
| 6. Stable storage | Exclusive lease, rounded growth, byte-range bounds, allocation ownership, codecs and flush discipline | Native tests and implementations; source proofs mostly open | Hylix and Minima |
| 7. Owning containers | Element initialization/drop, unique ownership, iterator/borrow lifetime and structural invariants | Runtime/compile tests; no general formal layer | Engine collections and module values |
| 8. Store ownership | One root, private module identity, generation/epoch safety, attachment retirement and scoped access | Compiler/runtime protections; formal refinement open | Application memories and upgrades |
| 9. Admission and upgrades | Signature checked before interpretation; converters preserve ownership and retire old data exactly once | Checked runtime lifecycle rules; application/domain proof open | Restored modules and services |
| 10. Ashroot and protocols | Primary/index/FK correspondence, bounded encoding, exact retry bytes and durable workflow identities | Extensive tests/benchmarks; formal invariants open | Application integrity and orchestration |

Main memory and stable memory are parallel foundations. Hylix/Minima are not
proved by a Nyxus heap theorem. Minima and Hylix sharing stable memory must consume
one physical capability, not two independent assumed allocators. Upgrade proofs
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
can support checked composition. Its current documentation also describes an
unsoundness risk when modifies expressions panic. Its
[loop-contract limitations](https://model-checking.github.io/kani/reference/experimental/loop-contracts.html)
include unchecked side effects in specifications, alias/modifies inference gaps
and decreases-clause bugs. New experiments must qualify the exact pinned feature
and specification fragment before relying on it; passing an unchecked stubbed
consumer is insufficient. Full-domain fixed-word checks remain useful, while
repeating the previous arena-history timeouts is not a new result.

Foundational alternatives such as RefinedRust/VeriFast and Wasm semantic
frameworks remain research candidates for pointer/target gaps. They require a
small actual-source compatibility/refinement trial before any claimed coverage.
Compiler or verifier updates do not silently qualify the custom production
compiler, wasm32/wasm64 layout or IC binary.

## Next parallel batch

Four isolated worktrees target the lowest independent open producers:

1. **Physical resource bridge:** byte/word and range frames, legitimate exposed
   control-page construction, payload and empty-provisioning boundaries.
2. **Buddy transitions:** actual split/acquire/coalesce/release metadata, using
   checked local contracts instead of another unconstrained arena trace.
3. **Slab transitions:** actual slot and partial-list effects with precise span
   and liveness obligations; state clearly where buddy/provider contracts remain
   conditional.
4. **Stable capacity:** actual capacity/lease/growth logic and the narrow stable
   adapter boundary, producing contracts useful to Hylix/Minima.

Each workstream first inventories its source and proposes a minimal contract.
Qualified checkpoints include source linkage, complete reports, reachable cases,
designated negatives, concise notes and reproducible runners. No raw reports,
binaries, archives or copied SDK trees are committed. The integration owner
reviews producer/consumer compatibility and runs the combined checks before
cleanup. Confirmed runtime bugs are repaired with appropriate native/IC and
performance qualification; proofs do not justify performance-changing rewrites.
