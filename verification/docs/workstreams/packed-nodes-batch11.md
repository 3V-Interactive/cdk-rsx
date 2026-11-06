# Production packed-node movement, batch 11

B11-D starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualified producer:
`f229ce0670f2aea1202f574fbea50c44d93eaf55`, unchanged SDK. Root independently
readmitted every original artifact before this notes-only closure. No SDK/runtime
source changes or performance claims are made.

## Checked source and limits

The [runner](../../tools/packed_nodes.py) extracts the actual packed-node bodies
and geometry from [Hylix Map](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections/src/hylix/map.rs).
It specializes the static methods to the actual u8/u8 codec widths and 16-byte
Block, replacing only K::SIZE, V::SIZE and Block::SIZE by those checked source
constants. The source capacity/degree/node expressions execute unchanged after
that substitution: capacity 31, degree 16, allocation 582 and temporary branch 600.
EncodedNode remains the exact source struct with an ordinary Vec<u8>. The
static-only Native context contains no Map instance and proves no Map layout.

Original selected methods are isolated erasure targets. Checked shadows retain
every executable statement and branch, rename calls only to the corresponding
checked geometry/movement helper, and add erased logical frame steps. A checked slice-extraction lemma derives
pointwise whole-vector facts from the standard slice-copy equality; no new
trusted Map helper is introduced. Compiler-evaluated constant annotations
expose the unchanged capacity/degree/node expressions to the proof clients;
they retain the compiler trust boundary. Strict erasure checks the shadows against that explicit specialization. It is not a
general generic-codec or Wasm refinement theorem.

The contract checks children/size/key/value geometry, open, close, truncate,
entry/child copies and merge. Quantified relations cover every valid row,
child byte and unchanged header byte, with count through 31 and transient 32
where the operation permits it. Input lengths describe the exact initialized
encoded prefix; allocation spare bytes are not decoded. New open-entry/right-
child gaps remain unspecified until filled. Removed/truncated source positions
cease to be interpreted. The relation preserves source positions, not arbitrary
nested-resource ownership or valid tree structure.

The explicit [standard-library laws](../../proofs/packed-nodes/creusot/stdlib.rs)
cover byte Vec resize/truncate, byte memmove copy_within and u16 little-endian
bytes. The required generic parameters are restricted by a private marker whose
sole u8 implementation is independently guarded and included in the full-file
pin `bbb1062c71e04bbc8cc238cf5d574f1050dffaabd68d46efa75187b16ac9965f`.
They are pinned TCB, together with the pinned Creusot standard model for slices,
Vecs, allocation and Rust/compiler semantics. No production Map method is
assumed. There is no reserved-capacity premise in the deductive contract, but
stdlib/allocator/reallocation correctness is not proved by importing its laws.

Constructive owning clients build initialized leaf/branch images, call the
checked operations, observe exact row/child bytes and keep a neighbor live.
The merge client constructs real left/right/parent branch buffers and checks
all three keys/values, all sixteen bytes of each of four child IDs, reserved
header bytes and immutable neighbors. They use no supplied node constructor, forgotten owner or fake finalizer. Header
geometry is asserted against the actual compiled constants. Arbitrary child
bytes in the generic law need not encode admitted live IDs; valid/injective IDs,
key ordering and the initial tree interpretation remain consumer obligations.

Full overflow split allocation/write publication, general B-tree histories,
other codec widths, nested retain/retire, physical storage/allocator ownership,
engine/Store completion and IC/Wasm behavior remain outside this component.
Local byte conservation does not establish those ownership guarantees.

## Admission and execution

Canonical staging binds complete original source, specialization, specifications
and controls. The independent printed-theory inventory covers every generated
file and every imported/main goal before proving. Four false owning-client
claims must fail at exactly their designated goal. A changed shadow must fail
strict erasure; a resealed original-body mutation must fail source reconstruction.
No successful report determines the expected population.

