# Independent Astra repair review — batch 7

5 November 2026. Maximum-effort source review of factory
`a4937377ad3dee668ea7123b5a655429dad2e4c6`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, plus the final N2 runner delta
`22c13a42cfa39f9033d6f5ef8f8fa5d72c931654`. The corresponding updated N2 and
N3/N9 notes were inspected at `4ab006f9` and `60a725a5`. Historical receipts
retain the different source identities listed below.

**Both findings in the [frozen review](astra-batch7.md) are repaired. No further
blocking defect was found in this reviewed delta.** That historical review is
unchanged. This review used source inspection, hashing and read-only consumption
of retained reports; it launched no compiler, prover, runtime test, installation
or benchmark. It does not certify the whole verifier, allocator or durable engine.

The final [CBMC patch](../../../verification/tools/cbmc-nested-offset.patch) deletes both entire
speculative constant-plus-variable shortcuts. It retains the byte-extract
fallback and does not edit the separate multiplication/divmod rules. Its SHA256
is `fe28fc4c0addca30ebd2fd2cbe4080bbdf7fd869cde183e8bbbdc4ad4e80546f`;
the admitted 18,918,056-byte CBMC has SHA256
`19577c12fe9b233a2288519b42b780b2974fd03566e9fd27a1dd98043ca69f85`.
These match upstream source label `820ff0f555b43fb78e0cd9332e498461bd14244b`
plus the reviewed correction, not the superseded immediate-index guard.

The final [admission implementation](../../../verification/tools/kani_install.py) also contains
the single-entry proxy-home and effective owner-execute repairs from the
[separate review](kani-backend-admission-batch7.md). Independent read-only
capture matched the ordinary receipt's complete 120-file release, 85-file native
toolchain and two launchers. Archive authentication, exact single-binary
replacement, canonical selection, patch binding and environment selection were
inspected. Source labels and hashes bind the owner's chosen artifact; they are
not a reproducible-build theorem. Installation-owner immutability, system
libraries, OS, compiler and verifier correctness remain trusted.

The [native executable gate](../../../verification/tools/native_witness.py), lines 54–58, requires
a regular executable and compares its digest. [Buddy execution](../../../verification/tools/buddy_owned.py),
lines 125–137, seals that artifact before execution, checks it afterward and
retains the executable/log digests. The C diagnostic, Minima target runner and
final six-client representation runner have the corresponding before/after
checks. Independent altered-artifact controls were inspected in source.
The Minima ownership staging also checks its original imports and context
bindings before substituting the explicitly scoped Global fixture.

| Scope | Independently inspected retained evidence and resulting boundary |
| --- | --- |
| N2 candidate and ordinary profile | At `69f64b73` / SDK `409a7176`, all **48 C/native true/false pairs** and six Rust candidate reports reconsume with their exact assertions, safety results and covers. Source/staging and retained artifact digests match. At final runner `22c13a42` / SDK `16bbcc1f`, ordinary output `20261105T214816Z-slab-release-representation-a3105243` has three true successes, three exact false failures and six reached covers; both native compiler matrices and full installed tool identity match. The new validator rejects the old swapped mixed pair even with unchanged three/three totals. These diagnostics export no allocator theorem. |
| N5 and N8 artifact repair | Root outputs at `897ea1e0` / SDK `16bbcc1f` retain matching source/staging and executable/log digests for both native buddy compilers' positive/negative executions. Both exact retirement borrow diagnostics also reconsume. The fresh fixed Minima target output matches its native/Wasm artifact hashes and evaluated SDK blobs. This repairs evidence admission; buddy remains native-only, and Minima's earlier matched counters remain historical measurements. |
| N3 callbacks | Fresh `6594b158` / SDK `16bbcc1f` native and Kani outputs in `callback-repair` match historical source/staging, local manifests and the corrected tool closure. Three positive harnesses, both exact negatives, the native witness and all four exact compiler rejection diagnostics reconsume. The [dense source](../../../verification/proofs/provider/kani/native_callbacks_dense.rs), lines 18–28 and 53–85, uses a nonuniform offset oracle and safe internal disjoint splits, ending those loans before whole-buffer reborrow. Scope remains dense native64 byte effects plus the separate finite sparse native fixture. |
| N6 slab model | At `bd79b40c` / SDK `409a7176`, the retained model report closes **34 VCs**; each of five negative reports closes 34 and leaves only its designated assertion erroneous. The five added positive invalidity lemmas use the same canonical mutant constructors as the controls. The live-prefix case correctly rejects the transition while retaining the partition invariant. Source/staging and report hashes match. This conditional history model, all-77 geometry and selected empty/singleton source components remain separate from physical pointer/span ownership. |
| N7 initialized direct resize | At `bfad1d30` / SDK `409a7176`, printed theory inventories and actual reports reconsume as **10 reports / 93 goals / 93 closed leaves**. Prefix and retirement controls each leave exactly one designated leaf open; the body control has its exact erasure diagnostic. The [checked view](../../../verification/proofs/allocator/creusot/resize_success.rs) moves actual noncopy byte permissions, copies before returning/poisoning old storage and preserves initialized destination tail. Complete geometry and fixture callbacks are checked, but Heap bodies are selected direct arms and a resize suffix. Prepared aligned initialized runs and raw-copy/write contracts remain premises; full-entry branch correspondence remains open. Two original trait-refinement goals remain excluded. |
| N9 Hylix | Fresh `6594b158` / SDK `16bbcc1f` native/context/dirty outputs in `callback-repair` match source/staging and tool identity; five positive harnesses and all four exact negatives reconsume under their local manifest. These are context-sequencing and local scalar/dirty-range results. Resident-map coherence, physical Arena/Store publication and arbitrary callback ownership remain outside them. The earlier removed worker outputs are not relabelled as independently rechecked. |
| N10 admission client | At `6b34b875` / SDK `16bbcc1f`, the owning-client scope reconsumes as **3 reports / 32 goals / 32 closed leaves**. The two semantic controls each leave exactly their designated leaf open; the body control has its exact erasure diagnostic. Actual key equality/order must be pure, deterministic, total and faithful to the deep model; RowId correspondence and standard-library laws remain trusted. The 22 derived files / 40 goals remain unproved and excluded. The [owning caller](../../../verification/proofs/ashroot/creusot/client.rs) constructs real empty collections and composes two admissions. It proves conditional success and agreement on normal returns, without assuming reservation succeeds or proving arbitrary planner closure. |

N3/N9 receipt bindings were checked against their frozen Git blobs, not against
relocated current files. N2's candidate C/Rust artifacts remain distinct from its
ordinary-profile replay. Native witnesses, source components and overlapping
producer/control populations are not added together as independent coverage.
N1/N4 retain the scopes in the original review; no fresh full-core SMT result is
claimed here. None of these results supplies general physical-world admission,
allocation success, termination or complete engine integrity.

No product source changed in this review, and it adds no runtime correction or
performance result. The integration owner's runtime correction count remains
two. Final review-tree checks preserved the factory/SDK identities above; this
note was the only authored addition. Generated evidence remains untracked.
The documentation checker passed 1,632 local links in 256 Markdown files;
research indexes were current.
