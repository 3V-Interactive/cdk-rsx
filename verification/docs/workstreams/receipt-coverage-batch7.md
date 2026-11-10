# Older-runner receipt coverage

N1 closes the original-receipt gap identified in the
[assurance research](../../../research/verification/experiments/2026-11-05-next-batch/assurance.md).
The eight runners are `physical`, `platform_providers`, `stable_capacity`,
`stable_bytes`, `platform_targets`, `buddy_induction`, `buddy_partition` and
`global_bins`. They reuse the existing [receipt helper](../../tools/run_receipt.py);
no second registry or optional legacy receipt path is introduced.

Each runner captures clean factory/SDK HEAD and status before authentication,
records the helper in its source closure, seals the original `inputs.json` bytes
and the relative staged inventory captured at sealing, and verifies them after every tool action
before admitting its report. Existing source hashes, installed-tool identities,
obligation/report inventories, diagnostic checks and solver budgets remain in
force. Both models now stage every positive and negative file before sealing one
receipt, so a future phase's source is protected during earlier phases too.
Partition also revalidates the installed Verus distribution after each action.
Target compilation rechecks compiler canonical path, exact version and binary
hash after each compiler action. Native producer record shapes are unchanged.
The receipt rechecks every listed staged file; it does not reject every extra
unlisted output file. The production compiler receipt authenticates its selected
executable and version, rather than its complete driver/sysroot closure. Host
Cargo ancestor configuration and ordinary system loader behavior remain host
assumptions; this is not a hermetic host-execution theorem.

## Qualified source and scope

Implementation was committed before qualification as
`92aa8e3b852b999cc6967d007f78a0f62ee12c43`; SDK remained
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. All runs below used that clean
source pair, the existing installed Kani/Verus distributions and normal budgets.
Counts retain each suite's existing scope; refreshed iteration producers overlap
the separate iteration run and must not be counted as new theorem coverage.

| Runner / actual replay | Positive result | Required negative result |
| --- | --- | --- |
| Physical | 4 native harnesses, 11 covers | Designated byte-order counterexample |
| Platform providers | 8 native harnesses, 28 covers | Designated non-strict-growth counterexample |
| Stable capacity: direct | 2 native harnesses, 7 covers | Designated failed-growth counterexample |
| Stable capacity: adapter | 2 native harnesses, 4 covers | Designated physical-rollback counterexample |
| Stable bytes | 6 native harnesses, 14 covers | Designated neighbor-change counterexample, required cover |
| Buddy induction | 5 native harnesses, 17 covers | Designated coalescence counterexample, required cover |
| Buddy partition | Refreshed native pair; 17 model obligations | Only designated reserved-alias assertion fails; 17 model obligations stay closed |
| Global bins | Native bins 6/20 covers and live-count 3/8 covers; 23 model obligations | All three native controls and both model controls rejected as designated; 23 model obligations stay closed |
| Platform targets: wasm32 | Target source and const assertions compile | Compilation only; no target execution or formal target theorem |

Representative run identifiers are
`20261105T185029Z-physical-9b9dcc88`,
`20261105T185349Z-buddy-partition-55eb9c64` and
`20261105T185557Z-global-bins-6ebb7d23`. Their original ignored receipts contain
the complete source/staged and producer/report inventories. The two Verus models
remain separate mathematical models; these replays do not prove whole-method
physical allocator refinement or import the native results into a shared kernel.
Experimental Kani function-contract suites remain unqualified.

The direct `platform_targets` wasm64 attempt failed with **E0463: missing `core`**;
no wasm64 pass is claimed. The existing private wasm64 build-std cache is not an
installed sysroot for this raw-rustc runner. Nothing was installed or added to its
API. The older, separately documented [target-config qualification](targets-config.md)
is not relabeled as a new wasm64 result.

## Regression checks

The new [pipeline tests](../../../tests/verification/test_receipt_coverage.py) exercise all eight
runners, including both direct and adapter paths. They stage real sources and
feed complete source-derived synthetic reports; installed-tool authentication
and execution are mocked, so these are host-admission tests, not solver replays.
They accept valid pipelines and reject original metadata replacement,
identical-byte receipt/staged symlinks, factory/SDK HEAD or dirty-status drift,
future negative-model file replacement, and compiler-byte mutation after the
first compilation. Entry cleanliness is checked before any tool authentication.

Test-only follow-up `7b519d341d48e666acc1dd459041b4386e84d505` corrects a
synthetic negative exit status and avoids rediscovering an imported fixture class.
The initial fixture incorrectly returned success for a negative native report;
the existing validator correctly refused it. All eight runner files and every
proof/tool input are byte-identical between the qualified implementation and
this follow-up. The follow-up is not a relabeling of earlier receipt identities.

At that clean follow-up source, the focused seven tests pass in 76.184 seconds;
the complete verification-tool suite passes **443 tests in 503.004 seconds**.
An additional existing `target_configs.py targets` replay at this source passes
native64/wasm32 compilation under default and `page-profile`, all seven malformed
configuration controls, and the executed native header witness. Its run is
`20261105T190156Z-targets-compiled-094e2532`; it neither executes wasm32 nor
compiles wasm64, and is separate from N1's platform-target receipt replay.

```sh
python3 verification/tools/physical.py
python3 verification/tools/platform_providers.py
for suite in direct direct-negative adapter adapter-negative; do
  python3 verification/tools/stable_capacity.py "$suite"
done
python3 verification/tools/stable_bytes.py
python3 verification/tools/buddy_induction.py
python3 verification/tools/buddy_partition.py
python3 verification/tools/global_bins.py
python3 verification/tools/platform_targets.py --rustc /path/to/existing/pinned/rustc --target wasm32-unknown-unknown
python3 verification/tools/target_configs.py targets --rustc /path/to/existing/pinned/rustc
python3 -B tests/verification/run.py discover -p 'test_*.py'
```

Use prepared private tool homes and the existing pinned compiler; these commands
do not authorize setup or installation. The compiler used above was
`rustc 1.101.0-nightly (7df81381d 2026-10-14)`.

This work strengthens host admission, not verifier soundness, the Kani memory
model, cross-verifier correspondence, or arbitrary concurrent-process security.
No proof algorithm, SDK implementation, tool pin, assertion manifest, budget or
runtime performance changed. Generated reports, binaries and logs stay ignored;
only authored source and this concise note are committed. The qualification
note is a documentation-only follow-up to the two source commits above.