Runs bind clean factory/SDK identities, full source/staged files, immutable tools,
a fixed environment-key set, canonical commands and actual child exits. Shared
checkpoint seals cover original artifacts. Independent audit reconstructs stage
and environment, checks exact exits, reprints goals from a temporary copy of the
original Coma and validates the original reports. Audit copies are removed.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/packed_nodes.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_packed_nodes
python3 verification/tools/packed_nodes.py audit --output ORIGINAL_OUTPUT --seal-sha256 ORIGINAL_SEAL
```

The pinned 5-second/depth 6 solver budgets remain unchanged. One producer owns
this checkout's private mutable cache/target. Generated source, solver output,
receipts and binaries stay ignored for independent review and cleanup.

## Reviewed qualification

The original all driver exited 0. Positive translation/proof exits are 0/0;
all fourteen files, 81 independently printed goals and 81 leaves close. Each
semantic control has the same complete 14-file/81-goal inventory and exactly one
designated open leaf; all other goals close. Erasure is rejected by the exact
checked opening method, and the resealed original destination change is refused
by canonical source reconstruction before any tool execution.

All output names below have prefix packed-nodes- beneath the worker's original
ignored verification/tmp. This table preserves provenance without requiring
permanent generated-output retention.

| Component | Original output suffix | Shared checkpoint SHA-256 |
| --- | --- | --- |
| Positive | `20261106T224405Z-positive-352cc93b` | `92061af1e1e9fa4af3585248d7a9411eb60e8170881e045e5ec85b1a6afa2242` |
| Row control | `20261106T224429Z-row-negative-94fb3b2d` | `c7abba922fe43eb7628a9518011b574516aaf8182d00c7dbb181e67586dd69ab` |
| Value control | `20261106T224533Z-value-negative-3734e6b9` | `c25cced437a16b7571cc8d7fb7f68ca75d551809f60460e0687f25c47209f864` |
| Child control | `20261106T224637Z-child-negative-b4cff02e` | `54e49cecb44a4f63bc98ea8f1b9c32dbe78f8249e17423cd6d59db92c25156b1` |
| Merge control | `20261106T224738Z-merge-negative-bb099517` | `eaac147152d4033cb6aeeb006d473ef0a94365b5b134d0d22b19171e6ccff4fe` |
| Erasure control | `20261106T224843Z-erasure-587f6387` | `a3dfdc86262a44597ec884ad1ec7ebc90517c6ef7a9dbd5ef34941b0de8ca5ae` |
| Source control | `20261106T224844Z-source-body-f6fee910` | `b487d4bcdba77f2d8b7a908022648d7ebf2e0f5fae0ac55d75cf7c360c7baa6e` |

The original cohort map is
`packed-nodes-20261106T224845Z-cohort-dbc23ce5/cohort.json`, SHA-256
`d473d090767232e98efc7ea4203a956ac4df43b9b40d579c5e2b28ca34041505`.
Worker and root independently reconsumed all seven outputs, including exact
source/specialization, private-byte law pin, stage, commands/environment/tools,
actual exits and fresh raw-Coma goal populations. Both rechecked complete
checkpoints afterward. The initial root login-shell PATH differed and was
correctly rejected; successful review used login:false with the recorded
environment. That gate remains unchanged.

Twelve focused admission tests and three Git hygiene tests pass. Documentation,
research-index and whitespace checks pass at closure. No compiler, solver or
installed-IC run accompanies this Markdown-only update. Jobs have ended and
the component lease is free; original ignored outputs remain for root cleanup.

Preparatory strict-erasure byte-sequence pilots used the same ordinary solver
budgets. A checked slice-extraction lemma closed the merge quantifier handoff;
no assumed Map or slice-transfer lemma was added. At 1dcd4e74 the owning fixture
needed an explicit std::vec macro path; 9bd38908 fixed it. True geometry checks
required the existing constant(eval) mechanism. The broader-law attempt at
`309fd67f` was intentionally stopped (outer 130) before final qualification;
the std contracts were narrowed to the sole byte type and constructive merge
was added before the f229ce06 cohort. These are verification-authoring repairs.

## Preparatory Kani boundary

The initial exact-source Kani route used real Vecs and an arbitrary 600-byte
image. At `c1d9eda0`, copy-entry over all valid source/target counts passed in
32.3 seconds, but that worker observation was not a complete reviewed cohort.
At `a5358e1b`, opening exhausted 90 seconds in symbolic Vec resize. Reserving 600
bytes and using the checked operation-specific unwind bound 20 made symbolic
execution fast at `b83aa867`, but proof search still capped. This reserved caller
excludes the normal loaded full-branch 582-to-600 reallocation path. Count 31 with
symbolic leaf at `dc15b9e7`, then the full branch at `b4ca092c`, also capped.
The other six positive Kani suites at `b4ca092c` capped; none is qualified here.

Root independently readmitted the three exact Kani semantic controls and the
resealed body control at clean `b4ca092c` before tracked integration. Those
prove designated false claims are rejected; they do not qualify capped positives.
Their original output names and shared checkpoint SHA-256 identities are:

| Control | Ignored output suffix | Seal SHA-256 |
| --- | --- | --- |
| Row | `20261106T220821Z-open-negative-bc985088` | `09960da853885d583b1a01d488f74e57362f7de1a40c225c048edd744af9bb2e` |
| Value | `20261106T220845Z-value-negative-76525205` | `6ae72bb41b94dbf888c9a1750a2b06317a899a5909663fc66a78a34f6290d7f3` |
| Child | `20261106T220904Z-child-negative-662eb508` | `cee51dd405d226bcda4718e5e01bfc3f5abacaf7a41d0e6064472f709d005418` |
| Body | `20261106T221315Z-body-control-527381a6` | `139ac4c0135290b1dc01d29db7c79bd960edee9032c2f5dc439d0cc6d15aedfb` |

Each suffix has prefix packed-nodes- beneath the original worker's ignored
verification/tmp. Those active SAT experiments were superseded by deductive
source proofs; their reproducible authored source remains in Git at b4ca092c.
No compatibility reader or unused positive caller is retained. Early 41269016
staging lacked the unused policy macro projection and used the wrong run-consumer
API; 6374f1a7 repaired the harness. No runtime defect was involved. The confirmed
runtime-fix counter remains 2.
