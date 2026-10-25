# Independent review: selected SharedCell combination

**PASS.** The actual-main SharedCell+Inline4+fused artifact qualifies independently of
the isolated SharedCell prototype. Frozen inputs were a dirty snapshot based on
`9f682180a54006e7e9b673eae8a1305fadd6749c`; the archived compiled closure is authoritative,
not an assertion that every working-tree file was frozen.

| Complete Heavy16 | Previous selected | SharedCell combination |
| --- | ---: | ---: |
| Replicated instructions | 625,581,024,473 | 621,395,602,261 |
| Complete rounds | 104 | 103 |
| Admission p50/p95/max, seconds | 44.4 / 53.4 / 57.0 | 43.2 / 53.4 / 57.0 |
| Receipt p50/p95/max, seconds | 46.2 / 54.6 / 58.2 | 44.4 / 54.6 / 58.2 |
| Heap page charges, instructions | 70,404,160,000 | 71,525,280,000 |
| Physical calls | 3,055 | 3,083 |
| Grown stable bytes | 295,501,824 | 293,273,600 |

The saving is **4,185,422,212 instructions (0.66904558%)**. Heap charges rise
1,121,120,000; the remaining reduction is 5,306,542,212, not a pure CPU measurement.
Grown heap stays 269,484,032 bytes. Maximum complete `reactor_turn`, timer executor
and receive entries are 509,107,080 / 508,388,101 / 148,585,013 instructions;
wrapper totals include finalization, and the 500M controller budget remains soft.

Independent local verification rehashed all **600 stable / 668 native** archived
source payloads against manifests and current compiled bytes, plus 18 outputs each.
Ordinary features are empty and public Wire bytes match. Seven application graphs
and 53 non-artifact launch/harness pins match the accepted controls. The Inline4
production diff only exposes the existing loan acquisition to SharedCell; its
inline/overflow bookkeeping remains intact.

All **46,976 stable / 44,272 native** raw rows were decompressed and checked against
compressed/raw hashes, per-function sums and the heap-page equation. The stable
26,986 replicated entries include the ordinary tail's 3 entries / 2,509,859 instructions.
Exact work is unchanged: 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint messages, 360,000 frames and 27,600 blocks; 1,024 canonical blocks
are verified. All final queues, waits, physical calls and reclamation drain; retry
bytes match, with no workload traps, errors, rejected ingress or reoffered frames.
Callback labels are matched by roles: table 877 has 3,083 receive + 843 turn callbacks;
table 893 has 381 executor callbacks.

The new native artifact exactly matches accepted native **105,264,785,076 / 49** in
primary/complete/tail/function/cycle/page/memory/call and both latency vectors.
This does not erase the previously reported historical native +50,045 instructions.
Same-artifact canonical lifecycle checks pass **5/5 each** (620 / 688 references).
The original runner bytes match `afa7203340c9f97a8bb7f2bf9c72795db0a04fd7215b34d0aeb717101ae6a31b`;
the isolated prototype's output-runner adjustment is not reused here.
Native logs independently total SDK 176, RRts 187 and state-contract 19, all zero
failed/ignored; the two intended negative fixtures remain separate compile failures.

| Exact evidence | SHA256 |
| --- | --- |
| [Stable Wasm](../../../rrt/tmp/stable-round5/selected-shared-cell/build/reactor_cell.wasm) | `ac3f0441f37a7a6368b07fe6305248dc8c94c420084d72c2229db3ede3f7fba9` |
| [Stable result](../../../rrt/tmp/stable-round5/selected-shared-cell/heavy16/heavy-sustained-30rounds-1000rps-16can-same-600ms-500000000-concurrency4096-batches1024-bytes1900000-callbacks40-ac3f0441-native-trace-complete-pic1fc9e6f5-rounddefault-nddefault.json) | `c7a6c0ba18352781b30898065dd8ece6d683b26fe4cc43107d058e7d83109794` |
| [Stable lifecycle result](../../../rrt/tmp/stable-round5/selected-shared-cell/lifecycle/result.json) | `757150985bceaf18277dc8d775435867f1e47547579d399ebb9f321aaf4e2543` |
| [Native Wasm](../../../rrt/tmp/stable-round5/selected-shared-cell/native/build/reactor_cell.wasm) | `df1f914f6b33932ef5354b1e86da765d21f5bcc5f797b8fa1b0317c4cfa89f52` |
| [Native result](../../../rrt/tmp/stable-round5/selected-shared-cell/native/heavy16/heavy-sustained-30rounds-1000rps-16can-same-600ms-500000000-concurrency4096-batches1024-bytes1900000-callbacks40-df1f914f-native-trace-complete-pic1fc9e6f5-rounddefault-nddefault.json) | `10bd2230f7e1e8d7283b151e7cec637957421432e4ae647c7238764491fc6db2` |
| [Native lifecycle result](../../../rrt/tmp/stable-round5/selected-shared-cell/native/lifecycle/result.json) | `41ed88edcc9c1716e8067ee585e851f010a09ff9a29c809bf5af13b972bbaea8` |

Both full runs use API 42653, generation `server-generation-20261020T2256`, measured
PocketIC 16.1 binary `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
Finished replicated entries exclude aborted DTS attempts and scheduler-only accounting.
Viewer page charges describe native heap, not stable API counts or stable first-read
eligibility. Grown bytes are capacity, not live payload or resident RAM. No current
cost share is inferred from the early 32-turn diagnostic, and no new experiment is claimed.
