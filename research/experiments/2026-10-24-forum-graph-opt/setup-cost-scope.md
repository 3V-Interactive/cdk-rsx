# Post-DM quiet-phase review

**Finding: active real canister setup, with no progress logging in that phase.** It is not a full-million-post host scan or a snapshot/export pause. The frozen runner waits for thousands of ordinary setup calls and their exact oracle checks before logging the first ordinary measured row (`noop`). This review made no server/API calls, sent no signals, attached no debugger, ran no tests/builds and changed no harness input. No runtime or harness source changed.

## Exact source path

`harness/bench/forum-analytics/run.mjs:368–373` runs graph population, `communityPopulation`, saves both population receipts, inspects canister capacity, then awaits `setup`, `growthSetup`, and `analytics.verify` before `coreScenarios`. `coreScenarios` first calls `measure(..., 'noop', ...)` at line222; `measure` logs only after its warmup,16 business calls and trace export. The earlier first-follow growth row is a separate pre-graph fixture, not this first ordinary row.

For the frozen300k-user/64-category fixture, the pre-row work is:

| Phase | Concrete work | Bound/complexity |
|---|---|---|
| DM tail validation | `community.mjs:90–101`: seed status, public-isolation canary,16 recipient notification/thread pairs |40 Wire calls; Large skips all-recipient enumeration |
| Capacity inspection | `inspectCanister`, `minima/measurement.mjs:256–284` |get_cycles + subnet lookup + management canister_status; no snapshot or stable export |
| Ordinary setup | `run.mjs:194–218`:65 users×4 topics×(watch+mark_read),128 dispersed views,128 cohort views |776 accepted watch/read/view calls, then duplicate/rejection checks and two3-query analytics snapshots:785 Wire calls total |
| Engagement/report seeding | `growth.mjs:192–219`:64 categories×32 sessions;64×8 reports |2,048 reading sessions +512 report submissions;80 bounded trace windows,32 accepted updates each |
| Clock admission checks | `acceptedSession`/`acceptedReport`, `growth.mjs:169–176` |two `pic.getTime()` requests per accepted update =5,120 additional PIC host requests; saved receipt time checked against actual IC clock bounds |
| Setup oracle verification | `growth.mjs:94–102,155–165,193–219` |includes every512 own-report receipt, all11 pending pages, health/signals and category/cohort checks;533 Wire queries including the initial/explicit related-category checks |
| Final pre-row analytics check | `analytics.mjs:73–80` |four Wire queries and exact host comparisons |

The source therefore schedules3,922 Wire calls after the final DM batch and before the first `noop` warmup, plus5,120 clock requests, capacity inspection and trace-control/export requests. This count is a source-derived explanation of the fixture, not a new measured-operation denominator or throughput result. The2,560 engagement/report writes are genuine canister work, not host-only preparation.

Each trace window also stops/reads/clears the preceding trace, records cycles, starts tracing, exports and compresses the current trace, validates complete counters and clears it (`minima/measurement.mjs:201–250`). `growthSetup.capture` saves these receipts but emits no progress line. `setup` likewise emits no progress, so stdout remains at the completed120,000-message population line while these phases advance.

## Passive live evidence

At2026-10-24T10:12:05.972Z a two-second `/proc` sample showed Node PID1568549 at3.0% of one core and1568750 at2.0%, both waiting in `do_epoll_wait`; PIC1568577 used100.5% and1568775 used102.0%. PIC main-thread `futex_wait_queue` is not process idleness: each server had89 threads and its accumulated process CPU advanced. This sample includes PIC machinery and guest work; it does not attribute individual IC instruction costs.

Existing saved files show:

- Combined: final DM log append10:05:20.780Z, community capacity inspection10:05:21.581Z, first engagement trace starts10:07:30.812Z. Static-config: corresponding times10:05:49.064Z,10:05:49.862Z and10:08:00.499Z. The post-inspection interval is129.231/130.637 seconds, consistent with the unlogged776-call setup and checks.
- Completed32-session windows take roughly5.7–6.4 seconds of `invoke` host time; raw receipts record32 committed replicated executions each. By the final bounded inspection here, Combined had completed all64 engagement windows:2,048 updates and386,679.614ms summed `invoke` host time. Static-config had completed60 windows:1,920 updates and367,429.982ms. Report seeding/verification follows; the first ordinary row was not yet recorded, so this note does not claim a final full quiet-phase duration.
- Evidence is already local in `results/{combined-final-300k-root-01,static-config-final-300k-root-01}/{message-population.jsonl,community-population.json,inspection/community-populated.json,traces/seed-engagement-*/receipt.json}`. No trace blobs were copied or regenerated for this review.

