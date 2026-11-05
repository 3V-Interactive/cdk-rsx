# Tool and target options for the next verification batch

Research date: 5 November 2026. Local baseline factory
`87b7233794da334e03f8fa0b714a9b3cd902efa6`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This is primary-source research
and compatibility planning. No alternative tool was installed, compiled or
qualified, and no new production theorem or performance measurement is claimed.

## Decision

Continue the existing pinned Creusot/Kani/Verus work for contracts they can
actually establish. The highest-value next work connects owned resources and
actual callers. An additional verifier is useful only if a small actual-source
pilot removes a named trust gap. Changing tool names does not connect models,
compilers, target widths or IC host semantics automatically.

Keep the known Kani mixed-owner LINK discrepancy quarantined. A candidate's
first useful target is that exact small pointer operation or a byte-owner split,
not replacing the allocator or rewriting product code for a verifier.

## Primary-source findings

| Candidate | Verified research finding | Fit and proposed experiment |
| --- | --- | --- |
| RefinedRust | The original project generates Rocq/Coq-checked proofs for safe and unsafe Rust. Its October 2026 paper extends support to traits, closures and iterators and reports work on the ACE memory subsystem/page allocator. | Strong candidate for a small raw-pointer ownership pilot. First test a concrete SDK `link_slab` instantiation or disjoint byte-owner split; compiler fork, const-generic layouts, library support and source correspondence remain unqualified. |
| VeriFast for Rust | Its reference supports modular unsafe-Rust verification, using callee specifications and loop invariants. It exposes options that omit unwinding, arithmetic overflow or full reference-aliasing treatment. | Candidate for the same byte/typed owner pilot. Inventory every semantic option and reject an apparently successful run obtained by omitting a required behavior. Do not infer target/compiler correctness from source verification. |
| Foundational VeriFast experiment | The January 2026 paper describes Rocq proof-script generation. Its initial semantics had an acknowledged local-lifetime issue and unsupported loops, structs, generics and unwinding. | Useful research into checked certificates; that paper is not evidence that our allocator can be certified, nor a statement of the latest ordinary VeriFast capabilities. Require a separately checked supported-fragment and semantics audit before trying the experiment. |
| Aeneas | The current project README still targets a subset of safe Rust; unsafe/concurrent support is ongoing. It documents restrictions on nested-loop control and mutable references in generic instantiations. | Candidate for later pure mapping, codec or planner algorithms after an actual-source compatibility probe. It is not presently an established replacement for our raw-pointer ownership foundation. |
| WasmCert / Iris-Wasm | The project README describes a Wasm 2.0 formalization and an Iris program-logic branch. Its binary parser is explicitly experimental/unverified. | A separate target-refinement research branch, beginning with one emitted load/store/growth wrapper. Memory64, every emitted extension, the parser and IC imports must be matched individually; no full canister theorem follows from core Wasm semantics. |

Sources, consulted 5 November 2026:

- [RefinedRust project](https://plv.mpi-sws.org/refinedrust/) and
  [2026 OOPSLA paper abstract](https://2026.splashcon.org/details/oopsla-2026/110/Bringing-Foundational-Verification-to-Real-World-Rust-Code).
- [VeriFast Rust reference](https://verifast.github.io/verifast/rust-reference/intro.html).
- [Foundational VeriFast, January 2026, sections 4–5](https://arxiv.org/html/2601.13727v1).
- [Aeneas supported subset and limitations](https://github.com/AeneasVerif/aeneas#targeted-subset-and-current-limitations).
- [WasmCert README, program logic and parser limits](https://github.com/WasmCert/WasmCert-Coq/blob/master/README.md).

These pages describe their stated source/research capabilities, not installed
binary qualification. In particular, the 2026 RefinedRust result should not be
confused with the older paper's unsupported-feature list; the early VeriFast
certificate experiment should not be confused with ordinary VeriFast.

## One bounded alternative-verifier pilot

This is an inference from the sources and our current gap, not a completed
experiment. Choose one candidate, one concrete pointer operation and one native
configuration. Preserve product code, and declare the complete input syntax,
compiler versions, layout and unsafe preconditions before attempting proofs.

Required result:

1. A checked relation to the actual SDK body and types, through direct
   verification or reviewed exact-body staging. A translated mathematical list
   algorithm is not a source proof of `link_slab`.
2. Owned, disjoint initialized header/heap resources with explicit allocation,
   alignment, lifetimes and valid representation premises. Metadata ownership
   must not silently imply ownership of payload bytes.
3. The correct effect and frame properties, plus independent wrong-head,
   aliased-owner, invalid-range and stale-owner rejection controls. Include the
   existing typed/typed, byte/typed and byte/byte distinctions.
4. A list of every trusted primitive, frontend translation assumption and
   excluded language feature. A source checker must reject body drift.
5. No ignored unwind/overflow/aliasing behavior used to produce a broad claim.
   A rejected unsupported feature is an honest pilot result, not a reason to
   change runtime layout or insert runtime ownership bookkeeping.

Stop if compatibility requires replacing a high-level allocator algorithm,
assuming its desired contract, or trusting an unchecked translation. Preserve a
concise compatibility failure and return to the existing producer/consumer work.
A successful small pilot still does not export a cross-tool theorem until its
contract/model/target bridge is qualified.

## Target refinement is a separate project

A native Rust result, a successful Wasm build and a PocketIC example establish
different facts. A first useful target milestone is one exact compiled wrapper
whose load/store/grow behavior is related to a chosen Wasm semantics. It must
also model the particular IC import and memory profile. A Wasm 2.0 claim alone
does not establish Memory64 or our complete current canister feature set.

Prove the host/world authority separately: growth observations on a unit
`WasmBacking` receiver depend on changing external state, and stable memory has
one physical domain shared by its engines. The semantics of IC rollback and one
synchronous DTS upgrade are further host assumptions until explicitly linked.
No multi-message migration mechanism follows from this research.

## Cost and tool ownership

All exploratory specifications, annotations and outputs stay outside product
builds. Use one owner per target/cache and an isolated tool environment. A tool
change gets its own immutable pin and complete qualification; browsing current
documentation never upgrades an installed tool. Do not suppress the old Kani
counterexample or relabel its reports after a version change.

Compare verification maintenance cost and the trust gap actually removed, not
only successful goal counts. Runtime refactoring, instruction or Wasm-size
changes need separate matched product qualification and are not authorized by a
research-only compatibility result.
