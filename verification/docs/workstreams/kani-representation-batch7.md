# Nested-array lowering investigation

N2 source checkpoint: factory `664ad7da`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. No SDK or installed verifier was
modified. This diagnostic exports **no allocator producer ticket**.

## Result and scope

The previously quarantined mixed byte-header/typed-heap LINK discrepancy is
reproduced independently in defined C. Optimized Rust MIR and GOTO preserve the
intended address. The symbolic write then uses the first inner row with an
unflattened index, while the later read uses the intended outer row. This is a
backend representation discrepancy, not evidence of a runtime LINK defect.

The conservative candidate patch rejects a speculative nested-array offset
rewrite and retains the existing byte-extract fallback. It agrees with native
execution on the C matrix and on all six unchanged actual Rust clients, including
the three independent false postconditions. This is an isolated candidate result,
**not** release qualification, generic Rust provenance, or whole-backend soundness.
Ordinary Kani qualification retains the quarantine until a separately reviewed,
pinned backend installation and its admission gates are qualified.

## Independent source and target checks

`narrow_array_write.c` owns one initialized C object and live pointer targets.
Its matrix has four unsigned index widths, two inner dimensions (3 and 77), and
two equivalent addressing forms. Each of the sixteen variants has a true
postcondition and an independent false retained-value postcondition. Both are
executed natively as well as checked by CBMC with normal bounds, pointer,
overflow, division and unwinding checks enabled. Unrelated failure, missing or
unreachable designated assertions, duplicate properties and incomplete results
refuse the diagnostic.

At factory `87b64c77`, the installed CBMC reproduces the known discrepancy for
eight variants; the eight wider-index variants agree with native execution.
An independently built, unchanged upstream CBMC reproduces exactly the same
matrix at factory `596a6413`. The patched candidate makes all sixteen paired
comparisons agree with native execution at that same factory identity.

Frozen diagnostic output IDs, retained only in ignored temporary storage:

| Check | Output ID | Interpretation |
| --- | --- | --- |
| Installed release C matrix | `cbmc-array-20261105T195257Z-1290fbca` | Known discrepancy reproduced; no theorem |
| Unmodified upstream C matrix | `cbmc-array-20261105T200019Z-34ef7746` | Same discrepancy; independently built binary |
| Patched C matrix | `cbmc-array-20261105T200208Z-a902368b` | All sixteen paired comparisons agree |
| Fresh Rust/native/candidate matrix | `kani-representation-20261105T201722Z-b9a7bb5e` | Three true and three false clients agree; six covers reachable |

The fresh Rust run stages the unchanged complete production prefix and exact
authored clients, checks the installed release's original diagnostic pattern,
and retains MIR/GOTO/C identities. Both production and Kani-native rustc execute
the positive clients and reject all three false postconditions. The candidate
then consumes those same newly compiled GOTO artifacts. It checks every emitted
property, separately interprets Kani's reachability/cover assertions, and requires
the independently inventoried source assertions and covers. Each false client
fails only its designated assertion. All three true clients pass their semantic
and safety assertions. No ordinary Kani result is rewritten or substituted.

## Candidate provenance

The source is upstream [CBMC commit
820ff0f555b43fb78e0cd9332e498461bd14244b](https://github.com/diffblue/cbmc/tree/820ff0f555b43fb78e0cd9332e498461bd14244b),
tag `cbmc-6.11.0`. The relevant implementation is
[`get_subexpression_at_offset`](https://github.com/diffblue/cbmc/blob/820ff0f555b43fb78e0cd9332e498461bd14244b/src/util/pointer_offset_size.cpp#L779).
The authored patch is `verification/tools/cbmc-nested-offset.patch`; both
constant-plus-variable cases fall back when discarding an inner zero index would
lose an enclosing array coordinate. This deliberately narrows an optimization.

The integrating agent built a separate source checkout and private CMake target;
the installed 120-file Kani release tree remained authenticated and unchanged.
The unmodified binary was copied and hashed before applying the patch. Complete
source-file, compiler-command and CMake-cache inventories remain in ignored
build metadata. No copied upstream source or binary is committed.

| Binary | SHA-256 |
| --- | --- |
| Unmodified local upstream build | `54b3d520434fad5ebe4e84d698123b77b05f1a756e7d60b911e20d70b0e17237` |
| Isolated patched candidate | `ca4a219189e69ea08dc52b0921105e659bc963a9abeab7f36319d2d02ec8920b` |

The build uses CMake 4.1.6, GCC 15.3.0 and system MiniSat2 from the existing
pinned Creusot flake's Nixpkgs source. Build-only dependencies were assembled in
a new immutable Nix closure; existing tool installations were not updated.
Reproduction configuration is `WITH_JBMC=OFF`, `WITH_MEMORY_ANALYZER=OFF`,
`sat_impl=system-minisat2`, with the closure's include/library paths. The system
MiniSat header requires `-Wno-error=pedantic`; it does not disable a verifier
check. The actual Rust replay explicitly changes only the SAT solver selector
from the installed release's CaDiCaL to this build's `minisat2`. Standard Kani
checks and the 90-second per-harness budget are preserved. A candidate hash must
be supplied explicitly and is rechecked while consuming results.

## Reproduction

From a clean checkout with the existing isolated installed tools:

```sh
python3 verification/tools/cbmc_array_probe.py
python3 verification/tools/cbmc_array_probe.py \
  --candidate /absolute/path/to/candidate-cbmc \
  --candidate-sha256 <reviewed-sha256> --expect-fixed
python3 verification/tools/kani_representation_triage.py \
  --candidate /absolute/path/to/candidate-cbmc \
  --candidate-sha256 <reviewed-sha256>
PYTHONPATH=verification/tools python3 -m unittest \
  test_cbmc_array_probe test_kani_representation_triage
```

The twelve focused tests pass. Source, original receipt, staged inputs, complete
lowering inventory, candidate binary and installed tool identities are checked
before result consumption. Candidate outputs remain explicitly
`EXPERIMENTAL_UNQUALIFIED`. No performance claim about SDK instructions or
product Wasm follows from this verifier-only change.

A later patch-format cleanup reduces unified-diff context to avoid literal
trailing spaces in blank context lines. Applying it to the pinned pristine source
with zero fuzz reproduces the same patched C++ bytes exactly. The candidate
binary and all qualification source identities above retain their original runs.
