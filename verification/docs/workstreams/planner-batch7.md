# Ashroot planner admission checkpoint

N10 qualifies the actual `admit` and `charge` bodies from
[planner.rs](https://github.com/Neutrinomic/cdk-rsx-harness/blob/12e033d5fc4dc3d972c3b60a8773326428905b2b/ashroot/src/planner.rs), plus native checks of the complete
planner. It does **not** establish a formal cascade-closure theorem for arbitrary
graphs, an exact index-replace theorem or database integrity across engines.
No Ashroot or SDK runtime source changed.

Qualification froze factory `bf18bab6603f61ab8dbe70309738a1586f3d10f3`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The worktree started at factory
`1286beb10371c6a21e888e784be4116d7c8e4ecf`; these historical identities remain
separate from later integration commits.

## Checked admission contract

The [deductive runner](../../tools/ashroot_admit.py) generates both complete
source bodies directly from the implementation. Checked shadows rename the
functions and route `charge` to its checked shadow; strict erasure checks the
complete bodies against the original targets. `Vec` and `BTreeSet` remain the
actual Rust types. There is no replacement set or assumed admission algorithm.

The contract requires a fresh deletion identity, agreement between the existing
visited set and rows, `affected <= limits.rows`, and a representable doubled
`RowId` size. Keys additionally supply a `DeepModel` with lawful logical order;
the row model contains both table identity and key. These proof-only bounds and
models change no runtime layout. The unused foreign Store-error payload is a
unit type-context model in this proof; the source Error variants remain intact.

On normal return:

- Success appends exactly the row, inserts exactly its identity, charges twice
  `size_of::<RowId<K>>()`, and increments `affected` exactly when the row was not
  already counted as a nullable row. Both resulting counters respect their limits.
- `Limit` leaves rows, visited identities, affected count and bytes unchanged.
- `Resource` leaves rows, visited identities and affected count unchanged, while
  retaining the byte charge performed before `try_reserve`.
- `charge` succeeds exactly when addition neither overflows nor exceeds the byte
  limit; its refusal preserves the original byte count.

Creusot closed **2 files / 27 freshly enumerated goals / 27 prover leaves**.
That count belongs to historical factory `bf18bab6` above; it does not include
the owning caller extension described below.
The [explicit original inventory](../../proofs/ashroot/creusot/original_goals.toml)
classifies **22 derived files / 40 goals as unproved**. They are separate from
the checked scope, and the runner rejects imports of their RowId/Error/Limits
program helpers. The proof is conditional partial correctness; it exports no
termination, panic-recovery or physical container-ownership theorem.

## Imported laws and consumer boundary

The [explicit std leaves](../../proofs/ashroot/creusot/stdlib.rs) supply BTreeSet
membership and exact insertion through a finite-set view, logical preservation
by `Vec::try_reserve`, and `Result::map_err`'s closure behavior. Pinned Creusot
specifications supply Vec push, scalar checked arithmetic, size and Result/Try
behavior. These are trusted library contracts; collection internals, allocation,
custom comparator laws and owning resources are not proved here. The original
trusted target functions are erasure targets, never checked proof callees.

The current collection-leaf domain is explicit: key `Eq` and `Ord` must be pure,
deterministic and total; `eq(a, b)` must return exactly whether their deep models
are equal, and `cmp(a, b)` must return the deep models' `cmp_log` result. The
logical order must satisfy `OrdLogic`'s total-order laws. Borrowed-key lookup
must preserve the same ordering, as required by `BTreeSet`. These are behavioral
premises of the trusted std leaves, not theorems established by writing an
arbitrary `K: Ord + DeepModel` bound. The proof additionally **requires** the
encoded `model_injective::<K>()`: equal deep models imply equal logical key
values. Thus distinct keys cannot collapse into one modeled identity. The
`RowId` model retains both table and key, and the BTreeSet leaves explicitly
require injectivity for their element type. Pinned Creusot `cmp.rs` gives the
Eq/Ord model contracts; this proof does not import unproved derived comparator
bodies as program callees or establish user comparator purity/termination.
The behavioral premises apply to both keys and RowId elements. Their lift
through RowId's source-derived fieldwise Eq and lexicographic Ord is trusted;
the derived implementations remain in the explicit unproved original inventory.

The [owning caller](../../proofs/ashroot/creusot/client.rs) starts with an actual
empty Vec and two actual empty BTreeSets, then calls checked `admit` twice for
distinct `u64` keys. Every normal return preserves exact rows/set membership,
`affected == rows.len()` and a length bound of two. Success contains exactly
the two ordered rows and four RowId sizes of charged bytes. Resource refusal
remains possible at either reserve; no success law is assumed for allocation.
The caller contract also permits Limit: admission's checked postcondition does
not export an iff characterization of that refusal, even when these concrete
limits suffice. The caller does not assume a stronger whole-admission contract.
The caller requires representable four-record charging for its concrete row
type. The only new constructor leaf is `BTreeSet::new`'s empty finite-set view;
the pinned Vec specification already supplies empty `Vec::new`. This is a
consumer of the admission theorem, not a whole-planner or physical-owner proof.

The staged erasure-target audit independently removes only the inserted trusted
attribute and generic model bounds and requires exact original complete-item
bytes, including signatures. Checked code cannot call or alias these unchecked
targets. The altered-body erasure control and original false admission
postcondition remain; a separate caller control falsely requires a successful
two-admission result to contain one row. Qualification of this extension is
recorded separately from the historical 27-goal result.

The owning-consumer extension froze factory
`6b34b875ee8bb11b13e695ed16dbd4a0d2e6a594`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, before qualification. The normal
runner closed **3 files / 32 enumerated goals / 32 prover leaves**: eight charge
goals, nineteen admission goals and five owning-caller goals. The 22 original
derived files / 40 goals remain explicitly unproved. The altered-body control
failed only its designated strict-erasure check. The false admission control
closed 76 prover leaves with exactly its designated admission leaf open; the
independent false caller control closed 50 leaves with exactly its designated
caller leaf open. Both controls inventory the same complete 32-goal scope.
The Python cohort passed **103 tests**, including full-item erasure-target
mutation and unchecked call/import/alias rejection regressions.

Fresh native checks separately froze factory
`eaed735d947e527eba5a36e8fdc2da2761e450aa`, the same SDK pin, and passed all eight
complete-planner positive tests and all five designated false-result controls.
These retain their finite native scope above. An initial caller draft could
not prove exclusion of Limit from admission's weaker exported contract; that
claim was removed. The first expanded admission-control translation hit the
host Rust macro recursion limit; the proof crate now sets it to 256. Neither
rejected attempt is counted as qualification. No production body, tool pin,
allocation outcome or full-planner theorem was changed to obtain these results.

A planner consumer must establish complete immutable reverse-entry enumeration,
presence observations consistent with the same database snapshot, lawful key
order/equality and pure callbacks. The owned finite native Graph implements
these observations directly and has no interior mutation. Its deliberate
missing-row and callback-refusal cases test rejection separately. Production
primary/index storage must establish the corresponding complete Graph contract;
these fixtures do not prove that bridge.

The same database gate must cover planning and commit, with no borrowed plan or
loan crossing await. SDK collection ownership and the distinct Nyxus, Hylix and
Minima storage contracts remain predecessors. Grouped nullable **intent** is
checked here; composed row preview, business validation, owner disposal, actual
commit, upgrades and IC rollback remain separate consumers.

## Complete planner checks and failed Kani pilot

The [native source](../../proofs/ashroot/kani/native.rs) runs against a
byte-for-byte staged complete planner with the pinned production compiler.
Eight positive tests include 64 four-row/two-table Cascade masks containing
cycles and diamonds, an independent relational closure oracle, distinct grouped
SetNull indexes, deleted-row filtering, immediate Restrict even for a deleted
identity, examined-root counting before deduplication, missing/corrupt presence,
edge-limit precedence and a callback error retained despite a Graph swallowing
it and returning another error.

The grouped fixture has seven examined entries and three distinct affected
rows. On native64, deletion records cost 32 bytes, a first nullable row costs
64 bytes and another nullable index costs 48 bytes. The planner charges **288
logical bytes**, including nullable records subsequently filtered because their
row is deleted. Counting only final records would give 176 bytes and is wrong.
The exact row/edge/byte admission predicate is checked in **250 combinations**:
row limits 0–4, edge limits 0–9 and byte limits 0, 287, 288, 289 and `usize::MAX`.
These finite executions are native checks, not formal full-planner goals.

Five independent false-result native controls reject missed Cascade rows,
duplicate deletion rows, nullifying a deleted row, final-record-only byte
accounting and overwriting a callback refusal. Each requires exit 101 and only
its designated assertion panic. The deductive altered-body control duplicates
`rows.push` and requires the exact strict-erasure rejection. A separate false
postcondition says a fresh successful admission leaves rows unchanged; it leaves
exactly **one** designated main leaf open, with all other inventoried goals
closed (27 goals, 71 closed prover leaves in that control run).

The initial complete-source Kani 0.68.0 two-row cycle pilot at factory
`2c575b47` used unwind 12 and ordinary safety/unwinding checks. It timed out at
the unchanged 180-second budget (180,219 ms), returning no property checks.
BTreeSet node/search/drop unwinding dominated the trace. This is a budget
rejection, not a demonstrated unsupported-language or verifier-soundness defect.
Its one harness, two assertions and required cycle cover remain explicitly
inventoried; a timeout cannot qualify. No budget increase, installation, tool
model change or collection stub followed. Full planner deductive invariants and
its `FnMut` Graph callback remain future work; an index delta was not added.

## Reproduction and admission

The proof uses the existing immutable Creusot 0.14.0 revision
`65349025c67e69fcd7479f1f420fa5904f69bc27`, patched `6jsb7a72…` Nix closure,
on `x86_64-unknown-linux-gnu`, with the repository's normal prover budgets.
Native checks use production rustc
`1.101.0-nightly (7df81381d 2026-10-14)` read-only through the existing compiler
locator. Every run gets fresh staged/output directories and private mutable
cache paths. Receipts bind clean factory/SDK identities, metadata bytes, staged
files and source/tool/configuration identities before consuming results.

```sh
python3 verification/tools/ashroot_admit.py all
python3 verification/tools/ashroot_planner.py native-all
PYTHONPATH=verification/tools python3 -m unittest \
  test_ashroot_planner test_run_receipt test_kani test_creusot_report
# Historical feasibility attempt; expected to refuse at the normal budget:
python3 verification/tools/ashroot_planner.py probe --timeout 180
```

At the frozen qualification source, all positive and designated negative commands
above passed their admission rules, except the explicitly unqualified Kani
probe. The Python cohort passed **100 tests**, including nine dedicated planner
regressions covering exact source bodies/types, dropped or unreachable assertion
and cover obligations, wrong tool/target/timeout results, native test omission,
wrong negative causes, changed receipts/staged files, symlinks, checkout movement
and compiler/binary mutation. Generated translations, receipts and logs remain
ignored under `verification/tmp` for integration review; no evidence is committed.
