# SharedCell selected on actual main

Actual-main SharedCell on selected Inline4 plus fused access passes canonical
ordinary builds, matched full Heavy16, native protection, five lifecycle checks
for each artifact, and independent source/raw audits. It saves **4,185,422,212
complete instructions (0.66904558%)** against the preceding selected-access
control. The isolated component record remains in
[notes-shared-cell.md](component-notes.md); its dense
baseline and savings are separate and must not be added to this combined result.

| Complete Heavy16 metric | Selected-access | Main with SharedCell |
| --- | ---: | ---: |
| Instructions / rounds | 625,581,024,473 / 104 | 621,395,602,261 / 103 |
| Admission p50 / p95 / max, seconds | 44.4 / 53.4 / 57.0 | 43.2 / 53.4 / 57.0 |
| Root receipt p50 / p95 / max, seconds | 46.2 / 54.6 / 58.2 | 44.4 / 54.6 / 58.2 |
| Physical calls | 3,055 | 3,083 |
| Heap page fees, instructions | 70,404,160,000 | 71,525,280,000 |
| Fleet grown stable bytes | 295,501,824 | 293,273,600 |
| Fleet grown heap bytes | 269,484,032 | 269,484,032 |

Both medians improve and p95/max remain equal. Calls rise 28 and exported heap
fees rise 1,121,120,000 instructions, already included in complete cost. The
remaining cost falls 5,306,542,212 instructions and includes stable API/page
effects and other execution, not just computation. Actual stable API counts and
repeat-page counts are unavailable from these ordinary artifacts. Grown memory
is logical capacity. Whole-entry maxima are 509,107,080 for `reactor_turn`,
508,388,101 for `timer_executor`, and 148,585,013 for receive; the unchanged
cooperative 500M body budget excludes some wrapper/finalization work.

The workload and verified work match: 16 canisters; 30 arrival rounds at
1,000 roots/s; 600-ms rounds; batch 1,024; concurrency 4,096; 40 callbacks;
1.9-MB batches; 18,000 roots plus 1,200 children; 594,000 steps; 202,800 attempts;
180,000 endpoint messages; 360,000 frames; 27,600 dispatches; 1,024 verified
canonical blocks. No rejection, trap, reoffer or replicated error occurs.
Complete cost includes normal maintenance. Admission latency covers 19,200
workflows; receipt latency covers 18,000 roots and excludes ingress queuing.

The frozen identity is dirty main based on
`9f682180a54006e7e9b673eae8a1305fadd6749c`, with explicit SharedCell integration
preserving Inline4/fused access. All 600 stable and 668 native declared inputs
and 18 outputs each pass archive/current-source guards. The archives identify
the measured source, not a clean HEAD or the whole prebuild dirty git state.
Collections README SHA is
`7cc80ed9f2ac010cf1be705c4cf188e03a3fb835a2ecd4e5a74945ce3e6fd180`;
stable README remains
`5b744219bc575a66f8b0efbef098c15b18d4e3ad9687251067394e3bdd0c5b3f`.

Stable Wasm is
`ac3f0441f37a7a6368b07fe6305248dc8c94c420084d72c2229db3ede3f7fba9`;
native Wasm is
`df1f914f6b33932ef5354b1e86da765d21f5bcc5f797b8fa1b0317c4cfa89f52`.
Both have ordinary features `[]`, canonical checksum freshness/pinned compiler
and unchanged public Wire. Pinned PocketIC `1fc9e6f5…`, API 42653, generation
`server-generation-20261020T2256` supplies both runs; generation time is not a
port. The primary control is selected-access's successful `heavy16-retry1`.

Native was actually rebuilt/rerun: **105,264,785,076 instructions / 49 rounds**
and every accepted primary/complete/tail/function/cycle/work/latency/call/memory
vector matches. Admission remains 4.8 / 11.4 / 18.6 seconds, receipt 4.8 / 12.6 /
19.2 seconds, calls 2,434, heap fees 61,367,040,000, heap 269,484,032 bytes and
stable zero. The previously accepted historical +50,045-instruction difference
from 105,264,735,031 is preserved; SharedCell adds zero versus current control.

SDK 176 tests/docs, RRts 187 and state-contract 19 pass with zero failed/ignored;
both intended negative fixtures reject. Both actual artifacts pass canonical
lifecycle 5/5 with the unchanged `afa72033…` runner. Independent review verifies
46,976 stable and 44,272 native raw rows, all hashes/page equations, exact work,
drain, source and lifecycle checks.

[receipt.json](receipt.json) pins the source, commands and evidence. The compact
[full report](../../../rrt/tmp/stable-round5/selected-shared-cell/report.md) and
raw/build evidence remain in `rrt/tmp/stable-round5/selected-shared-cell/`.
No large artifacts are copied into this research directory. Source guards and
target leases are released; this note adds no production change or commit.
