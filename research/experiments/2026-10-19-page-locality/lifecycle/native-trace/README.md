# Native trace of the SDK regression

The extra instruction cost of rejected `f1244b00` is directly accounted for by **additional accessed and dirty runtime regions** in these three normal typed calls. Non-page instructions fall slightly. This narrows the fix to allocation placement; it does not qualify a replacement allocator.

| 100k populated call | Extra accessed regions | Extra dirty regions | Page instructions Δ | Other instructions Δ | Total instructions Δ |
|---|---|---|---:|---:|---:|
| Retained preview | 33, 34, 255 | 33, 34, 255 | +480,000 | −644 | +479,356 |
| Stable transfer | 33, 34, 35, 255 | 33, 34, 35, 255 | +640,000 | −856 | +639,144 |
| Stable preview | 33, 34, 35, 255 | 33, 34, 35, 255 | +640,000 | −668 | +639,332 |

These are actual complete-entry native memory traces from the same custom PocketIC binary as the matched SDK screen. Its existing calibration pins a first access and first dirty charge of 80,000 instructions per 64 KiB region; the measured native page-instruction field equals `80,000 × (accessed count + dirty count)` for every selected entry. Page instructions are already included in the total. The displayed other-instruction difference is the difference of those measured residuals, not an assumed no-op subtraction or cycle conversion.

Regions 33–35 span 2 MiB + 64 KiB through 2 MiB + 256 KiB. Region 255 is the final 64 KiB below the protected 16 MiB bootstrap. The candidate source reserves its first small-allocation metadata bank at that lower arena tail. These address sets identify touched regions; they do not identify each byte access, each size class, or the phase before/after application decoding. Retained persistent-region sets are identical in the selected preview, and no previously accessed/dirty region disappears.

No guest was rebuilt or instrumented for this trace. The existing original SDK screen observer Wasms and typed inputs were reused by exact hashes. The host probe copies the existing population/model/case helpers, verifies all 210,000 records, restores the populated snapshot, and sends the same untimed no-op. Only then does it enable native tracing, execute the selected call and stop tracing before any observer/state query. The recorder is append-only: the probe archives complete before/after responses and selects the sequence-number delta.

Each selected call runs from the same restored state with tracing off and on. Both exactly reproduce the historical whole instructions, cycles, replies and before/after state; off/on memory is also identical. All 78 source/artifact/runner/server inputs remain unchanged. Both private servers were terminated. The official typed PocketIC client owns canister operations; a small host-only HTTP adapter invokes the three custom trace controls using the official RawCanisterId encoding. There is no production SDK hook.

[Paired native entries](comparison.json), [control](baseline.json), [candidate](candidate.json), [provenance](qualification.json), and exact HTTP responses ([control](baseline-http.json.gz), [candidate](candidate-http.json.gz)) preserve the evidence. The [host helper](../trace-runner/src/main.rs) is pinned by commit `f68ad68b`; it takes `ARCHIVE OUTPUT SERVER`, where ARCHIVE is a qualified SDK screen with the expected original/observed Wasms and historical results. Raw files and the frozen executable remain under `rrt/tmp/perf-round9/sdk-screen/native-trace/`.
