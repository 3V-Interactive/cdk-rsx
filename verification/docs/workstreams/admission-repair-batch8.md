# Manifest and exact-negative admission repair — batch 8

This narrow review follow-up starts from factory
`b7a223f3cf7f9e1cb6b0d03e1f72a733d84f2402`; SDK remains
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It changes three verification
runners and their focused tests, without changing product code, proof sources,
manifest selectors, theorem inventories, solver/tool pins or budgets. The runtime
fix counter remains **2**.

## Admission changes

[Stable authority](../../tools/stable_authority.py) and
[Minima generations](../../tools/minima_generations.py) retain the actual
manifest bytes they parse, then compare their SHA256 with the manifest digest in
the captured source inventory before tool authentication or launch. This follows
the existing [Store binding](../../tools/store_bindings.py) pattern. A
selector-only manifest change between parsing and capture is therefore refused.
This closes a freeze-discipline admission gap; it does not show a false historical
theorem under the required frozen-source discipline.

The stable early-return negative and
[target-width negative](../../tools/target_configs.py) now require the sole
reported failure to match the designated source `Obligation`: file, line, column,
category and normalized assertion description. The independently pinned complete
source fixes the assertion expression. Existing generic validation still requires
the exact harness set, all source-declared checks and covers, one designated
failure, correct exit status, admitted diagnostics and tool versions. No shared
Kani API or default consumer changes. The stable duplicate-view control retains
its distinct check of the actual SDK assertion in staged `main.rs` at its computed
line and column 9; it is not replaced with an authored-marker check.

[The new regression tests](../../../tests/verification/test_admission_repair.py) exercise both
manifest races without launching or authenticating a tool. For each affected
negative, they accept the complete designated result and refuse an authored
assertion reported successful plus a copied-marker failure at another file,
line or column. They also retain missing/unsatisfied-cover and additional-failure
refusals. These synthetic report controls test admission, not the implementation.
The source review did not identify an incorrectly admitted historical negative.

## Frozen actual qualification

All fresh proof launches use clean factory
`cef74504878fb83d879a69d9f10f220b001fa033` and SDK16 above. Code and tests
were committed before qualification; this later note does not relabel that source.
Each actual runner accepts its source, staging, immutable receipt and corrected
installed-tool checks before reporting the result. The normal 90-second harness
caps, declared unwind bounds and all emitted safety/unwinding checks remain.

| Positive component | Harnesses | Authored assertions / reached covers | Ignored output ID |
| --- | ---: | ---: | --- |
| Target-width | 3 | 7 / 8 | `20261106T014734Z-targets-target-width-95c49280` |
| Stable lease handoff | 3 | 20 / 4 | `stable-authority-20261106T014713Z-leases-15370be8` |
| Actual Minima validation | 1 | 5 / 2 | `minima-generations-20261106T014714Z-validation-8eccaa1f` |
| Selected owner transitions | 2 | 9 / 3 | `minima-generations-20261106T014724Z-owners-a8e00933` |
| Selected slot transitions | 3 | 17 / 5 | `minima-generations-20261106T014741Z-slots-6f0e793c` |

That is **12 positive harnesses, 58 authored assertions and 22 required covers**.
Authored counts do not replace the generated safety properties. Each of the
eight negative harnesses below reaches its required cover, reports exactly one
failure at its designated source location and retains the other required checks.
The new authored bindings specifically accept stable `negative.rs:12:5` and
platform `target_width_negative.rs:7:5`. The preserved duplicate-SDK binding accepts
only the corresponding staged `main.rs:274:9` in this run.

| Exact negative | Ignored output ID |
| --- | --- |
| Target-width | `20261106T014746Z-targets-target-width-negative-b3bef552` |
| Stable early return | `stable-authority-20261106T014731Z-early-negative-4cef6f35` |
| Actual duplicate lease | `stable-authority-20261106T014739Z-duplicate-negative-38d669b5` |
| Stale owner | `minima-generations-20261106T014800Z-owner-stale-9984a744` |
| Exhausted owner | `minima-generations-20261106T014809Z-owner-wrap-ce4010da` |
| Stale slot | `minima-generations-20261106T014818Z-slot-stale-570a49f0` |
| Exhausted slot | `minima-generations-20261106T014828Z-slot-wrap-f8fa6e4c` |
| Neighboring slot | `minima-generations-20261106T014837Z-neighbor-60b56193` |

Canonical source admission also refuses both correctly resealed changed-body
controls: `stable-authority-20261106T014744Z-body-control-293c5a14` and
`minima-generations-20261106T014845Z-body-control-f2a53d3d`. These are host
source-binding refusals, not solver proofs.

All **79 tests** in the six-module focused suite pass in 16.034 seconds at the
frozen source. A preliminary expanded run before the commit correctly stopped at
existing clean-checkout guards; it is not a qualified test pass.

The consumed corrected Kani release remains version 0.68.0, native64,
release inventory
`5ae74a894efc286e99c098139f0fb354851e3e393e4f18874961aa35f2e5ec9f`;
corrected ordinary CBMC remains
`19577c12fe9b233a2288519b42b780b2974fd03566e9fd27a1dd98043ca69f85`.
No Kani setup/update command was used. Sourcing the production environment before
the target proof CLI inadvertently populated an ignored worktree-local SDK Rustup
cache; that compiler was not consumed by these proof-only actions. The Kani runner
selects its separately authenticated existing proof compiler and private Rustup
home. Shared installed tools were unchanged. A post-run audit of all 13 actual reports
and both body-control receipts confirms matching original source/staged digests
and factory/SDK identities. All actual reports identify proof Rust
`1.100.0-nightly (8925ea358 2026-08-20)` and the same corrected tool inventory.
Recorded Minima command/environment vectors and the frozen target/stable runner
vectors select the existing Kani launcher and private proof Rustup home; none
consumes the accidental production cache. This audit is not a fresh proof run.

## Scope and reproduction

These results preserve the component boundaries in the
[stable-authority note](stable-authority-batch8.md),
[Minima generation note](minima-generations-batch8.md) and
[target runner note](runner-alignment-batch8.md). In particular: stable authority
supplies a bounded move-only byte owner and valid metadata; generation mutation
clients supply exclusive metadata/page permissions and selected source bodies;
target-width combines native64 actual code with an explicit u32 scalar model.
Compiler/std semantics, supplied authority and verifier/solver correctness remain
trusted. This is not complete claim/growth/zeroing, physical-world ownership,
whole-engine correctness or Wasm/IC refinement. Historical native/PocketIC/Verus
and earlier proof results retain their own original source identities; no such
unaffected phase is newly replayed or requalified here. No runtime performance
or Wasm-size claim follows from a host admission change.

```sh
python3 -B tests/verification/run.py \
  test_admission_repair test_stable_authority test_minima_generations \
  test_target_configs test_kani test_runner_alignment
python3 verification/tools/target_configs.py proofs
for suite in leases early-negative duplicate-negative body-control; do
  python3 verification/tools/stable_authority.py "$suite" || break
done
for suite in validation owners slots owner-stale owner-wrap slot-stale slot-wrap neighbor body-control; do
  python3 verification/tools/minima_generations.py "$suite" || break
done
```

Use the existing integration-owner-provisioned immutable proof tools and private
caches. Set `RUSTUP_AUTO_INSTALL=0` before sourcing a production environment;
these proof-only commands do not need a production compiler. Final generated
outputs remain ignored for integration review; only authored code, tests and
this note are committed. All run-owned processes exited and runner locks were
released; no server or external application was started or changed.
