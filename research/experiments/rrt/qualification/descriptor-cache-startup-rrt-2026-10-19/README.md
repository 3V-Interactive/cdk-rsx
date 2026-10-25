# Descriptor-cache startup cleanup: canonical RRT qualification

SDK source `c12487e6` retains the 64-entry write descriptor cache during normal
operation and releases constructor/migration admissions after successful actor
initialization/open. It changes no saved representation, ownership accounting,
per-scope disposal/reclamation, or normal cache admission/invalidation policy.

| Matched metric | Phase4 control | Startup cleanup | Change |
| --- | ---: | ---: | ---: |
| Short whole-entry instructions | 109,746,636,650 | 96,179,595,885 | -12.36215% |
| Short ordinary cycle charges | 243,800,592,020 | 215,969,716,240 | -11.41543% |
| Full whole-entry instructions | 1,196,059,712,206 | 1,057,439,403,512 | -11.58975% |
| Full ordinary cycle charges | 2,627,581,502,115 | 2,337,879,813,725 | -11.02541% |
| Full ordinary simulated rounds | 217 | 209 | -8 |
| Full ordinary physical calls | 4610 | 3727 | -883 |

Both short artifacts complete exactly 1,920 workflows, 59,400 visits, 18,000
deliveries, 2,760 blocks and 36,000 wire items. Both full artifacts complete
exactly ten times that work. All four runs have zero traps, rejected admissions,
failed executions/calls, pending work, transport queues and scheduler permits.
The observer reply/reject counts close against receive/turn entries and the
timer scope; cleanup entries are zero. Fresh canonical DID is byte-identical
to phase4. The qualified JS harness, pinned PIC16 and observer sources are
unchanged. No saved controls were rebuilt.

This candidate also inherits `a7502038`, the result-retention correctness fix:
eviction occurs before inserting/waking a new result. Its 4,096-result bound
exceeds the full workload's 2,400 total workflows per canister, so capacity
eviction is not exercised, but operation order differs. The archived RRT diff
is explicit; these are combined-candidate results, not attribution to the cache
alone. All 297 SDK crate inputs are exact `c12487e6`; the 556-input before/after
source guards match. Source identities and patches are in the packet.

The [populated SDK screen](../../performance/write-descriptor-cache-sdk-app-screen-2026-10-19/startup-cleanup/README.md)
preserves all 2,568 calls, 96 aggregate rows, outputs/state and memory capacities.
It removes the material 80k/240k heap costs of the uncleared cache. It still
has small per-case costs (worst under 0.14%, including +549/+1,050 instructions),
so the earlier literal-zero nonregression failure remains accurate. The later
decision accepts these residuals for RRT qualification in exchange for the
measured runtime gain; this packet does not claim zero SDK regression.

The unchanged [17-case actual IC lifecycle gate](../../../../ver1/research/experiments/descriptor-cache-startup-ic/README.md)
passes on exact `c12487e6` SDK/tool/config bytes (`66d32280`): warm/collision
admissions, root/schema authority, late trap rollback without reopen, two KEEP
upgrades, rejected saved contract, stale identity and bounded reclaim.
Its 319-input guard is unchanged; three fresh canonical variants total 71.705s
build time and the IC execution takes 5.911s. The native cleanup gate has three
passing focused tests; its compilation and test scope are recorded in the SDK
screen packet.

The [reviewed parallel canonical driver](../../../../ver1/research/experiments/build-parallel/README.md)
uses fresh native `root::candid()` plus normal raw-Wasm compilation, transform,
Candid checking and six-file canonical publication. Actual heavy build wall
time is 368.672s: native 269.952s and
Wasm 367.950s overlap on two exclusive warm targets.
This is an observed parallel build, not a matched sequential-heavy speed claim.
Targets were released after workers exited. Runtime measurements use immutable
prepared artifacts only. The full ordinary/observer runs use independent PIC
instances; host wall time is not an isolated throughput measurement.

[receipt.json](receipt.json) indexes the hash-verified [packet](packet.tar.gz),
including canonical/observer artifacts, raw candidate runs, source guards,
Cargo freshness provenance, build/stage timings, source patches and replay
scripts. It references existing phase4 controls by path and SHA rather than
duplicating them. `screen-descriptor-startup-fourcans-v1.py` is the exact driver
used for the short pair and full ordinary run; `-v2.py` adds the full-observer
mode and is its exact executed source. The latest replay version corrects a
derived observer-cycle label; raw results and every value are unchanged.
Ordinary cycle charges, simulated rounds and complete-entry
instructions have different scopes and are never mixed or subtracted.
