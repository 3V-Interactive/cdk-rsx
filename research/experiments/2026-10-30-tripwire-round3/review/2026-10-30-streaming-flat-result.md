# Boxed streaming result

Reject the boxed/outlined multipart candidate. It restores the original common
call allocation and removes the scratch frame from contiguous submission, but
complete Heavy16 instructions and cycles still increase. No multipart Call API
or streaming runtime belongs in the selected receive/state-copy composition.

The frozen pair is factory `403ef79b` / SDK `87586913`, installed Wasm
`6954751d95f62329589b8d2269182847872823e55bee997b11ee585e42ec8963`.
[Canonical audit](streaming-flat-canonical-review.json) verifies 997 source
payloads and 24 outputs. Installed size is 3,652,681 bytes, +3,501 (+0.0959394%).
Source/native checks and [deployed layout proof](streaming-flat-wasm-review.json)
remain successful: ordinary `into_future` again requests 160 bytes, the Takt
driver and controller frames return to 432/352 bytes, and the 4,096-byte scratch
is outlined behind the Parts branch. The Tripwire transport frame remains 672
bytes versus control's 512. Those fixes are real; they do not establish a net
runtime saving.

[Independent raw audit](streaming-flat-raw-audit.json) rehashes all 1,648 shards,
44,252 entries, source/output closures and cycle accounting with zero residual.
[Matched comparison](streaming-flat-matched-comparison.json) establishes:

| Complete finished replicated measure | Candidate | Change |
| --- | ---: | ---: |
| Instructions | 82,418,562,791 | +101,723,327 / +0.123575% |
| Included page instructions | 42,189,600,000 | -10,560,000 |
| Other I by subtraction | 40,228,962,791 | +112,283,327 |
| Cycles | 344,623,284,582 | +203,446,654 / +0.0590694% |

The timer executor saves 24,960,000 page I but adds 112,262,798 non-page I.
Transport replies add 9,920,000 page I and receive adds 3,520,000; smaller timer
changes complete the page ledger. The candidate has 60 fewer first accesses and
72 fewer first dirtyings overall. Exact faulting objects and dynamic append
counts are unprofiled, so the remaining increase is not assigned wholly to a
particular Box, descriptor pass or API fee.

Work, physical entries, calls/bytes, captured configuration, 29.4-second model
time, all latency summaries and grown Wasm/stable capacity match exactly.
Cycle increase is twice instruction increase. Ordinary Wire/RRts cost guards
are unnecessary for selecting this rejected variant; no shared Call replacement
is selected, and no broader engine performance claim is made.
