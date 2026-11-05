# Nested-array backend correction and diagnostics

The current ordinary Kani profile uses the reviewed, content-pinned CBMC
correction. A fresh six-client diagnostic agrees with both native compilers:
three true properties succeed, the three independent false properties fail only
their designated assertion, and all six covers are reachable. This diagnostic
exports **no allocator producer ticket or SDK theorem**. It establishes neither
general Rust provenance nor whole-verifier soundness.

## Current correction and admission

The original mixed byte-header/typed-heap LINK discrepancy was reproduced in
defined C. Optimized Rust MIR and GOTO preserved the intended address. The
backend's speculative rewrite instead selected the first inner row with an
unflattened index. This was a backend representation discrepancy, not evidence
of a runtime LINK defect.

The initial `ID_index` guard was insufficient for compound member/array layouts.
The final patch **deletes both speculative constant-plus-variable shortcuts** in
`get_subexpression_at_offset`, retaining the byte-extract fallback. Existing
multiplication/division cases remain unchanged. The source is upstream
[CBMC commit 820ff0f555b43fb78e0cd9332e498461bd14244b](https://github.com/diffblue/cbmc/tree/820ff0f555b43fb78e0cd9332e498461bd14244b),
tag `cbmc-6.11.0`; the affected
[implementation](https://github.com/diffblue/cbmc/blob/820ff0f555b43fb78e0cd9332e498461bd14244b/src/util/pointer_offset_size.cpp#L779)
is pinned by the authored patch and binary closure.

| Current identity | SHA-256 |
| --- | --- |
| `verification/tools/cbmc-nested-offset.patch` | `fe28fc4c0addca30ebd2fd2cbe4080bbdf7fd869cde183e8bbbdc4ad4e80546f` |
| Patched `pointer_offset_size.cpp` | `8e598c9e7601f64c8e4ae18c39b9629f831ffc5288d37dbb7547d371bf849d26` |
| Corrected CBMC, 18,918,056 bytes | `19577c12fe9b233a2288519b42b780b2974fd03566e9fd27a1dd98043ca69f85` |
| Original official Kani archive | `32e2b484d73ede0bbf64a2cf0879c4259422497d8aec4ee67d448de9ae7843d3` |
| Original release inventory | `84dda9f3828e3893cc7d6bbb6ed6d1c5853550aad12fbd6742dea7d53e3eeae1` |
| Corrected release inventory | `5ae74a894efc286e99c098139f0fb354851e3e393e4f18874961aa35f2e5ec9f` |

The integration owner provisioned a separate immutable `kani-fixed-home`.
The old installed home remains untouched. Admission authenticates the official
archive and the complete release inventory, permitting only this exact
`bin/cbmc` replacement. It also binds launcher/native-tool inventories, the
actual single-entry proxy home, executable permissions and source/patch closure;
see [Kani provenance](kani-provenance.md). No path override or fallback profile
is used for ordinary qualification. The final build supports the unchanged
default CaDiCaL selector; the current replay supplies no solver override.

### Final binary build inputs

The retained final-candidate metadata authenticates the actual CMake cache and
compile-command inventory. Their hashes were rechecked before writing this
recipe; this documentation follow-up does not rebuild the binary. The final
build used CMake **4.1.6**, GCC/G++ **15.3.0**, Ninja **1.13.2**, and system
CaDiCaL **3.0.0**, with `WITH_JBMC=OFF`, `WITH_MEMORY_ANALYZER=OFF`,
`sat_impl=system-cadical`, and `CMAKE_BUILD_TYPE=Release`. The generated changed-file
compile command uses CBMC's project-selected `-O2 -std=c++17`; the generic cache's
Release `-O3` default is not the effective optimization for that command.

The build-only Nix output is
`/nix/store/j839i8n62dq09dq12lq04qxn3zym6fkj-verification-cbmc-cadical-build-tools`,
derivation
`/nix/store/6cm3ipijh3q6ryjb86g6yd3difjrzry2-verification-cbmc-cadical-build-tools.drv`.
It combines Flex 2.6.4, Bison 3.8.2, Ninja 1.13.2, zlib 1.3.2 development files,
and CaDiCaL 3.0.0 development/static-library outputs. Its packages use the existing
Creusot flake's locked Nixpkgs revision
`569d578509928497eddc3fdbf94a799027050be4`, NAR hash
`sha256-+nv/MctTR0m3m5D9cFV2aZC0dQSJB5cThnML4dgVYdg=`, from the
[locked Nixpkgs source](https://releases.nixos.org/nixos/26.05/nixos-26.05.4808.569d57850992/nixexprs.tar.xz).
The existing Creusot `flake.lock` hash is
`b48ed3d3d2483a9e1224c7f46bdd8e6266fd5043afa2079bdc8ed4364b763cb9`.
CMake resolves to `/nix/store/q52v1h4w22zxywx62mzs4axv22c2nn5p-cmake-4.1.6/bin/cmake`;
the host `cc`/`c++` resolve into
`/nix/store/0592hadxldzhhd3ppc6nskslzd39fwlz-gcc-wrapper-15.3.0/bin/`.

To reproduce the configuration in a separate integration-owned build directory,
start from the exact upstream commit above, apply the tracked final patch and
verify the patched C++ hash. Use Ninja and the flags above; set
`CMAKE_PREFIX_PATH` to that build-tools output, and
`CMAKE_EXE_LINKER_FLAGS` to `-L<build-tools>/lib -Wl,-rpath,<build-tools>/lib`.
CMake records the CaDiCaL include directory as `<build-tools>/include` and the
library as `<build-tools>/lib/libcadical.a`, resolving to
`/nix/store/c0hn55ksn1zh7pjd33nqja75506wddwx-cadical-3.0.0-lib/lib/libcadical.a`.
Build the `cbmc` target and authenticate the resulting binary before admission;
these instructions alone do not guarantee a byte-identical rebuild. Compiler,
linker, build dependencies and host loader/libraries remain build/execution trust
inputs. This configuration compiles verification tooling only; it changes no SDK
code and establishes no SDK instruction-speed or product Wasm-size result.

## Final candidate controls, before ordinary admission

Factory `69f64b73c583107a421a29bfd6da1dc54fe4d8d5`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, qualified the isolated final
candidate diagnostic at these ignored output IDs:

| Check | Output ID | Result |
| --- | --- | --- |
| Expanded C/native pairs | `cbmc-array-20261105T210833Z-b6d813ab` | All 48 true/false pairs agree |
| Actual Rust/native/candidate matrix | `kani-representation-20261105T211139Z-7711fe0b` | Three true successes, three exact false failures, six reachable covers |

The C matrix uses four unsigned widths, dimensions 3 and 77, typed/byte address
forms, and flat/member/bare-array layouts. Each owns one initialized object and
live pointer targets. Each true postcondition has an independent false
retained-value postcondition, both executed natively. Normal bounds, pointer,
overflow, division and unwinding checks remain enabled. Missing, duplicate,
unreachable or incomplete designated assertions and unrelated failures refuse
the diagnostic. These candidate outputs are not ordinary-profile receipts.

The integration owner's initial ordinary-profile sanity checks at factory
`9f316cb8c12e6b9b5d505e2be1135ba67b8788f1`, SDK `409a7176`, are separate:
`20261105T213020Z-geometry-6aaf09c1` passes 4/4, and
`20261105T213046Z-negative-2cc6375c` rejects exactly its intended negative.
They do not constitute a replay of every existing Kani suite.

## Fresh ordinary-profile representation replay

Frozen runner source: factory
`22c13a42cfa39f9033d6f5ef8f8fa5d72c931654`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
Output: `20261105T214816Z-slab-release-representation-a3105243`.

`slab_release_representation.py --timeout 90` stages the unchanged complete
production prefix and the exact inventoried clients. Kani 0.68.0, rustc
`1.100.0-nightly (8925ea358 2026-08-20)` and corrected CBMC 6.11.0 report:

| Representation | True postcondition | Independent false postcondition | Covers |
| --- | --- | --- | --- |
| Typed header / typed heap | Success | Exact `FALSE_PROPERTY_TYPED_BIN_RETAINED` failure | 2/2 |
| Byte header / typed heap | Success | Exact `FALSE_PROPERTY_MIXED_BIN_RETAINED` failure | 2/2 |
| Byte header / byte heap | Success | Exact `FALSE_PROPERTY_BYTE_BIN_RETAINED` failure | 2/2 |

All emitted semantic and safety checks are consumed; only the three exact
negative assertions fail. Summary: six executed, three successful, three failed;
reported verification duration 12,132 ms within the unchanged per-harness budget.
Historical assertion text containing `UNQUALIFIED` remains in the unchanged
client source; it does not describe the current matrix.

Both native compilers target `x86_64-unknown-linux-gnu`: production rustc
`1.101.0-nightly (7df81381d 2026-10-14)` and the Kani-native compiler above.
Each compiles successfully, executes all three true clients with the exact
positive sentinel, and separately rejects all three false properties with
exit 101 and their expected marker. Each executable is sealed before its first
execution, checked before/after negative executions, checked after the positive
execution and rechecked after both compiler phases. Inputs, compiler bytes,
factory/SDK HEAD and cleanliness, reports, logs and installed tool closure are
rechecked before acceptance. No result is rewritten or substituted.

This is a finite actual-source host representation check. It does not prove
physical page admission, arbitrary allocator histories, all typed/byte mixtures,
Wasm execution or all backend rewrites. The 48-pair C result above belongs to its
earlier source identity; it has not been relabelled as this fresh replay.

## Superseded experiments

The earlier flat-layout matrix had only 16 pairs. Installed CBMC at factory
`87b64c77` disagreed on eight; unmodified upstream at `596a6413` reproduced it.
The initial immediate-index guard passed those 16 and the initial six Rust
clients, but the broader compound-layout controls later refuted that guard.
Those passes remain historical observations and do not qualify the final patch.

| Historical output | Scope |
| --- | --- |
| `cbmc-array-20261105T195257Z-1290fbca` | Original installed 16-pair discrepancy |
| `cbmc-array-20261105T200019Z-34ef7746` | Unmodified upstream 16-pair discrepancy |
| `cbmc-array-20261105T200208Z-a902368b` | Superseded guard, 16 pairs |
| `kani-representation-20261105T201722Z-b9a7bb5e` | Superseded guard, six Rust clients |

All four used SDK `409a7176`. The initial guard binary SHA was
`ca4a219189e69ea08dc52b0921105e659bc963a9abeab7f36319d2d02ec8920b`
(17,303,088 bytes, MiniSat2); unmodified local upstream SHA was
`54b3d520434fad5ebe4e84d698123b77b05f1a756e7d60b911e20d70b0e17237`.
Their explicit MiniSat2 candidate replay is superseded by the final conservative
CaDiCaL build and unchanged ordinary solver selection. Raw evidence stays ignored.

## Reproduction and gate regressions

From a clean checkout with the integration owner's prepared fixed tools:

```sh
python3 verification/tools/slab_release_representation.py --timeout 90
python3 verification/tools/cbmc_array_probe.py
PYTHONPATH=verification/tools python3 -m unittest \
  test_slab_release_representation test_cbmc_array_probe \
  test_kani_representation_triage test_native_witness test_runner_clean
```

All 34 targeted tests pass at the frozen source above. Controls reject the old
swapped mixed pair even with unchanged three/three totals, unrelated failures,
missing assertions/covers and incomplete reports. Native pipeline controls reject
pre-execution symlinks/nonexecutability, byte or symlink substitution after each
phase, and mutation of the first executable during the second compiler phase.
The C probe always requires correct independent true/false pairs; its obsolete
discrepancy expectation and `--expect-fixed` flag are removed. Explicitly hashed
candidate probes remain diagnostic only and must meet the same correct matrix.
No SDK runtime code, instruction benchmark or product Wasm changed here.
