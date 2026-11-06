# Chainable committed Runtime claims (batch 8 B8-2)

The actual `Pool::claim` execution now has a Runtime-only contract combining
committed-fit success with the metadata effects needed by another allocation.
A real owning caller initializes one image, claims twice, derives the second
fit from the first call's frame, releases the first run and rejoins its original
loans. It supplies no independent second-fit premise and does not conjoin two
separately proved views of one call.

## Contract and consumer

The [specialized actual body](../../proofs/page-pool/creusot/claim_completeness.rs)
is checked against the complete
[SDK method](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs#L302)
with strict `--erasure-check=error`. Its preconditions remain well-formed config,
physical binding/readiness, saved validity, Runtime ownership and an aligned,
representable, entirely free committed interval. The same result guarantees:

- `Ok` with the requested positive count, reserved-prefix/start/end/alignment
  bounds and unchanged page count;
- saved-valid post-state, an exact returned Runtime run and original freeness;
- pointwise owner/head/end effects, framing other runs and free intervals;
- unchanged config, current/ultimate backing and control/byte identity frames,
  plus physical binding/readiness needed to rejoin the caller's permissions.

The [Runtime wrapper](../../proofs/page-pool/creusot/claim.rs) forwards the
chainable metadata guarantees. Its
[owning consumer](../../proofs/page-pool/creusot/resource_admission.rs)
constructs a real three-page Vec image, separates root `[0,512)`, metadata
`[512,65536)` and payload permissions, and retains a live independent root loan.
Checked initialization establishes two free committed pages. After the first
one-page claim, the exact owner frame proves that the other page remains free;
checked candidate admission derives the second fit. After the second claim,
checked scalar/alignment/singleton cutpoints reconstruct the first exact run.
The actual checked release producer frees that run, preserves the second exact
run, and an existing metadata frame reconnects the physical state before all
loans return to their original owner. The owning witness observes the returned
count/bounds and unchanged root byte.

This replaces the active specialized view's former generic non-Control premise
with Runtime ownership. The [batch-7 generic success result](claim-completeness-batch7.md)
remains historical at its recorded source. It is not fresh Store completeness
coverage. The ordinary general claim view retains its separate Store/effect
contract; this lane adds no Store zeroing or payload-handoff theorem.

## Initial qualification and staging audit

Positive proof source: `e310472d928bee6407e08fac8a508526a7f6d5db`.
Final control-registry source: `ae3ad0009fb2bfd688640a0aa0cbb4e392346a61`.
SDK is unchanged at `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.
Creusot `65349025c67e69fcd7479f1f420fa5904f69bc27`, immutable Nix wrapper
`6jsb7a72jzazhdgzpil4sh0w75lk8a70-creusot-wrapped`, corrected pinned Kani
comparison/count producers and normal five-second/1000-MB/depth-six policy
remain unchanged.

| Result | Output ID | Checked population |
| --- | --- | --- |
| Positive at `e310472d` | `creusot-20261105T234439Z-186c880d` | 23 reports /144 main-and-imported goals /665 closed leaves |
| Wrong returned count | `creusot-20261106T002058Z-d1893c15` | 2 reports /7 goals /14 closed leaves /1 designated open |
| Wrong outside-run owner frame | `creusot-20261106T002453Z-c8ac258b` | 2 reports /3 goals /20 closed leaves /1 designated open |
| False exhaustion/success observation | `creusot-20261106T002826Z-6932fe70` | 2 reports /7 goals /12 closed leaves /1 designated open |
| Actual claim-body mutation | `creusot-20261106T003042Z-0b42af59` | Exact designated strict-erasure compiler rejection; no SMT claim |

All four initial controls passed that registry's source/staged/tool/receipt,
independent complete-inventory and diagnostic gates. Logical controls require
exactly one designated open leaf; every support/imported goal closes. Each run
refreshes the existing seven comparison/count producer/control suites.

At that initial checkpoint, the final source restored every positive Rust input byte to `e310472d`.
An independent canonical default-staging audit at `ae3ad000` reproduced all
33 recorded staged files byte-for-byte and verifies 45 unchanged other proof,
pin and runner inputs plus authenticated binaries/configuration. The sole input
delta is `creusot.py`'s control registry: removing that assignment makes the
entire runner AST identical. The 197 independently printed checked goal sets
also matched its wrong-count control translation; the selected scope
remains 23 reports/144 goals. Audit ID:
`claim-chain-default-stage-bj7la3es`. This is a staging/inventory audit, **not a
new positive SMT run at `ae3ad000`**.

The unchanged 20 original-derived theories/25 unproved goals remain explicitly
isolated. This lane does not replay the whole historical core or add overlapping
counts to it. All 540 verification-tool tests passed at the positive source;
61 focused report/control/dispatch/audit tests pass at the final registry source.

## Owning-chain nonvacuity follow-up

At frozen source `fb091872053c822f7ac74cd674c33e61c294c76d`, unchanged SDK16,
`claim-chain-internal-model` inserts a false `first.start == second.start`
assertion **inside the constructed owning caller, after `drop(whole)`**. Both
actual claims, exact release, root/metadata checks and every original loan
rejoin precede the false assertion. No original fact, premise or exported
contract is replaced. The real three-page construction therefore receives its
own internal nonvacuity check, in addition to the historical outer controls.

The proof-side other-page expression is now `3usize - first.start`, checked
under the retained fact that the first start is one or two. It selects the same
other committed page without duplicating the entire continuation across a
program branch. The second fit still follows from the first call's free frame;
no independent fit premise or new trusted leaf is added.

| Fresh check | Output ID | Result |
| --- | --- | --- |
| Affected positive scope | `creusot-20261106T021432Z-57888d70` | 23 reports /144 independently inventoried main-and-imported goals /671 closed leaves |
| Internal owning-chain negative | `creusot-20261106T020858Z-9ab717cb` | 1 complete owning-caller report /46 goals /280 closed leaves /exactly 1 designated open leaf; all 45 imports close |
| Actual claim-body mutation | `creusot-20261106T021855Z-0ebee398` | Exact designated strict-erasure compiler rejection; no SMT claim |

The unchanged normal solver limits, source/staged/tool/receipt gates and complete
fresh inventories apply. Each run refreshes its seven imported comparison/count
producer/control suites. All 62 focused report/control/dispatch/audit tests pass.
The new placement regression requires the false assertion to follow the second
claim, release and full loan rejoin, and preserves every original statement.
The earlier `e310472d`/`ae3ad000` qualifications above retain their identities;
they are not relabeled as this replay.

An exhaustive **byte-for-byte** comparison of all 217 freshly printed theories
with the read-only `af6f967362a299ec973c89d5b7cfaec813c1a678` translation
`creusot-20261106T020426Z-48876649` finds exactly one changed checked theory:

- `page_pool/proof/provider/resource_admission/committed_claim_borrowed_image.why`

All 196 other checked theories and all 20 original-derived theories are
identical, without normalization. No theory is new or removed; all 197 complete
checked goal sets match, as do SDK and pinned binary/configuration identities.
The sole changed theory belongs to the freshly closed 23-report scope. Audit
`claim-chain-theory-comparison.json` remains ignored in the positive output.
This comparison does not claim a fresh full-core SMT run; the independent
core checkpoint has its own qualification.

## Boundaries and development findings

The generic producer requires the named proof-side `ResourceBacking` laws and
physical-state hypotheses. Its real seed uses fixed `BorrowedBacking`, not
production `VecBacking`, `VecBounds` or `WasmBacking` admission. Existing
raw-pointer read/write and provider primitive specifications, standard-library
permission/Vec contracts, compiler and pinned verifier remain the trust boundary;
no trusted whole algorithm or new trusted primitive was added. This is conditional
native64 little-endian partial correctness. Local search progress does not close
all imported scan/callback termination or establish a universal event trace.

The consumer is a quiescent metadata chain. It issues no application payload
loan and proves neither `RuntimePages` payload-token transport nor arbitrary
provider growth, native relocation or one Wasm world authority. Its fixed
three-page construction is a nonvacuity witness, not universal built-in-provider
or arbitrary sparse-image admission.

Early literal-discriminant/Snapshot syntax attempts were rejected by the pinned
frontend and corrected locally. At `01758b6a`, the producer closed 208 leaves
but the owning caller left six open; checked scalar/singleton cutpoints and the
existing metadata frame closed them without a new assumption. Branch-heavy
negative drafts left two open leaves and were refused, so the initial controls
targeted modular consumer/frame contracts. The follow-up above closes the
constructed caller itself after removing its proof-side selector branch. A discarded redundant
free-cell postcondition experiment at `a655f14e` left one old rounding leaf and
one caller leaf open (`creusot-20261106T001128Z-d4c2e70e`); it is unqualified and
the final Rust sources were restored exactly to the accepted positive source.
No validator, solver limit or diagnostic policy was weakened.

Reproduce the positive at its frozen source with
`python3 verification/tools/creusot.py run --scope claim-chain`; run each final
control with `creusot.py run --control NAME`. The initial three logical names are
`claim-chain-run-model`, `claim-chain-free-model` and
`claim-chain-success-model`; the new internal name is
`claim-chain-internal-model`. The existing body control remains
`claim-completeness-erasure`.

No SDK implementation, layout, instruction path, proof-tool pin or upgrade
policy changed. Migration remains one synchronous upgrade, potentially spanning
many DTS rounds; no continuation messages or migration-denial machinery is added.
No new performance measurement is claimed. Generated outputs stay ignored for
integration review and cleanup; no evidence is committed.

## Per-start context follow-up

At clean factory `4663f3fcabc45cad504be22cb73739b2a5b97b64`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, two additional staged guards follow
`drop(whole)` inside the unchanged `committed_claim_borrowed_image` source.
They falsely identify the already-proved distinct first/second starts, guarded
separately by first start one and two. Both claims, release, every original
metadata/root frame and the full permission rejoin remain before the guard.
The earlier internal union control is preserved.

The fresh affected positive `creusot-20261106T040942Z-7f46aa98` closes 23 reports,
144 goals and 671 leaves. Each new negative has its complete 46-goal caller
report, all 45 imports closed, 281 closed leaves and exactly one designated
open leaf. Read-only replay locates each open at its injected post-rejoin
assertion. All 217 raw positive theories are byte-identical to the historical
`fb091872` positive above, with identical SDK/tool/configuration identities.
Each negative changes only the owning caller theory; 216 other theories match.

These guards probe cases admitted by the modular producer contract, which does
not export minimum-start/first-fit selection. The start-two probe does not
claim that the deterministic fresh native seed executes start two. Neither
probe proves satisfiability for every input in its bucket. Full commands,
placement checks, output IDs and the comparison boundary are recorded in the
[per-case control report](case-controls-batch8.md). No proof Rust, premise,
trusted contract, SDK code or solver cap changed.
