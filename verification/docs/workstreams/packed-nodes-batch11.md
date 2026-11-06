# Production packed-node movement, batch 11

B11-D starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The candidate below is a
qualification plan until its actual frozen producer and reviewed results are
recorded. No SDK/runtime source changes or performance claims are made.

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
trusted Map helper is introduced. Strict
erasure checks the shadows against that explicit specialization. It is not a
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
cover Vec resize/truncate, memmove copy_within and u16 little-endian bytes. They
are pinned TCB, together with the pinned Creusot standard model for slices,
Vecs, allocation and Rust/compiler semantics. No production Map method is
assumed. There is no reserved-capacity premise in the deductive contract, but
stdlib/allocator/reallocation correctness is not proved by importing its laws.

Constructive owning clients build initialized leaf/branch images, call the
checked operations, observe exact row/child bytes and keep a neighbor live.
They use no supplied node constructor, forgotten owner or fake finalizer. Header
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
file and every imported/main goal before proving. Three false owning-client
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
