# WorkingSet selected eviction/refill joins — batch 13

Lane F starts from factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This targets the
[shared cache frontier](working-set-batch12.md) and
[risk assessment](../../../research/verification/experiments/2026-11-07-after-batch12-risk-priorities/stable-engines.md).
The runtime fix counter remains **2**; no product source changed. The reviewed
original qualification below retains its exact source and bounded phase scope.

The [runner](../../tools/working_set_load.py) selects the original load eviction
arm and complete refill/publication suffix, plus actual mark/remove, Segment,
Buffer, View, finish and teardown bodies. Both load phases occur exactly in the
original method. Function wrappers expose the already selected victim and an
exclusive State argument; they do not assume a phase result or rewrite its
algorithm. Source pins and reversible prefix specialization bind the originals.

## Checked contract and explicit boundaries

The first caller executes the real selected-victim removal, dirty write,
remove_dirty and clear sequence, then passes its actual recycled Rc and derived
State/backing into the exact refill suffix. The read initializes an output
prefix then returns Err. The caller observes no victim or target resident, an
exact remaining FIFO/dirty identity and repaired inverse, the original neighbor
Rc/address/bytes/range and active View, and the already published victim bytes
with every exterior backing byte framed. There is no rollback-on-Err axiom.

The second caller joins those same two phases, executes a fresh successful
refill, checks exact target/neighbor Rc identities and FIFO/dirty membership,
then naturally drops pins and the actual View. It moves the resulting State
back into the receiver and calls actual finish, checking both residents clean,
closed frame flags, exact two-write accounting and the full final backing-byte
relation. No guessed eviction poststate or separate supplied correct plan is
used by either joined caller.

These are native64 bounded source-phase theorems. Actual std Rc, Cell, RefCell,
Vec, VecDeque, initialized Scoped buffers and raw byte projections execute.
The resident-map instance is an executable two-slot model, not std HashMap.
Fresh allocation supplies a real initialized Scoped Vec, not the production
Pool. Keys are 0/8/16 and buffers are eight-byte verification resources over one
24-byte image. Public constructor minimum 512 and real Pool geometry are
explicitly outside this theorem. No ordinary Cell setter axiom is added.

The supplied phase boundary is a valid selected victim already popped from
FIFO, and an exclusive State receiver separated from the outer cache RefCell.
Its ordinary mark_dirty predecessor is constructed using the selected source.
The complete FIFO selection/all-pinned algorithm, actual HashMap refinement,
outer state-loan production/rebinding, arbitrary histories, physical provider
authority and Rust alias permissions remain open. The final State move is a
checked fixture ownership operation, not proof of that outer receiver bridge.

Each payload word and initial backing byte is symbolic. In-bounds observations
quantify over all relevant bytes, preserving frames without assuming a final
image. Global unwind 16 and the sufficient eight-byte comparison bound
`memcmp.0:9` retain all unwinding/safety checks; every harness keeps the ordinary
90-second cap. The declared inventories contain 25 positive assertions and two
required covers, plus two assertions in the negative. Its single designated
false claim says returned read Err undoes the earlier victim publication.

## Reproduction and native complement

```sh
python3 -B verification/tools/working_set_load.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_working_set_load
```

Only preprovisioned authenticated tools are used. Complete child environments,
argv, actual exits, original source/staging and complete source-authored
obligations are recorded and reconsumed by `audit --output PATH --seal-sha256
HASH`. Evidence remains ignored until root review. The body control reseals an
actual ignored-refill-Err mutation, which canonical reconstruction must refuse.

The native companion reuses the existing WorkingSet component's exact source,
canonical native runner and independent seal/audit path. It freshly compiles the
whole production module with actual std HashMap, Pool and supported 512-byte
geometry, checks four dirty orders and a failure/retry/finish/reopen history.
Its finite execution is separate from both formal phase results and a general
HashMap/Pool/IC refinement theorem; old receipts are not reused as fresh runs.

The first full load/FIFO/outer-RefCell pilot at `b6864d5c6` hit the normal
90-second cap with no qualified result. It was not repeated with a larger
budget. The selected phase join at `7ccd7a0cf` then passed both failure and
retry/finish callers; later added membership/frame assertions require the final
fresh cohort. These pilot identities remain historical, not final qualification.

## Reviewed original cohort

Qualified producer `5f1f6226e0129e71997740b6eee48d0b99b8b146`, SDK at the
unchanged pin above. Root independently reconsumed all five originals, including
the delegated fresh native cohort: exact canonical source phases, complete
source-authored obligations, source/tool/stage/environment/command/exit records,
report checks and compiler/executable identities. This was artifact review,
without rerunning proofs or native execution.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `130438Z-body-control-95b9992f` | Resealed ignored refill error rejected | `2a86deee760ef115a5eb21d0cdefd6c66153cc887930afe4d1c6bf38cfc80adf` |
| `130439Z-native-4b5cf443` | Fresh full-module 512-byte native cohort passes | `d5f9abf87c63a7c3f55d10587ca0e496d9f3fa58fbc97cce9056a3feb8871081` |
| `130443Z-failure-c1918ea9` | Actual eviction output feeds failed refill; all checks pass | `8e420e5572bf20be62b89ddd0aaf2e559662101f8037b6b832efdbcdd870f986` |
| `130504Z-retry-9a629da5` | Failed refill, retry and real finish join; all checks pass | `bcc81eb67a683f94ff75cc33e7b0322551abc6da0f94a262f2561cad0b1af83f` |
| `130533Z-negative-d7902c68` | Only the false rollback assertion fails | `1773bd559f58290d9beefe27b5eed0a16bb05170d0a0444c5f1462ce4428d554` |

Original directories begin `verification/tmp/working-set-load-20261107T`
under `playground/verification-20261107-13/f-cache/`; native uses
`working-set-coherence-20261107T`. Cohort map
`verification/tmp/working-set-load-20261107T130547Z-cohort-9706f8d7/map.json`
has SHA-256 `fb02f814e276b3adab8aacbde4121c22aeb9a38995827b6a912d8af9ecfa7303`.
The positives admit 3,211 total checks including 25 authored assertions and two
reached covers. Their original times are 11.535 and 18.540 seconds; the negative
took 5.964 seconds. These are bounded proof timings, not runtime measurements.
Twenty-two combined admission tests passed. The full public load/outer loan,
HashMap/Pool/physical authority and general-history frontiers above remain open.
Only authored source, configuration and notes are committed; reviewed generated
output is removed during worktree cleanup.
