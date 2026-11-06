# Per-case owning caller controls, batch 8

This follow-up probes the case contexts that the branch-free owning callers
admit. It retains the existing union controls, positive proof sources, trusted
contracts and strict requirement for exactly one designated open leaf. No SDK
code changes; the runtime finding counter remains two.

Code is frozen at factory `4663f3fcabc45cad504be22cb73739b2a5b97b64`, with SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The later notes commit does not
relabel that qualification. This responds to the source-only final Opus review
of `d3d2b528`; that review supplied no solver qualification.

## Placement and meaning

The three new slab cell controls follow the actual release and reuse and every
original cell, padding, outside-span and heap frame assertion. They claim that
the preserved initialized neighbor byte is zero, guarded separately by class
zero with bump below 28, class zero with bump equal to 28, and class fifteen
with bump equal to three. The positive caller still permits its original full
bump range; no case is forced into its preconditions.

The two populated-list controls follow all three unlinks, the populated link,
every original field/bin frame, and all three `Perm::to_box` ownership returns.
They falsely claim that the final head is the removed middle node, guarded
separately by classes zero and fifteen. They compare retained raw pointer
values and never dereference a deallocated header.

The two claim controls follow both claims, release, all metadata/root frames,
and `drop(whole)` in `committed_claim_borrowed_image`. Each falsely identifies
the distinct first and second starts, guarded separately by first start one and
two. The actual owning call sequence and every original statement remain.

A refused guarded assertion demonstrates at least one admitted context in its
bucket. It does not prove satisfiability for every input within that bucket.
The claim producer exports no first-fit/minimum-start contract, so the start-two
probe concerns its modular contract; it is not evidence that the deterministic
fresh native seed executes start two. Concrete valid slab cases are exercised
separately by the complete-SDK native witness. These checks add no universal
Rust aliasing, complete allocator, arbitrary history or payload-loan theorem.

Source-placement regressions remove each injected assertion and require byte
identity with the original body. They also require the preceding calls, frames
and ownership returns. Slab dispatcher regressions require every case exactly
once in `all` and thread one retained native family through every logical phase.
The positive slab and claim Rust files are unchanged from the clean base.

## Qualification

The complete slab `all` run exited zero. Every logical phase has eight fresh
reports and the same complete 102-goal inventory; every supporting obligation
closes. One retained six-suite native family is reconsumed around every logical
phase, and strict erasure plus the complete-SDK native witness pass.

| Phase | Closed leaves | Designated open leaves | Output basename |
| --- | ---: | ---: | --- |
| Positive | 102 | 0 | `slab-embedding-20261106T034333Z-positive-edaf8037` |
| Wrong cell | 208 | 1 | `slab-embedding-20261106T035041Z-wrong-cell-5e6bf207` |
| Chain loss | 558 | 1 | `slab-embedding-20261106T035229Z-chain-loss-50973772` |
| Neighbor union | 558 | 1 | `slab-embedding-20261106T035437Z-neighbor-eb2fa6b2` |
| Class 0, bump < 28 | 558 | 1 | `slab-embedding-20261106T035643Z-neighbor-class0-partial-27b253e6` |
| Class 0, bump = 28 | 558 | 1 | `slab-embedding-20261106T035850Z-neighbor-class0-full-5bc2d04c` |
| Class 15, bump = 3 | 558 | 1 | `slab-embedding-20261106T040053Z-neighbor-class15-full-529ffb48` |
| List, class 0 | 355 | 1 | `slab-embedding-20261106T040257Z-list-class0-7545743b` |
| List, class 15 | 355 | 1 | `slab-embedding-20261106T040434Z-list-class15-79e3214a` |

The strict erasure output is
`slab-embedding-20261106T040611Z-erasure-74c3d962`; the final complete-SDK native
output is `slab-embedding-native-20261106T040612Z-1f3720c9`. The fixed native
family retains nine positive harnesses, three designated native negatives and
all 32 reached covers across 128 authored assertions/covers. Its exact producer
paths remain in the positive's `native-imports.json`. The driver transcript is
`slab-case-controls-all1.log` beneath this worktree's ignored `verification/tmp/`.

Read-only replay of each new guard has exactly one failed task context at its
injected source assertion: line 495 for the cell guards and line 376 for the
list guards. The pinned printer repeats the same location before and after its
one task context. All original `proof.json` bytes remain unchanged. Thus an
unrelated earlier failure cannot stand in for the new guarded assertion.

The ordinary core runner refreshed its seven native comparison/count suites in
each invocation. The fresh affected positive and both new guards pass their
normal admission gates:

| Phase | Reports / complete goals | Closed leaves | Open leaves | Output basename |
| --- | --- | ---: | ---: | --- |
| Claim-chain positive | 23 / 144 | 671 | 0 | `creusot-20261106T040942Z-7f46aa98` |
| First start 1 | 1 / 46 | 281 | 1 | `creusot-20261106T041343Z-b1c906e8` |
| First start 2 | 1 / 46 | 281 | 1 | `creusot-20261106T041633Z-75bfc527` |

All 45 imported goals close in each negative report. Read-only replay locates
each sole open task at the injected `resource_admission.rs` line 372, after
`drop(whole)`; report bytes remain unchanged. No guarded case was proved
unreachable, and no additional fit/resource premise was introduced.

All 217 freshly printed positive theories are byte-identical, without any
normalization, to source `fb091872053c822f7ac74cd674c33e61c294c76d` checkpoint
`creusot-20261106T021432Z-57888d70`. SDK and complete pinned binary/configuration
identities match. The comparison includes all 197 checked theories and all 20
original-derived theories; the latter's 25 goals remain explicitly excluded.
Each staged case negative changes exactly
`page_pool/proof/provider/resource_admission/committed_claim_borrowed_image.why`;
the other 216 theories remain identical to the positive. There is no added or
removed theory. This is fresh qualification of the selected scope and controls,
not a fresh full-core SMT run. The earlier full-core/control checkpoints keep
their historical source identities.

Source/staged/checkout/tool and complete report-inventory reconsumption passed
before the documentation update. Comparison and diagnostic records remain
ignored beside the fresh outputs; no raw evidence is committed.

The normal pinned Creusot solver slices remain five seconds/1000 MB, depth six;
Kani retains its normal 90-second per-harness cap. No timeout is accepted and no
admission rule is weakened. The new controls are staged mutations only.

Reproduce from the frozen source with:

```sh
python3 -m unittest discover -s verification/tools -p 'test_slab_embedding*.py'
python3 -m unittest discover -s verification/tools -p 'test_creusot_model_control.py'
python3 -m unittest discover -s verification/tools -p 'test_creusot_dispatch.py'
python3 verification/tools/slab_embedding.py all
python3 verification/tools/creusot.py run --scope claim-chain
python3 verification/tools/creusot.py run --control claim-chain-first-one-model
python3 verification/tools/creusot.py run --control claim-chain-first-two-model
```

The focused source/control/dispatch suite passed 41 tests before qualification.
Documentation validation passed 1,755 local links in 276 Markdown files;
research indexes are current.
All run output stays ignored under `verification/tmp/`; no generated evidence
is committed. The [slab scope](slab-embedding-batch8.md) and
[claim-chain scope](claim-chain-batch8.md) retain their historical qualification
identities and downstream boundaries.
