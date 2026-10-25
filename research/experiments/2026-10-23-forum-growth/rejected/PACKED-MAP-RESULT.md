# Rejected packed Map — 23 October 2026

Reject [variant](../manifests/02-artifacts-candidate-02.json.gz)
`12f373db42b21d53473090b8715b8e476c5b9554`, Wasm SHA-256
`563d31e2998f34df467fc29bf288bf745f335449bf72e5d209f20bcc1177b280`.
It combines 64-byte Map records with joint-query changes; the
[baseline](../manifests/00-artifacts-baseline-final.json.gz)
is `98c2773811655e721bf55aac9c672b1a5f17670e`, Wasm
`75a8a13018017553e3ecabaf837928e97013aa0eaec804c46514e0bd5886c8ab`.

Mean complete-instruction changes; primary rows have 16 samples.

| Operation | Large | Small | Supplemental |
| --- | ---: | ---: | ---: |
| Submit | +3.9555% | +1.078707% | −0.2182115% |
| Report retry | +1.0414% | — | — |
| Resolve | +1.2806% | +4.602686% | −0.92185% |
| Resolution retry | +1.2448% | +14.265644% | −0.83163% |
| Review | +0.9136% | — | — |
| Queue/signals | 0% | — | — |

[Large](../forum/rejected-packing-large.json.gz) submission rises
1,769,081.75 → 1,839,057, including +70,000 page fees. Large now records
`PASS`, including lifecycle checks. Small and
[2,304-admission supplemental](../INDEX.json)
runs pass; 2,296 ordinary supplemental admissions improve only 0.2189743%.
Those weak gains do not justify the ordinary Large regression.

[Small](../INDEX.json) resolution adds
59,998 instructions: +60,000 fees and −2 non-page remainder.
[Resolution retries](../execution-ledgers.jsonl.gz)
add exactly 80,000 fees/instructions; their non-page remainder stays
10,787.875. That remainder includes APIs, copies and Wasm execution, not
isolated CPU work.

Native tests cover the 100,000-report cap; actual supplemental coverage is
2,304 admissions, with generic rollback/KEEP. A 64-byte record does not prove
better physical footprint or locality. Restore the original 80-byte Map and
retain SDK/joint-caller changes; no further packing, chunk or allocator
candidates are selected.

Links above point to retained portable results/manifests or projected execution ledgers. Original author bytes and original local evidence identities remain in INDEX.json.
