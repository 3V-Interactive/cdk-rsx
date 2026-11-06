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

## Qualification and staging audit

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

All four controls pass the final registry's source/staged/tool/receipt,
independent complete-inventory and diagnostic gates. Logical controls require
exactly one designated open leaf; every support/imported goal closes. Each run
refreshes the existing seven comparison/count producer/control suites.

The final source restores every positive Rust input byte to `e310472d`.
An independent canonical default-staging audit at `ae3ad000` reproduces all
33 recorded staged files byte-for-byte and verifies 45 unchanged other proof,
pin and runner inputs plus authenticated binaries/configuration. The sole input
delta is `creusot.py`'s control registry: removing that assignment makes the
entire runner AST identical. The 197 independently printed checked goal sets
also match the current wrong-count control translation; the selected scope
remains 23 reports/144 goals. Audit ID:
`claim-chain-default-stage-bj7la3es`. This is a staging/inventory audit, **not a
new positive SMT run at `ae3ad000`**.

The unchanged 20 original-derived theories/25 unproved goals remain explicitly
isolated. This lane does not replay the whole historical core or add overlapping
counts to it. All 540 verification-tool tests passed at the positive source;
61 focused report/control/dispatch/audit tests pass at the final registry source.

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
negative drafts left two open leaves and were refused, so the final controls
target existing modular consumer/frame contracts. A discarded redundant
free-cell postcondition experiment at `a655f14e` left one old rounding leaf and
one caller leaf open (`creusot-20261106T001128Z-d4c2e70e`); it is unqualified and
the final Rust sources were restored exactly to the accepted positive source.
No validator, solver limit or diagnostic policy was weakened.

Reproduce the positive at its frozen source with
`python3 verification/tools/creusot.py run --scope claim-chain`; run each final
control with `creusot.py run --control NAME`. The three logical names are
`claim-chain-run-model`, `claim-chain-free-model` and
`claim-chain-success-model`; the existing body control is
`claim-completeness-erasure`.

No SDK implementation, layout, instruction path, proof-tool pin or upgrade
policy changed. Migration remains one synchronous upgrade, potentially spanning
many DTS rounds; no continuation messages or migration-denial machinery is added.
No new performance measurement is claimed. Generated outputs stay ignored for
integration review and cleanup; no evidence is committed.
