# Heavy16 runtime qualification packet, 2026-10-26

All six matched before/after arms passed the complete workload and trace audit.
The campaign receipt identifies each artifact, frozen source, hash contract,
finished replicated instruction count, audit and simulated completion time.
The maintained comparison report is `research/benchmarks/heavy16/bench-2026-10-26-hash-transition.md`.

Comparisons are within each implementation family. Independent PocketIC jobs
and builds overlapped, so host wall latency and throughput are diagnostic only.
All runs use the frozen PocketIC SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Every arm completed the same 19,200 workflows, 594,000 steps, 202,800 attempts,
180,000 endpoint messages, 27,600 dispatches and 360,000 Wire items, with no
rejections, reoffers or traps. The audits verify 1,024 canonical blocks and all
16 final certification cursors at 1,724. All owned servers closed; Cargo was released.

The HRRT baseline is source `4e732ecd` plus the same required bounded-reply
facade and SDK hot-control placement prerequisites used by the candidate.
`hrrt-baseline-artifact.json` verifies all seven prerequisite source files are
byte-identical between the two roots. The source review, layout rejection test,
four focused native guard tests and two actual install/callback smokes are
included. The original `563df117` artifact failed initialization because its
active statics overlapped SDK executor control storage; it is retained as a
failure record and excluded from performance comparisons. HRRT has no supported
Store, persistence or upgrade contract, and reports no root/queue latency samples.

Both complete HRRT runtime captures passed their original source guards. The
launch-pinned auditor initially rejected the deliberately absent heap
`queuedRequests` field. The revised verifier requires that field to be absent
for heap and zero for durable state. It verifies the unchanged recorded auditor
path and SHA against the original launch/source guard and separately records
its own SHA. Original launch, process, raw result and failure records were not
rewritten, and no runtime run was repeated. See `hrrt-audit-revision-receipt.json`.

`index.json` hashes every packet file. The two gzip archives contain complete,
byte-verified HRRT source closures. Build manifests and launch/process records
preserve the original absolute capture paths. Full traces and results remain at
the campaign paths; large traces use the recorded RAM aliases. This packet
contains no native executables, Wasm artifacts, full trace copies or PIC state.
