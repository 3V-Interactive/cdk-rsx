# Selected native heads with descriptor admission reuse

The isolated candidate `a44f211a` composes the selected NativeMap/Takt heads
(`f1a1804f`) with the independently qualified descriptor cache and startup
cleanup (`c12487e6`). Its populated SDK and full Fourcans screens preserve every
observed outcome and memory snapshot, but the independent complete-endpoint SDK
gate found material first-population regressions. Selection is held. Chat's
canonical artifacts are preserved; Chat execution and the Takt sixteen-case
actual-IC gate have not been started after that finding.

The [compact receipt](qualification/native-heads-descriptor-cache-2026-10-19/receipt.json)
indexes the preserved source, scripts, raw results and canonical artifacts in
one deduplicated packet. This is evidence for an unselected candidate.

Only three files differ from the selected base: Store `storage.rs`,
`module/actor.rs`, and `tests/write_descriptor_cache.rs`. The first two are
byte-identical to `c12487e6`; the test is byte-identical to `5388e6d2`. All other
494 tracked SDK/RRT crate files are identical to `f1a1804f`, including its unsafe
`Memory` authority boundary. The separate terminal-node experiment and const
hash experiment are absent.

This combines two implementation changes inspired by Motoko's cheaper native
record access: the selected heads already remove independent Cell resources,
while the cache reuses admitted descriptor facts between commands. It does not
copy Motoko's persistence model. Store still owns resource identities, exact
owning multiplicities, revisions and bounded retirement. Descriptor hits still
check dynamic identity, serial, state, owner and permission. The reusable cache
holds decoded descriptors rather than references into a write frame, and normal
command disposal finishes before the cache returns to Store. Startup drops only
this cache after the ordinary root drain; it leaves persisted state unchanged.
NativeMap publishes metadata through the same Store path after writing private
slots, so cache coherence is part of this composition review.

The native gate passed 86 tests in 129.938 seconds with 407 guarded inputs,
16 Cargo jobs, checksum freshness and content fingerprints. This includes
descriptor-cache layout/startup tests, cross-command descriptor behavior,
lifetimes/root admission, all ten focused NativeMap/IndirectMap tests and all
60 Takt tests. Each stage used the exclusively owned warm native target. Source
bytes were unchanged. These tests establish the narrow integration gate;
standalone cache or primitive lifecycle evidence is not represented as a new
combined actual-IC lifecycle qualification.

The early actual-IC SDK screen covers sizes 100 and 100,000, three trials,
96 rows, 288 intervals and 2,568 measured calls. Actions, outcomes, inspections,
operation counts and all reported population/empty/per-call memory snapshots
match the qualified controls exactly. Prepared canisters came from fresh
canonical builds with fresh native interfaces, and the immutable PocketIC-only
runner and instruction observer were reused only after their source hashes
matched the qualified screen. Build time was 39.591 seconds; the screen ran in
18.513 seconds. Thirty-one benchmark/observer source pins and the SDK source
guard remained unchanged.

| SDK path | Sum instruction change versus selected NativeMap | Largest row increase |
|---|---:|---:|
| Retained | -0.53910% | +0.004884% |
| Stable | -0.51247% | +0.130002% |
| Heap | +0.007881% | +0.083023% |
| Upstream stable | exact | exact |

These small query costs are explicit accepted tradeoffs, not a literal zero
regression claim. Against the independently accepted startup-cleanup cache
screen, stable, heap and upstream instruction rows are bit-identical. Retained
has only the already qualified NativeMap helper costs of six or ten instructions
per measured call: +0.00054587% over the sum and at most +0.00128533% in a row.
That comparison isolates the composition from the cache's existing tradeoff.

The Fourcans screens measure the whole incoming-batch, workflow, reducer and block
pipeline. Their ordinary and returning-entry observer runs use the same arrivals,
topology, budgets, callback permits, batching and closure checks as both the
phase4 and selected-head controls. Whole-message totals include deferred turns,
timer work, ACKs and callback tails. Instruction changes against the two controls
must be calculated directly; independent percentage changes are not additive.
No claim of matching all Motoko benches follows from these gates.

