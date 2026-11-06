# Hylix pooled-buffer ownership — batch 9

Qualified factory `dc72eb983df777263c20c135148586de92741658`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This checks actual Hylix
`Pool::new/acquire/pointer` and pooled `Buffer::len/pointer/bytes/bytes_mut/drop`
in bounded native owning callers. Product source, layout, tool pins, solver
budgets and runtime instructions are unchanged. The confirmed runtime-fix
counter remains **2**; this lane identified no additional runtime defect.

## Actual source and resource origin

The [runner](../../tools/hylix_pool.py) stages the complete unchanged
[WorkingSet source](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-hylix/src/working_set.rs#L97),
actual context/Memory source and actual Block/Storage declarations. The only
addition is an authored proof/native child module. Complete staged-byte
reconstruction rejects a changed original body, even when its modified stage
hash is resealed. No extracted replacement pool, trusted acquire/drop stub or
supplied-mask seed substitutes for the constructor in accepted cases.

Each positive starts with actual `Pool::new(512)`: a real 64-KiB
`Box<UnsafeCell<MaybeUninit<[u64; 8192]>>>`, actual Rc ownership, full-width u128
free/initialized masks and 512-byte slots. `acquire` initializes a previously
uninitialized slot before exposing its bytes. Initialized reuse preserves its
old bytes; it does not promise zeros. A selected u16 masked by 511 observes
every possible byte offset without an assumed range or smaller geometry.

The [first-slot caller](../../proofs/hylix-pool/kani/new.rs) checks construction,
actual pointer origin, complete slot width, first-use byte initialization and
exact mask effects through release. The
[two-slot caller](../../proofs/hylix-pool/kani/reuse.rs) keeps a neighboring
immutable byte loan live across first-slot drop, reacquire and mutation. It
checks exact disjoint ranges, arbitrary old-byte preservation, final neighbor
frame and mask restoration after both loans end. The
[last-owner caller](../../proofs/hylix-pool/kani/lifetime.rs) drops the external
Rc while a Buffer retains the pool, then observes initialization and uses Weak
to check destruction after that last Buffer drops.

These are constructed first/two-slot and last-owner histories under the
installed native Box/Rc/UnsafeCell/allocation model, not an inductive theorem
for arbitrary pool histories or Rust aliasing/provenance. They do not establish
Scoped buffers, other geometries, HashMap/FIFO/cache refill, dirty publication,
Arena/Store ownership, stable-world authority, IC rollback or compiled Wasm.

## Final frozen qualification

`RUSTUP_AUTO_INSTALL=0 python3 verification/tools/hylix_pool.py all` completes
with actual outer exit **0**. All results below belong to clean `dc72eb98` and
SDK16. The runner uses the authenticated corrected Kani 0.68.0/CBMC 6.11.0
installation, ordinary pointer/safety/unwinding checks and the unchanged
90-second harness cap. Assertions and covers are independently inventoried
from the [pinned manifest](../../tools/hylix_pool.toml); every required cover
must be reachable and every authored assertion must remain present.

| Actual check | Authored assertions / covers | Child exit | Ignored output ID |
| --- | --- | --- | --- |
| First-slot construction/initialization | 11 / 2 | 0 | `hylix-pool-20261106T135519Z-new-41bad91b` |
| Last Buffer ownership/destruction | 4 / 1 | 0 | `hylix-pool-20261106T135609Z-lifetime-9383400c` |
| Two-slot reuse and live neighbor loan | 8 / 1 | 0 | `hylix-pool-20261106T135630Z-reuse-59d4d928` |
| Initialization false claim | 2 / 1 | 1 | `hylix-pool-20261106T135735Z-initialization-negative-0eac9ad9` |
| Reuse-zero false claim | 2 / 1 | 1 | `hylix-pool-20261106T135816Z-reuse-negative-dda1bbbd` |
| Released-bit false claim | 2 / 1 | 1 | `hylix-pool-20261106T135842Z-release-negative-5616ba71` |
| Neighbor-change false claim | 2 / 1 | 1 | `hylix-pool-20261106T135903Z-neighbor-negative-147d1188` |

The three positives close 23 authored assertions and four covers; complete
reports also include all emitted ordinary safety checks. Each negative retains
its true fact and reachable cover, and fails **only** its designated authored
assertion, including exact source location. Timeout, unrelated failure, missing
check, fatal diagnostic or unreachable required assertion/cover is refused.
Counts describe these bounded callers, not a coverage percentage.

The native complement `hylix-pool-20261106T135514Z-native-91ecd0f4` compiles and
runs with actual exits **0/0** using the pinned production compiler. Its real
128-Buffer history initializes all slots, refuses acquisition when full,
preserves the last byte of each live slot, returns all free bits, and destroys
the last strong owner. Artifact/compiler/source/sentinel checks pass. This is
finite native execution, not a formal full-pool or actual-IC theorem.

`hylix-pool-20261106T135515Z-body-control-f12b5bb2` reseals a staged mutation
that omits the actual free-bit reservation. Exact source reconstruction rejects
it before verification. This is a source-admission control, distinct from the
semantic negatives. Root independently reconsumed all seven formal results,
source/stage/manifest/tool identities, native artifacts/compiler/sentinel and
the canonical body mutation against the exact frozen source before this note.

All **11 runner-admission tests pass**. They exercise complete inventories,
required reachability, exact negative identity, safety failures, source and
symlink substitution, dirty-checkout refusal and complete default dispatch.
Default `all` includes native, body control and every qualified logical case;
it deliberately excludes the research route below.

## Refused attempts and remaining full-pool frontier

At `8e114fd8`, first-slot `154f9de3` passed in 78.244 seconds and native
`11c15b28` passed. The original reuse client `c2e534c3` exceeded the normal
90-second cap. Removing redundant intermediate observations while retaining
the same actual calls, arbitrary byte/value and final owning frames produced
the separate `139d1cec` reuse pass `295a589f` (60.004 seconds). Those historical
outputs are not relabelled as final-source runs; the final cohort above is fresh.

The actual 128-slot formal caller
`hylix-pool-20261106T135203Z-full-27813108` at `139d1cec` also timed out at the
normal cap: symbolic execution took 71.043 seconds, leaving 24,612 verification
conditions after simplification. It remains the explicit `full-research` route,
with its actual construction, real masks and geometry retained. No larger
budget, smaller pool, invented full-mask state or successful report subset was
used to qualify it. Full-pool refusal is currently native-only; later work needs
a checked compositional pool invariant rather than repeating that unroll.

Generated outputs remain ignored for integration-owner review. Only authored
proof/runner/test source and this note are committed. No performance result,
push, tool installation or deployment is claimed.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/hylix_pool.py all
PYTHONPATH=verification/tools python3 -m unittest test_hylix_pool
# Separate, explicitly unqualified feasibility route:
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/hylix_pool.py full-research
```
