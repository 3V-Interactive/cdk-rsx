# Physical providers and target geometry

This continuation starts from factory `ae1719f7` and checks SDK
`ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209`. The SDK change from the original
`757bf506bb84c6487d6b367d56bb7f7bed96aea3` only clarifies the unsafe growth
contract and adds a regression test. No runtime algorithm changes here.

## Checked connection

The platform runner selects the complete, unchanged production
`WasmBacking` implementation, `memory_bytes` and `ensure_memory` bodies. It
compiles the actual `profile.rs`, `memory/page_pool.rs`, memory error module and
page-profile dependency. It also selects the unchanged native `VecBacking` and
`VecBounds` implementations. Selected bodies are inserted without rewriting;
small surrounding modules supply explicit profile constants and proof accessors.
All source inputs and staged files are hashed before and after verification.

Kani executes native 64-bit Rust. Separate contexts use the actual Wasm32 and
Wasm64 profile methods, rather than duplicated address-limit literals in the
wrappers. This checks source arithmetic under both profiles; it is not a claim
that Kani proved the Wasm32 or Wasm64 target implementation or ABI. The Wasm32
context additionally checks that admitted byte endpoints fit `u32`.

Under the primitive assumptions below and an existing physical memory between
the control-page base and the selected address limit, the wrapper proofs check:

- `memory_bytes` and provider `pages` are exact physical-count projections.
- `ensure_memory` accepts a request exactly when it fits the address limit and
  either needs no growth or its growth succeeds. Success reaches exactly the
  maximum of the old page count and the rounded-up requested page count.
- `WasmBacking::grow_to` succeeds exactly for an in-profile request that is
  already satisfied or whose growth succeeds. Success gives
  `max(old, requested)` provider pages; failure preserves the old count.
- Rejected capacity/overflow and already-satisfied requests make no grow call.
  A needed, admitted request makes exactly one call with the exact delta.
- Real profile methods agree with the saved anchor/provider constants and
  shared table capacity. Both profile variants are reachable.
- `VecBounds` returns its stored pointer/count and always rejects growth without
  changing either. Its unreachable mutation method is not called or proved.
- The empty `VecBacking` zero-request and arithmetic-overflow branches preserve
  its count and pointer. Allocating/resizing branches are outside this result.

Every positive harness has reachable cover cases. A separate negative control
must fail only the deliberately false assertion that successful growth always
increases the count: an already-satisfied request is a counterexample.

## Primitive and physical boundary

The small primitive model represents only `memory.size` and `memory.grow` page
counts, returned old counts/failure sentinel and call arguments. It assumes
exclusive, non-reentrant memory authority. Success adds exactly the requested
delta; failure returns the all-ones sentinel and preserves the count.

These are assumptions about the execution environment, grounded in the
[WebAssembly instruction semantics](https://webassembly.github.io/spec/core/exec/instructions.html#exec-memory-grow):
growth can fail even below its declared maximum. The
[memory-instance growth definition](https://webassembly.github.io/spec/core/exec/modules.html#grow-mem)
appends zero bytes and preserves existing bytes on success. Byte preservation,
zero initialization, offset stability and the compiler/runtime implementation
of those primitives remain a trust boundary; this count model does not prove
them. No PocketIC run or deployed IC binary was measured by this workstream.

The existing Creusot `PhysicalState` requires an already-live, aligned, pinned
control-page permission. This result does not construct that permission from
Wasm offsets, establish Rust pointer provenance, prove `WasmBacking::zero`, or
connect the full `RuntimePages` raw-pointer adapter to that resource. Resource
provisioning from an empty image and native `Vec<u8>` relocation are also open.
In particular, `Vec<u8>` guarantees byte alignment, while the existing physical
resource describes aligned `u64` words; importing that resource for a native
image requires a checked byte/word representation and permission transport.

The native growing branch uses `try_reserve_exact` and `resize`. Code review
matches the strengthened count contract: reserve failure preserves length and
contents, and successful resize reaches the exact requested byte length with
zero initialization. This review is not a formal proof of those standard-library
operations, their allocation behavior or relocation. No extra trusted Vec
contract was added to disguise that gap.

## Reproduction and qualification

The [harness](../../proofs/platform/kani/README.md) runs with
`python3 verification/tools/platform_providers.py`. The runner uses the
existing pinned isolated Kani environment for every tool process and never
installs tools. Strict result validation rejects missing harnesses, unsatisfied
covers, unsupported checks and unexpected failures. Generated logs/results stay
under ignored `verification/tmp/`.

Tool pin: Kani 0.68.0, CBMC 6.11.0, Rust
`1.100.0-nightly (8925ea358 2026-08-20)`, native
`x86_64-unknown-linux-gnu`. Qualified result: seven positive harnesses pass,
including all 26 mandatory covers, and the negative harness fails only its
designated assertion. The first unconstrained library-unwinding attempt for the
nonallocating Vec paths exceeded its 180-second budget. Setting an unwind bound
of two checks those paths, including unwinding assertions, without stubbing or
assuming a Vec operation's result. The allocating paths remain excluded.

After sourcing `tools/env.sh` with private build/temp directories, run
`python3 verification/tools/platform_targets.py`. The actual provider bodies
also compile against real `core::arch::wasm32` intrinsics, the actual target cfg,
and pinned production Rust
`1.101.0-nightly (7df81381d 2026-10-14)`. Target const assertions check the actual
32-bit width, compiled profile, arena limit and pool capacity. This checks
target compilation, not formal target semantics, generated Wasm execution,
pointer validity or instruction costs. A formal Wasm32/64 refinement remains
open; no Wasm64 target compilation is claimed because the existing production
sysroot has no installed Wasm64 standard library. This work installs none.

All 89 verification-tool unit tests pass. Documentation links and
the research index pass. No runtime performance claim is made or needed for
these verification-only files; production executable bodies remain unchanged.

During investigation, a help command was accidentally invoked outside the
isolated Kani environment and triggered first-time setup in default locations.
Its setup log and filesystem birth times identified the new default Kani
directory, nightly-2026-08-21 toolchain and update hash. A process-reference
audit found them unused; only those proven-new files and the empty new `.kani`
parent were removed. Shared settings, ambiguous caches, SDK tools and existing
isolated installations were retained. The runner always uses the isolated
environment, including for diagnostics.

The integration continuation also directly checks actual `Run::address` and
`Run::bytes` against wider literal arithmetic for every extent with
`start <= MAX_PAGES` and `count <= MAX_PAGES - start`. Two covers reach the full
capacity and its empty final endpoint. This adds no pointer-validity or target
claim. The fresh merged platform run now passes **eight positive harnesses and
28 mandatory covers**, plus the same single designated negative. All 92 merged
verification-tool unit tests pass. The pinned production compiler also passes
all ten actual platform page-pool tests when the whole crate is compiled and
that test module selected; the other 32 crate tests were not selected.

At SDK `409a7176`, the eight positive harnesses and their 28 covers were rerun,
with the single designated negative accepted only for its intended assertion.
Real wasm32 compilation also passed again. The later
[native-image repair](native-image.md) separately passes all 44 platform unit
tests; the earlier ten-test filter above is not their final qualification.