| Matched Fourcans case | Whole-entry instructions versus phase4 | Versus selected heads | Ordinary rounds, phase4 / heads / combined |
|---|---:|---:|---:|
| Short, 8 canisters | -19.0985% | -11.3731% | 20 / 18 / 17 |
| Full, 8 canisters | -18.5510% | -10.8841% | 217 / 212 / 177 |
| Full, 16 canisters | not observed | not observed | 195 / 167 / 151 |

Full8 executes 974,178,525,214 complete returning-entry instructions over 28,705
entries. Its ordinary cycle debit improves 17.4878% against phase4 and 10.2690%
against the selected heads. Full16 ordinary cycle debit improves 17.6136% and
10.9719%, respectively. Full8 admission-to-completion p50/p95/maximum is
90,000/100,200/102,600 ms; full16 is 72,600/84,000/89,400 ms. Every full run
processes exactly 19,200 workflows, 594,000 visits, 180,000 deliveries, 27,600
blocks, 360,000 wire frames and 202,800 attempts. All checked workflow,
transport, callback, permit and ready-work tails, rejections and traps are zero.
The full8 observer closes 5,013 SDK replies against 3,587 receives plus 1,426
continuations, and 131 timer-scope replies against 131 timer executors. Ordinary
and observer placement and completion results agree. Full16 has no instruction
observer. The three independent servers ran concurrently, so their host wall
times are not isolated speed measurements.

The fresh Four canonical build overlaps its 269.335-second native stage and
348.683-second raw-Wasm stage in 349.395 seconds of complete wall time. Its fresh
native DID matches both controls and all six canonical files verify. All 343
guarded inputs remain unchanged. Ordinary Wasm SHA256 is
`3aa72afecc6e8ceac7c701c1fbd3f9c70d74bfd60fc87796fececdcf16ac38ec`;
the matched observer is `7bc10be1cb4f2a2194798ff6a0440ba87e72549c5a682d49b81896d4608288fb`.
Chat's fresh canonical build similarly takes 66.702 seconds native and 102.847
seconds raw-Wasm, overlapping in 103.445 seconds. All 296 guarded inputs and its
fresh interface match the expected source and public contract. Chat has no new
performance or correctness result at this hold point.

The already launched combined NativeMap lifecycle gate passes the original ten
checks with unchanged fixture and runner sources. Three fresh canonical modules
and eighteen file hashes verify; 323 guarded inputs stay unchanged. The actual
sequence takes 3.856 seconds and verifies exact 2 MB aliases, external ValueSlot
fallback, multiplicity, detach/reattach, late-trap rollback, two changed-binary
KEEP upgrades, incompatible-contract rejection, stale incarnations and budget-one
cleanup. Its three builds take 44.825, 32.650 and 32.642 seconds. External retarget
receipts identify `a44f211a`; unchanged producer scripts retain their original
hardcoded phase4 scope strings, which do not describe this retargeted source.
This primitive gate does not substitute for the still pending Takt async/KEEP
gate.

The independent complete-endpoint SDK gate compares selected `f1a1804f` with
`a44f211a` over 1,024 cases, 26 cohorts, 1,026 measured messages and 2,052 step
boundaries at N=100. Outcomes and memory are exact; summed instructions improve
0.05643% and cycles improve 0.01473%. Individual cases still regress materially:
407 increase, 35 exceed 1%, 27 exceed 2%, eleven exceed 5% and four exceed 10%.
Retained Cell population rises from 1,040,121 to 1,199,105 instructions (+15.285%);
stable Cell and both Blob population cases increase about 12.8–13.3%. These costs
hold selection despite the RRT improvement. A stale host-runner checkout-path
assertion occurred before candidate PocketIC execution and was repaired by
rebuilding the unchanged host; it is separate from the valid measured regression.
First allocation/initialization of the 18,432-byte boxed descriptor cache is a
possible cause, not an established explanation. No cache fix is mixed into this
frozen source.

The working evidence is under `rrt/tmp/perf-round3/native-head-cache-focused`,
`native-head-cache-sdk-app`, `native-head-cache-fourcans-canonical`,
`native-head-cache-chat-canonical` and `native-head-cache-native-map-lifecycle`. The
canonical source receipt records the exact three imported files and rehashed
source closure; the SDK comparisons retain all row data and both control
directions. The final selected packet will archive these inputs and receipts.