## Population accounting scope correction

The3,336 accepted setup writes above are **outside** the three declared population-phase totals. Their results/evidence locations differ:

| Work | Where recorded | Cost coverage |
|---|---|---|
|8,801 core seed calls|`results.json.population`, `population.json`, its measuredChunks/traces|Complete instructions for those seed calls|
|5,398 graph seed calls|`results.json.graphPopulation`, `graph-population.json`/jsonl/traces|Complete instructions for those seed calls|
|938 DM seed calls|`results.json.communityPopulation`, `community-population.json`, message-population.jsonl/traces|Complete instructions for those seed calls|
|2,560 engagement/report setup writes|`results.json.growthSetup`, `growth-setup.json`,80 named seed-engagement/seed-reports trace receipts|Separately complete instructions, excluded from the three-phase sum|
|776 watch/read/view setup writes|Executed and checked by `run.mjs:194–218`; no dedicated result key or trace window|No separately retained whole-instruction total. No prior-trace file exists in either current first-engagement directory or the completed baseline's corresponding directory. These calls cannot be reconstructed as a complete measured phase from those receipts.|

Concrete saved completed results: baseline `growthSetup.instructions=4,569,198,487`, with3,576,160,000 included heap fees; Dense `4,575,917,949`, with3,582,880,000 included fees. Both have80 chunks totaling2,560 calls. These are existing recorded costs, not costs newly measured by this audit, and are not primary107-operation rows.

`nyxus-dense-300k-acceptance.json.initialPopulation` lists just the first three rows. Its `initialPhysicalCalls=15,137` and `initialWholeInstructions=620,518,070,281` sum those three phases only. Any publication or acceptance label `fullInitialization` for this arithmetic needs the narrower wording **“complete measured core/graph/DM seed phases”**. It does not include all premeasurement setup, verification queries, first-growth fixtures or host/PIC work. A complete instruction total for all initialization is unavailable because the776 ordinary setup writes are untraced. This is a reporting-scope correction; no setup business work was skipped.

## Would host indexing help?

Not materially for this interval. `ForumOracle` already uses formula-backed lazy records plus sparse mutation maps (`model.mjs:47–58,74–108`): point posts are O(1), a seed topic directly yields10 posts, and a seed author's records are enumerated by stride (only3–4 here). Notification base rows use recipient-specific seed formulas. `growth.visiblePost` can theoretically search topics, but this initial all-visible fixture satisfies its first candidate; each call materializes a10-post topic, not1M posts. Report and engagement exact maps hold only512 reports/64 categories.

A future separately qualified host change could reuse the immutable pending-report list during one verification snapshot (today `checkPending` rebuilds/scans it for each of11 pages), or memoize the visible seed selection by(category,offset). These preserve the same independent exact receipt/page comparisons, but remove only small host loops, not3,336 accepted setup updates or their canister execution. Keep every setup action, clock assertion and receipt check. Any future bulk setup or indexing change requires a new matched fixture baseline: allocation, clock progression and history can change later primary costs even when final business records match. Adding progress/timestamps after each existing growth capture would make the phase visible without changing measured guest requests.

There *is* substantial host oracle replay earlier: `AnalyticsOracle` construction loops users, categories,100k topics,1M posts and3M seeded likes (`analytics.mjs:11–20`). `run.mjs:361` constructs it before first-follow growth, graph population and all DM seeding. It cannot explain this post-DM gap. No million-record iterator is reached by the reviewed post-DM path.

## Inspected frozen source hashes

| File under harness/bench |SHA-256|
|---|---|
|forum-analytics/run.mjs|527954c88af67c5c5f35832ca931ff3e0735cfb7d244da34a312e2ca45eb79d9|
|forum-analytics/growth.mjs|87143797773aa89f32ec8d5646ccd82799f9c1671c6246ae3a597704a5c89af2|
|forum-analytics/model.mjs|04ca5d5c8e7f5507609c5d5107de8b39918db23e3ebf718a5b1ed209d532c480|
|forum-analytics/community.mjs|2ccbfdbcaa176c2444807a34f76eaf6dd08dceba5709e3e20d3dc8cbaafd9d87|
|forum-analytics/analytics.mjs|66829e89e31f71377ead16602642b8f10cede23292ab42bc6cca29019545cddd|
|minima/measurement.mjs|492b200af329592a20d6b9661fa8af6f50885f25ef51c7acdf37cd162027a4fc|
