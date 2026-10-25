# Static-root qualification result

The closed typed-root prototype now builds as actual wasm64 and passes the
limited IC lifecycle it implements. It preserves rooted native state across an
**identical raw artifact** KEEP, rejects changed artifacts and active business
work, and restores native allocations/data after a late trap. These are not
general Rust ABI, changed-binary, schema-conversion or dynamic-lifetime guarantees.
The matched Heavy16 run also passed; its results are recorded below.

Runtime source is frozen at `23b38be1` (`56a9312e` plus the canonical build-profile
correction), based on `8836ac6e`. Existing build inputs/artifacts remain unchanged;
this report adds evidence after that freeze. The original README is also part of
the frozen build packet and describes the experiment before its IC run. This
file records its later qualification without rewriting the captured inputs.

| Canonical artifact | Bytes | Build wall time | Wasm SHA-256 |
| --- | ---: | ---: | --- |
| Arena fixture | 99,626 | 4.63s | `cecc81156b8bc16bf9e30a6b59ab1eeacbd1a8ead2ff5d7d3606150a507a5ac4` |
| Fourcans | 1,665,901 | 50.87s | `f627e1f51b62a0f010419e3ebb41500306a83a1cf53565a3d4f5a9303427bf39` |

These are warm-target build times, not benchmark execution or throughput. The
first fixture build used a different Cargo panic profile and is not selected;
its full evidence is retained. Both selected builds use the standard release
profile (opt 3, thin LTO, one codegen unit, panic abort, no debug assertions or
overflow checks), the pinned compiler, the standard wasm64 flags and canonical
`cdk-rsx-wasm` validation/transformation. The experimental `--static-root` option
adds the allocation-free exact-raw-artifact digest guard before startup reset.
All 546 captured source records stayed unchanged during each build.

The fresh Fourcans endpoint-derived public Wire document equals the current RRT
control **in full**, after correcting the inherited HRRT `Block.payload` byte
annotation. All fifteen method names, types, variants and resource bounds match.
This fixes a public codec port mismatch; it is separate from the new arena's cost.
The unmodified harness verifies all 559 pinned build inputs/outputs and uses the
same qualified typed block verifier. No harness behavior or workload is changed.

## Actual IC evidence

Both gates used server SHA-256
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
Each test owned and deleted only its own instance. Compact raw results and the
artifact/profile receipt are in [ic-evidence](ic-evidence/summary.json).

The separate [arena fixture](ic-evidence/arena-probe-result.json) passed:

- Population, destruction and reuse of native container allocations.
- Identical-artifact KEEP preserving `Vec`, `BTreeMap`, `VecDeque` and concrete
  `Rc` sharing; successful new allocation/free/write afterward.
- A raw-artifact change rejected before native state interpretation, with the
  previous executable and data still usable. The change is a custom section;
  this tests the exact-artifact rule, not schema conversion.
- A trap after replacing native data/allocations restoring the previous values
  and allocator, followed by successful new work and a second KEEP.

The [four-canister application gate](ic-evidence/fourcans-result.json) ran two
sixty-root heavy mixes, including the original Fanout/Relay/Scheduled/Child
graphs. Each load drained in thirteen 600ms rounds. Its 120 root admissions and
eight children produce 128 total workflow admissions; these different counters
are checked separately. This is a small behavior/lifecycle gate, not a Heavy16
performance comparison.

It checked typed canonical block samples, then performed drained KEEP on all
four composed roots. Reducer totals, all workflow/transport metrics, replay
counts, peer state and the sampled block bytes stayed equal. Another complete
heavy mix succeeded after rebinding the transient scheduler/controller/services.

It then admitted one Scheduled workflow with the original 60-second delay. KEEP
was rejected by the explicit full-business/transport-drain gate, and the complete
waiting snapshot stayed equal: no refreshed clock, identity or replacement work.
The original wait finished after normal time/turn advancement, and a later
drained KEEP succeeded. Final admissions are 121 roots and 129 total workflows.

The initial application host assertion confused roots with total workflows; it
was corrected without changing the guest artifact. A subsequent host retry used
an existing output directory; its empty owned instance was identified with the
root and deleted. Failed logs remain in the shared output directory. The final
host source is retained alongside the result.

## Remaining boundary

The native workspace's 136 tests and the canonical transformer's fourteen tests
are distinct from these actual IC gates. These gates add evidence for this
closed instantiated root and its retained allocator. They do not prove arbitrary
user `T` is a valid persistent type.

The prototype still omits changed-binary/schema conversion, dynamic module
detach/move/shared-child lifetime, stable collections, archive/Reader support and
reclamation of unreachable transient allocations across KEEP. All allocations
are retained; normal Rust allocation/drop costs remain charged in every ordinary
call. Old transient roots are intentionally leaked on KEEP and stay unreachable.
No performance result may be promoted into a general upgrade or lifetime claim.

The root-owned matched Heavy16 run uses the unchanged Fourcans artifact above,
ordinary timers and the same 500M budget, limits, work and drain/publication
checks as the current Motoko/RRT comparison. Full results belong in its report;
this fixture cannot substitute for that workload.

## Matched Heavy16 result

The unchanged artifact completes all 19,200 workflows, 594,000 visits,
202,800 attempts, 180,000 endpoint deliveries and 27,600 blocks. The independent
[full-workload review](../2026-10-20-compute-reset/minimal-review.md) verifies
raw traces, exact work, closure, saved retry bytes and the final certified tips.

| Complete Heavy16 | Ordinary RRT control | Current Motoko | Minimal persistent runtime |
| --- | ---: | ---: | ---: |
| Instructions | 386.486B | 144.742B | 121.861B |
| Included heap-page charges | 69.844B | 73.757B | 78.928B |
| Complete rounds | 64 | 47 | 51 |
| Simulated duration | 38.4s | 28.2s | 30.6s |
| Workflow latency p50 / p95 | 19.8 / 27.6s | 4.8 / 10.8s | 4.8 / 13.2s |

These are matched single runs, including normal publication/maintenance. The
minimal runtime reduces instructions by 68.47% against the ordinary RRT control
and 15.81% against current Motoko. It does not yet beat Motoko's whole-workload
throughput, and the narrower persistence guarantees above remain unchanged.
Versioned upgrades, module ownership and transient cleanup are the next design
work; the measured result is not a qualification of those unimplemented features.
