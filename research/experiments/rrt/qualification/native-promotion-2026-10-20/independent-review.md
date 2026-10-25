# Independent promotion review

**Verdict: PASS for the frozen artifacts and gates below, 20 October 2026.**
Source and documentation review found no unresolved blocker in the promoted
allocator/module boundary, typed startup guard, registered teardown or scoped
service model. This review independently checked the original live artifacts and
receipts before their executable bytes were omitted from the committed packets.

| Evidence | Independent checks |
| --- | --- |
| [SDK3](sdk-and-lifecycle/results/sdk/result.json), source `3d8ca030` | Each artifact's 242 archived input records match its manifest and committed Git bytes; all 14 outputs verify. The three scenarios cover populated/nested KEEP, child removal, a normal native reply, ingress-trap rollback and fresh post-KEEP work. |
| [Arena4](sdk-and-lifecycle/results/arena/result.json), source `4318e9da` | Four source-built feature variants; 13 checks. The incompatible variant adds a real persisted field. The late trap follows child conversion, restores usable old state, and successful conversion preserves the exact saved native buffer addresses and payloads. |
| [Callback](sdk-and-lifecycle/results/callback/actual-ic.json), source `4318e9da` | Eleven checks plus logs identifying one Reactor, one native-mapper and two handler traps in real awaited callbacks. Saved uncertain requests remain unchanged; physical permits return and explicit reconciliation precedes drained KEEP. |
| [Timer](sdk-and-lifecycle/results/timer/actual-ic.json), same callback artifact | Five checks: physical deadline cancellation/rearm, no empty global timer in the bounded canceled trace, and once/repeated/serial cancellation preserving live-call lifetime. Logs distinguish one real `timer_executor`/`poll_all` trap from its one terminal rejection echo. |

All five runtime build variants share the same 508-record source archive, which
matches their manifests and frozen Git bytes. All 17 outputs per variant, feature
selections, typed catalog metadata, runner/collector hashes and the actual pinned
PocketIC binary hash `1fc9e6f5…` verify. These gates do not establish arbitrary
Rust ABI compatibility or restoration of unresolved asynchronous work.

## Heavy16 and composed application

The [Heavy16 receipt](heavy16/receipt.json) binds Wasm
`c3346bd1f09908392f59d76fb5b38f81473df6252c66237902320a44728ac328`.
All **507 canonical build inputs** match commit
`cacbc0354c59c25b2ede707e8cf46f26a15d9705` exactly, without source exceptions.
The **two separate packaging tool records** are outside that compile archive;
their bytes match later commit `ceb72ff5` and its mainline copy `0ae9983c`.
All 18 live output hashes, including the five subsequently omitted executables,
were independently verified.

An independent in-line Python calculation, separate from the promoted JavaScript
auditor, checked all 16 compressed/raw trace hashes and **44,272 unique rows**:
ordered nonoverlapping 64-KiB ranges, memory bounds, dirty subsets, and the exact
`80,000 × (accessed + dirty)` formula. Per-canister primary/completed sums match
the saved indexes, with zero errors. Seven workflow graph hashes match the
original qualified `af2eb51d` control archive; matched settings, exact work,
drained queues/permits and all sixteen final certified tips of 1724 also verify.

The complete total is **107,757,066,864 instructions**, including
**63,962,320,000** page instructions. It includes the normal publication tail:
48 primary rounds plus one tail round and 2,029,918 tail instructions.
The result is **8.974068% fewer instructions** than the independently qualified
Motoko `d2a3e491` result of 118,380,625,057, with the same 49 complete rounds.
Reported admission-to-completion p50/p95/max is **4.8/11.4/18.6 seconds**;
fleet Wasm capacity is **269,484,032 bytes (257 MiB)**.
The [five composed lifecycle checks](heavy16/fourcans-lifecycle/result.json)
pass on this same Wasm, including pending-work KEEP refusal and original-wait
continuation before drained KEEP.

Both the strict live audit replay and committed `--archived-metadata` replay
reproduce the original accounting fields. The latter explicitly reports five
absent executables; it validates their metadata, not their omitted bytes.

## Limits

This is one frozen workload run, with separate scoped lifecycle evidence.
Finished replicated traces include maintenance and page charges once; they omit
aborted DTS attempts and scheduler-only costs. The page-subtracted remainder is
not pure CPU. Latencies use the guarded harness's admission clock, simulated IC
time is not mainnet throughput, and grown capacity is not live allocation or RSS.
The original auditor was preserved by source/hash but was not itself in the old
launch's before/after guard; future launchers add that guard without changing the
historical receipt. No new build or IC run was needed for this review.
