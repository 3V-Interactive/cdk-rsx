# Proof assurance after batch 8

Source audit on 6 November 2026: factory
`36cd38189716d40d7d3b6640d75b469ee5e8ad5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This note records source inspection,
not a new test, compiler, SMT or target execution. The historical batch-8
outputs were reviewed and then deleted under the evidence-cleanup policy.

## Current assurance and its boundary

| Boundary | Established checkpoint | What does not follow |
| --- | --- | --- |
| Original inputs | [Run receipts](../../../../verification/tools/run_receipt.py) retain original metadata, clean checkout identities and regular staged-file hashes around tool consumption | Host/OS, compiler and verifier correctness; protection from an adversarial concurrent host |
| Reports | [Creusot inventory](../../../../verification/tools/creusot_report.py) independently prints complete goal sets, checks all expected reports/imports and isolates original-derived goals; [Kani obligations](../../../../verification/tools/kani_obligations.py) bind assertion/cover identities | A report count is not implementation coverage; a mathematical model still needs source correspondence |
| Trusted declarations | [Complete-item admission](../../../../verification/tools/trusted_items.py) pins attached attributes and bodies in the repaired buddy/slab/resize paths | Proving the trusted body, general Rust parsing or automatically admitting a new syntax form |
| Native/target witnesses | Source, compiler, artifact and execution checks; selected target/Verus paths now use the common receipt | Native witnesses are not formal universal proofs; recording an SDK pin does not connect a separate Verus model to its implementation |
| Composition | [Six-role consumer](../../../../verification/tools/composition_checkpoint.py) reconsumes exact approved sources, raw theories, reports, native/control dependencies and [seals](../../../../verification/tools/checkpoint_seal.py) | A shared proof kernel, host attestation, arbitrary future proof reuse or a whole allocator theorem |
| Tool tests | Historical final suite: 664 passing verification-tool tests at `1b9d5607` | SDK integration, fresh SMT, Wasm correctness or a performance measurement |

The [final integration note](../../../../verification/docs/workstreams/composition-review-batch8.md)
preserves producer `8f8924cb` and consumer `1b9d5607` separately. Reuse required
all 73 captured query inputs, the SDK/tools, complete staged source and all 233
raw query theories to match. It did not accept a successful subset of a failed
proof. The 197-report af6 core, 23-report fb claim and 15 new query reports
overlap; their counts must not be added into a coverage percentage.

## Ready assurance work

### A1. Qualify one new producer and its immediate consumer together

The current composition map deliberately fixes the af6 core, fb override and
aeb buddy source roles. [source_hashes, core_source_match and candidate_delta](../../../../verification/tools/composition_checkpoint.py)
make changed proof/contract bytes fail closed. This is appropriate for its
recorded checkpoint, but a new Pool/VecMemory contract cannot inherit that
qualification merely by translating successfully.

For the next physical handoff, freeze one new actual-source contract and one
owning caller. Run the complete affected report scope and its exact false/body
controls; independently inventory the entire translated context, including
unchanged imports and excluded derives. If the shared producer context changes,
requalify the affected producer scope before accepting its consumer. Use a
reviewed explicit new source/theory map. Do not normalize changed Why3, widen an
allow-list to pass, or make a changed producer an assumption.

Acceptance controls: alter the imported contract, body-only trusted input,
stage configuration, missing producer report, unproved derived helper and
external native/control artifact independently; every case must be refused.
A source-unchanged reference can have a fresh output ID and newly approved seal;
the [import path](../../../../verification/tools/composition_checkpoint.py) already allows that.
Do not reconstruct cleaned receipts or invent approval by hashing new evidence
inside its own consumer.

This is acceptance work attached to a useful new proof, rather than another
standalone architecture or a blanket replay of all historical experiments.
An authored command sheet should identify every producer, control, ordinary
runner, source freeze and owner approval point. One process owns each cache and
output root; keep the outer process exit status through completion. No new
runtime state, persistent evidence store or generic orchestration service is
needed.

### A2. Reduce a narrow comparison trust leaf if the frontend permits

[Equality wrappers](../../../../verification/proofs/page-pool/creusot/equality.rs) and their
[bridge](../../../../verification/tools/equality_bridge.py) explicitly import the actual
compiler-generated comparisons after separate Kani and compiler-body checks.
The imported wrappers are still trust leaves. [Original-derived program
helpers](../../../../verification/tools/creusot_report.py) remain excluded; simply proving a
field oracle does not prove the actual derived call.

A small pilot should target only actual `Run::eq` and its owning caller:
attempt a strictly erased body/derive proof against both fields. Require an
aliased and a distinct-reference valid caller; a count-only difference must
reach a designated false assertion, and a changed executable comparison must
fail erasure or source correspondence. Inventory every emitted derive/trait
goal before selecting reports. Success can remove exactly that imported leaf,
not Owner discriminants, Option dispatch, compiler correctness or raw bytes.

If the installed frontend still cannot connect the actual derive, preserve the
explicit qualified bridge and record the exact diagnostic. Do not trust a
replacement implementation just to remove the word `trusted`. This is a ready
reserve behind ownership work; no tool installation or version change is
required for the initial feasibility test.

## Tool policy for the next batch

Use the installed, pinned Creusot stack for erased source contracts and resource
clients; direct corrected-profile Kani for bounded actual bodies, state steps
and reachable covers. Use Verus only for separately identified mathematical
invariants unless an implementation connection is also checked. The current
[Kani modular-contract experiment](../../../../verification/docs/composition.md) remains
unqualified; a passing stubbed caller cannot supply a new ownership bridge.
Keep [Copy slice-fill](../../../../verification/tools/standard_contracts.py), generic raw
primitives, aliasing and cross-compiler/target semantics explicit. An unsupported
feature or timeout selects a named smaller fallback, not weaker premises or a
larger solver budget by default.

## Peripheral coverage requiring its own contracts

The allocator results do not verify collection algorithms, decoders, compression
or cryptography. [Crypto security notes](../../../../cdk-rsx/ver1/crates/crypto/SECURITY.md) separate
adversarial/differential tests and small mathematical models from real-parameter
cryptographic soundness. The [X25519 field checks](../../../../cdk-rsx/ver1/crates/crypto/vendor/curve25519-dalek/tools/x25519-field/README.md)
include source-parsed polynomial identities and conservative bounds; these are
useful local arithmetic checks, not a compiled constant-time or end-to-end
X25519 theorem. [LZ4 qualification](../../../../cdk-rsx/ver1/crates/compression/README.md) contains
interoperability, bounds review and actual-target tests, not an imported formal
decoder contract. Collection topology/drop, parser publication and decompressor
initialization therefore stay distinct future leaves; they are not silently
covered by a safe allocation precondition.

## IC source assumptions checked during this research

The current [canister interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
distinguishes preserved stable memory from Wasm memory retained only with KEEP;
other Wasm state is recreated. It specifies an atomic upgrade sequence without
interleaved entrypoints and rollback on hook failure. Our inference is to prove
admission, owner-local conversion, index construction, validation and retirement
as one synchronous operation, with IC rollback as an execution assumption.
This source reading does not qualify a PocketIC binary or compiled canister.
The [resource limits](https://docs.internetcomputer.org/references/resource-limits/)
distinguish update and install/upgrade budgets. Qualify the actual deployment's
complete operation budget; do not turn the earlier 40-billion update figure
into an upgrade theorem or introduce continuation migrations.
