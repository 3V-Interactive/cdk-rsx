# Hylix byte copy and complete image frames, batch 11

B11-E targets SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` from factory
baseline `c95e4ec5b0d82eb84187b0a608593aecadd28ad6`. It follows the
[batch assignment](../../../research/verification/qualifications/batch11.md) and
[memory integrity priorities](../memory-integrity.md). Product source is unchanged.
This lane is independent of the migration-shape lane; it imports no claim from it.
Root independently approved the final producer
`04288e5dca64f40259c1d33a5fc6acad2de3cf61`; this notes-only closure does not
refresh those original artifacts.

## Checked scope

The actual `working_set.rs::copy_chunks` scheduler is specialized to an explicit
one-image transfer. Its complete early-zero path, 4,080-byte stack workspace,
remaining/count/offset loop, forward/backward choice, checked additions, transfer
call, error propagation and decrement remain in the source-bound body. A checked
adapter validates both complete chunk ranges before reading into the supplied
workspace and writing the destination with standard slice operations. The
adapter itself is proved; its whole transfer effect is not an assumed callback.
For arbitrary admitted borrowed byte slices, the scheduler proves the complete
memmove relation and preservation of every byte outside the destination. The
loop invariant describes the copied prefix or suffix against the original image,
and a decreasing remaining-byte variant proves termination. The direction
premise admits the actual overlap-selection expression, both disjoint directions,
same-source copies and empty copies. No finite chunk-count bound is supplied.

Three owning Vec callers check forward and backward overlapping 4,093-byte
copies across the 4,080-byte boundary, exact source-origin bytes at the first and
last destinations, distant exterior bytes, empty copies at image capacity,
complete source and target rejection, and a u64 overflow request. These are
deductive nonvacuity witnesses in addition to the general contract.

The checked owning entry validates full source and destination ranges before
workspace initialization or any copy effect. It uses actual `WorkingSet::bounds`
with two explicit source specializations: `Error::Bounds` becomes unit, and
`checked_add(...).is_none_or(|end| end > self.len())` becomes the corresponding
None/Some match. Creusot's captured-self closure erasure currently rejects the
original form. A separate Kani producer executes both complete forms for all
native64 u64 capacities/offsets and usize lengths, checks acceptance against a
u128 sum oracle, and checks identical len-observation counts. Exact-end, empty-at-
capacity and word-overflow covers must be reachable. The deductive consumer
uses those exact same normalized bytes and a checked `Image::len` returning the
borrowed slice length. Its runner reconsumes the positive producer before and
after each phase and seals the producer reference. This is an explicit checked
source correspondence, with separate verifier/compiler trust, rather than an
assumed Option law or automatic cross-kernel theorem import. Numeric admission
alone grants no physical memory ownership or installed-world authority.

Strict erasure compares the annotated scheduler with its complete specialized
source target. The callback parameter/call is replaced with the explicit checked
adapter. The same local scalar constant is hoisted to a shared evaluated constant
because erasure distinguishes two equal function-local constant identities.
The exact raw workspace initialization block is factored into one visible
trusted helper with the narrow contract: count at most 4,080, returned initialized
slice of exactly count zero bytes. The actual MaybeUninit stack object remains.
This raw pointer/slice provenance and standard-library realization is an explicit
leaf, not a deductively proved allocator or general raw-memory theorem. Standard
slice, Vec, min, checked arithmetic and MaybeUninit contracts come from the pinned
Creusot library. The two trusted source targets have no clients or effect
contracts; they are only erasure comparison targets. Authored ordinary proof
files forbid trusted/assume/ignore helpers and calls to those targets.

## Whole original-module witnesses

A separate finite native artifact compiles the entire unchanged production
WorkingSet module and actual SDK memory-error type with the existing pinned
production compiler. Its interface context projects exactly the four required
Memory method signatures and actual default abort body used by that module.
Unused retained-world methods are absent; this is not a full SDK crate build.
The provider exclusively owns a real Vec; shared controls hold only counters and
failure-injection settings. All successful operations compare the entire image
against standard `copy_within`: 112 active/inactive overlap, disjoint, same-source
and zero cases at lengths 0/1/4,079/4,080/4,081/8,160/8,161, plus the one-resident
fast path and exact single dirty flush. Source/target bounds and read-only
refusal precede provider I/O. A first read failure preserves the complete image;
a later read failure and a partially failing first write must take the actual
fatal abort path. Native failed images are abandoned. There is no native rollback
claim. A fully initialized scratch array separately witnesses the exact raw
workspace prefix and untouched tail for all 4,081 allowed counts; that finite
effect test does not remove the raw-provenance trust leaf.

General WorkingSet cache coherence, arbitrary callback/provider failures,
Arena header/generation/range composition, resize allocation and prefix
preservation, allocation ownership, Wasm, IC rollback, compiler and solver
correctness remain outside this lane. The native failure witnesses do not turn
those boundaries into formal theorems. No runtime or performance change is made.

## Qualification protocol

Commit clean source first, then run:

```sh
python3 -m unittest discover -s verification/tools -p test_engine_copy.py
python3 verification/tools/engine_copy.py all
python3 verification/tools/engine_copy.py audit --output ORIGINAL --seal-sha256 ORIGINAL_SEAL
```

The source manifest pins the complete selected SDK files/fragments and proof
files. The input closure binds all regular Python, TOML, Nix and patch support
files under verification/tools, the product toolchain pin and proof crate
configuration. Canonical reconstruction is checked before and after execution.
Kani uses only its isolated fixed installation, native64, unwind 5, 90-second
harness caps and default safety checks. Its independent source inventory must
contain every assertion and reachable cover. Creusot uses strict erasure and
normal Why3 five-second/depth-six search; all eight generated goal files and every
main/auxiliary goal are inventoried before search and re-enumerated from fresh
exact raw-Coma copies during audit. Original reports are never modified.

Controls include an incorrect strict-end range oracle, changed actual range
body, wrong exterior frame, wrong source-origin relation, overflow admission,
strict erasure mismatch and a resealed changed raw-prefix source body. Each
semantic negative must fail its designated source assertion or sole designated
generated goal; ordinary safety checks and every other goal must pass. Admission
tests remove and make unreachable each source obligation, relocate negative
failures, add unrelated failures, change invocation/exit/cap records and reject
same-byte symlinks. The runner captures exact commands, environment, original
exits, source/tool identities and end seals. Outer process caps terminate only
the runner's own process group and leave capped evidence unqualified. All output
remains ignored under verification/tmp for independent review.

## Status

The preparatory source compatibility pilots passed the full byte/image proofs,
scalar correspondence and native witnesses. An initial function-local constant
erasure mismatch and captured-self closure erasure limitation caused the explicit
specializations above; those pilots are unqualified. The committed cohort and
independent audit, not the pilots, determine completion.

The first committed cohort at `7b01b45940529d4dd19e467394ef61a5f53376fc`
completed all ten positive/control artifacts without a cap. Before independent
review, source inspection found a timeout-recording race in the new runner when
a child exits between timeout handling and polling. The runner now always reaps
the child after terminating its owned group, tolerates an already-exited group,
and tests both cases. This is a verification-runner repair; no runtime defect or
theorem change occurred. That cohort is retained as historical evidence and a
fresh clean-source cohort is required for the repaired runner.

The repaired clean-source cohort at
`04288e5dca64f40259c1d33a5fc6acad2de3cf61` completed all ten artifacts and
local reconsumption with driver exits zero. The positive scalar producer closed
41 non-cover safety/semantic checks and all three named covers. The positive
deductive component closed all eight files, 51 complete generated goals and 51
prover leaves. Exterior-frame, source-origin and overflow-admission negatives
each left exactly the designated single main leaf open, with all other goals
closed. The two scalar negatives and strict-erasure control exited one at their
intended rejection; the resealed raw-body control refused canonical source
before launching a verifier. Native compilation/execution exited zero and
passed all 113 complete-image cases, failure checks and 4,081 prefix counts.
No cap was reached or increased. All 13 admission tests and documentation,
index and diff checks passed. The SDK remained unchanged; no runtime defect was
found.

Root independently reconsumed all ten original artifacts, including source,
tool/command/environment/actual-exit identities, exact canonical stages,
producer references, fresh raw-Coma goal inventories, reports and seals. The
original ignored cohort-map SHA-256 is
`f5866533fb9a5f91538dc07d9229a48391b4df1de379884e89987e2dfaec0ac3`.
It names each original end seal; the source freeze and scope above remain its
authority after integration or evidence cleanup. No complete cache, Arena,
resize, raw-provenance or IC theorem is inferred from this approval.
