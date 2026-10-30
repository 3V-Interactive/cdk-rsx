# Codegen result

Reject the generated direct fixed-write / `Builder::from_initialized` runtime
candidate for selection. Its source and native/artifact checks pass, and the
target encoder becomes smaller, but complete Heavy16 costs increase.
The isolated `SCALAR_OFFSETS` API remains a separate prerequisite for the receive
lane and is not rejected by this result.

The frozen pair is factory `f60ed8b8` / SDK `08d68794`, installed Wasm
`6d0df8b1120ad37b48c8c157aa54bdac124118d20459979c1d0887fd327f1066`.
[Canonical integrity](codegen-canonical-review.json) rehashes all 996 archived
source files and 24 outer-manifest outputs. Only the reviewed derive, builder
and message-test sources differ from the fresh control. Installed size increases
674 bytes, from 3,649,180 to 3,649,854 (+0.01847%). The independent source review
also rehashes all 429 SDK files in the passing native-test manifest.

[Exact WABT](codegen-command-encoder-static-review.json) confirms the
`CommandMessageArgs::encode_into` body shrinks from 743 to 508 bytes. The control's
zero stores covering fixed bytes 1–35 disappear, and five `slice_index_fail`
calls disappear. Payload helper calls increase from one to two through outlining,
so total direct calls fall from six to two. Full field/output preflight remains.
These are compiled-code observations, not proof of lower complete runtime cost.

[The independent complete raw audit](codegen-raw-audit.json) verifies all 1,648
shards and 44,252 rows with zero cycle residual.
[Matched comparison](codegen-matched-comparison.json) establishes:

| Complete finished replicated measure | Candidate | Change |
| --- | ---: | ---: |
| Instructions | 82,318,369,464 | +1,530,000 / +0.00185867% |
| Included page instructions | 42,200,160,000 | 0 |
| Cycles | 344,422,897,928 | +3,060,000 / +0.00088845% |

The entire instruction increase belongs to the timer executor's non-page
remainder. All accessed/dirty events, 25,073 physical entries, exact completed
work, calls, request/reply bytes, captured configuration, 29.4-second model time,
all latency summaries and grown Wasm/stable capacity match. Cycle growth is
exactly twice instruction growth under the captured unchanged fees.
The extra outlined helper is a plausible contributor; no candidate instruction
profile establishes that causal attribution, so this review leaves it unproven.
