#!/usr/bin/env python3
"""Write the dated report from frozen paired result tables."""
import collections
import json
import re
from fractions import Fraction
from pathlib import Path

H = Path(__file__).resolve().parent
P = H / 'publication'
E = '../../experiments/2026-10-23-forum-growth'
before = json.loads((H / 'baseline-large-01/results.json').read_text())
after = json.loads((H / 'candidate-large-03/results.json').read_text())
large = json.loads((H / 'comparison-large/comparison.json').read_text())
small = json.loads((H / 'comparison-small/comparison.json').read_text())
growth = json.loads((H / 'comparison-report-growth/comparison.json').read_text())
audit = json.loads((H.parent / 'minima-results/all-family-independent-audit.json').read_text())
rrt = json.loads((H.parent / 'rrt-ic/publication/comparison.json').read_text())


def number(value):
    return f'{float(Fraction(value)):,.4f}'.rstrip('0').rstrip('.')


def table(rows):
    lines = ['| Scenario | Samples / calls | Before instructions | After instructions | Delta | Included fee delta |',
             '| --- | ---: | ---: | ---: | ---: | ---: |']
    for row in rows:
        cost, fees = row['instructions'], row['heapPageFees']
        lines.append(f"| {row['label']} | {row['samples']} / {row['calls']} | {number(cost['before'])} | {number(cost['after'])} | {cost['percent']:+.4f}% | {number(fees['difference'])} |")
    return '\n'.join(lines)


def outcomes(value):
    return collections.Counter('cheaper' if Fraction(row['instructions']['difference']) < 0 else
                               'costlier' if Fraction(row['instructions']['difference']) > 0 else 'tied'
                               for row in value['rows'] if not row['profile'])


def regression_sentence(name, value):
    rows = [row for row in value['rows'] if not row['profile'] and row['instructions']['percent'] > 0]
    if not rows:
        return f'{name}: no costlier primary rows.'
    return name + ': ' + '; '.join(f"{row['label']} {row['instructions']['percent']:+.4f}% ({number(row['instructions']['difference'])} instructions)" for row in rows) + '.'


growth_labels = {'reading-session', 'reading-session-retry', 'category-engagement-16', 'related-categories-10',
                 'read-discussion-engagement', 'report-submission', 'report-submission-retry', 'report-own-receipt',
                 'moderator-pending-page-50', 'moderator-report-signals-16', 'moderator-resolution',
                 'moderator-resolution-retry', 'moderation-health-refresh', 'moderator-review-workflow'}
growth_rows = [row for row in large['rows'] if row['label'] in growth_labels]
assert len(growth_rows) == 14
ordinary_labels = {'post-read', 'topic-page', 'record-view', 'reply', 'like-addition', 'discussion-interaction',
                   'content-audit', 'popular-posts', 'cohort-overlap', 'analytics-dashboard',
                   'refresh-analytics-report', 'rolling-trending-posts', 'rolling-category-activity',
                   'archive-rateless-reconciliation', 'archive-refresh-and-bounded-import'}
ordinary_rows = [row for row in large['rows'] if row['label'] in ordinary_labels]
eng = after['growthAccuracy']['engagement']
health = after['growthAccuracy']['moderation']['health']
related = eng['related']
max_reader = max(abs(row['readers']['relativeError']) for row in eng['categories'])
max_duration = max(abs(row[key]['relativeError']) for row in eng['categories'] for key in ['p50', 'p90', 'p99'])
families = []
for name, counts in audit['familyOutcomes'].items():
    families.append(f"| {name} | {sum(counts.values())} | {counts.get('cheaper', 0)} | {counts.get('tie', 0)} | {counts.get('costlier', 0)} |")
memory = []
for checkpoint in ['installed', 'populated', 'beforeLifecycle', 'afterLifecycle']:
    left = before[checkpoint]['status']['memory_metrics']
    right = after[checkpoint]['status']['memory_metrics']
    memory.append(f"| {checkpoint} | {int(left['wasm_memory_size']):,} / {int(right['wasm_memory_size']):,} | {int(left['stable_memory_size']):,} / {int(right['stable_memory_size']):,} |")
seed = large['setup']['population']
feature_seed = large['setup']['growthSetup']
related_row = next(row for row in large['rows'] if row['label'] == 'related-categories-10')
read_row = next(row for row in large['rows'] if row['label'] == 'read-discussion-engagement')
primary_calls = sum(row['calls'] for row in after['rows'] if not row.get('profiles'))
primary_samples = sum(row['samples'] for row in after['rows'] if not row.get('profiles'))
nyxus, hylix = rrt['engines']['nyxus'], rrt['engines']['hylix']
text = f'''# Forum growth and Minima qualification — 2026-10-23

The full forum now records explicit reading sessions, category engagement and related-category signals, plus exact user reports, a moderator queue and review decisions. The selected SDK and caller changes reduce Large related-category queries by **{-related_row['instructions']['percent']:.4f}%** and the read/session/engagement workflow by **{-read_row['instructions']['percent']:.4f}%**, with identical replies and approximation results. Both complete Small/Large fixtures, all2,304 supplemental report admissions and all596 broader primary collection cases qualify. Original report storage is retained: two measured layout experiments were rejected.

## Business contract and bounds

A registered user submits a positive reading duration up to one hour for a visible post. The facade derives its real category. A user's latest sequence retries the original immutable receipt; stale or changed retries conflict. Per-category exact session/time counters accompany a256-register SetSketch of lifetime readers and1%-accuracy DDSketch durations. At most64 category records are admitted; public requests bound categories to16 and related results to10. Related queries inspect all other observed categories, order by estimated Jaccard then ID, and expose sample/error/coverage metadata. These are accepted client reports, not verified dwell time or exact membership.

Reporting admits one lifetime receipt per(user,post), capped at100,000 records before effects. Same-reason retries return the original even after hiding/resolution; changed reasons conflict. The exact Map and pending index remain authoritative. Only moderators read the queue, CMS frequency hints and health, or resolve a report; own-report reads isolate callers. A resolution records a decision and does not hide content. Same-outcome retries preserve the original moderator/time. Queue pages bound50; post/author signal requests each bound16. A shared4×2,048 CMS records two domain-separated updates per report; HLL has4,096 registers. Resolution DDS quantiles include zero and exclude durations above365days with an explicit out-of-range counter; the exact decision still commits. No approximate answer authorizes an action.

## Matched artifacts and measurement

The denominator already contains every new feature. Baseline App `98c27738` and selected `bf45d776` were built from the **same App path**, pinned nightly2026-10-15, release profile/features and identical host files. Prepared Wasm hashes are `75a8a13018017553e3ecabaf837928e97013aa0eaec804c46514e0bd5886c8ab` and `7b34b7a09ca45df00222a489f7cda84903e01da1a4a90f57868289a094a23c7d`. Public Wire `21a505885d9285e68f6689b585d4b089f2169fd952df9395f3b311b3e96334a9` is byte-identical. Canonical manifests bind504 local inputs and14 outputs per artifact. The final source changes only five SDK files and the engagement caller/tests; moderation bytes equal the full-feature baseline.

Main code commit `eedd3e27172d3f93665fd1bd403f08e218da9760` contains the selected features/SDK/caller. A [committed-blob identity receipt]({E}/receipts/selected-main-committed-source-identity.json.gz) matches every one of the504 measured local inputs to Git blobs at that commit. Later current-documentation links are a separate docs change, not a new measured artifact. Prepared and raw Wasm each grow7,881bytes (about0.465% prepared); the reported Wasm-binary storage metric grows2,521bytes (351,469→353,990). These size costs accompany the instruction gains.

Large contains10,000users/64categories/10,000topics/100,000posts/300,000likes; Small contains100/16/200/2,000/6,000. Real authenticated setup adds2,048reading sessions and512reports on Large; Small adds512/128. Structured cohorts include identical and disjoint reader groups. All old scenarios remain. Each ordinary row has a warmup and16 fresh samples; separately labelled first transitions have one un-warmed sample. Large has52 primary rows, {primary_samples} samples and {primary_calls} actual calls. Six one-execution profiles are separate diagnostics.

Complete instructions include entry/decoding, replies, copies, cleanup, system APIs and heap access/dirty charges. Included fees are not added again. The measured PocketIC16.1.0 executable is pinned to `2e1dae35…f3672f`; its recorded metering charges80,000 per accessed or dirty64-KiB heap region. This differs from4-KiB logical storage accounting and64-KiB Wasm growth. Current replica source research is separately pinned in the [IC review]({E}/rrt/ic-source-review.json), and is not represented as the measured server revision. Host p50/p95/max times in [forum.csv]({E}/forum.csv) include transport/oracle work and are not IC execution latency or a throughput study.

All six forum profiling captures reconcile complete instruction ledgers and page charges, but flag physical stack attribution as incomplete. Their complete costs remain separate from ordinary samples; no complete stack explanation is claimed.

| Complete Large setup | Before instructions | After instructions | Delta | Included fee delta |
| --- | ---: | ---: | ---: | ---: |
| All841 committed seed calls | {number(seed['instructions']['before'])} | {number(seed['instructions']['after'])} | {seed['instructions']['percent']:+.4f}% | {number(seed['pageFees']['difference'])} |
| Real reading/report setup | {number(feature_seed['instructions']['before'])} | {number(feature_seed['instructions']['after'])} | {feature_seed['instructions']['percent']:+.4f}% | {number(feature_seed['pageFees']['difference'])} |

Every setup call is captured once in bounded traces. No representative-batch extrapolation is used. The separate64/65-category admission fixture and supplemental report fixture have separate setup/cost receipts.

## New Large workflows

{table(growth_rows)}

The read workflow includes the discussion read, accepted reading session, bounded category engagement and related-category query. Health refresh includes every constituent call, including authorization checks. [functions.csv]({E}/functions.csv) retains each function's complete denominator. All Small/Large rows, exact fractions, fees and wall times are in [forum.csv]({E}/forum.csv).

## Ordinary and heavy work retained

{table(ordinary_rows)}

Small primary outcomes: {dict(outcomes(small))}. Large primary outcomes: {dict(outcomes(large))}. {regression_sentence('Small', small)} {regression_sentence('Large', large)} All unlisted rows remain in the complete table; unlike workflows are not summed into a throughput claim.

The selected SDK adds bounded SetSketch joint-many reference reuse; the application uses it for two or more peers and retains the scalar0/1-peer path. The63-peer helper uses4,032bytes of combined scratch arrays (504bytes of references and3,528bytes of joint results), not a claim about total stack height or charged pages. CMS stores proven `u16` byte offsets, keeping safe bounds while exposing their range to the compiler. The exact SDK microbenchmark rows and source-bound emitted-code diagnosis are preserved; neither is substituted for the complete app costs.

## Accuracy, authorization and recovery

Independent host oracles retain every exact cohort, duration, session counter, report receipt, decision and pending ID. Both artifacts return identical business replies/configuration/accuracy. At the Large checkpoint the maximum observed category-reader relative error is{max_reader:.3%}; nominal error is about6.25%, not a per-dataset bound. All checked duration quantiles stay within1% (largest observed absolute relative error{max_duration:.3%}). Quantile references use lower rank `floor((n-1)*p)`, including exact zero. Category1's returned category2 similarity is{related['rows'][0]['estimatedJaccard']:.6f} versus exact{related['rows'][0]['exactJaccard']:.6f}; exact top10 recall is{related['exactTopRecall']:.0%}. Approximate ranks do not promise exact nearest neighbors.

Reporters estimate{health['reporters']['estimate']:.6f} for{health['reporters']['exact']} exact ({health['reporters']['relativeError']:+.3%}); nominal HLL error is1.625%. CMS checks never underestimate, and retained examples include collision overestimates. Resolution p50 relative error is{health['p50']['relativeError']:+.3%}. These fixed fixtures quantify empirical error, not a population confidence guarantee.

Actual endpoints check anonymous/unregistered rejection, moderator privacy, own-report isolation, hidden-new-action rejection, replay after hide/resolution, conflict/stale/no-observation behavior, maximum declared shapes and decision-only resolution. The actual64-category fixture accepts the boundary, rejects category65 before mutation, preserves the latest retry and reuses the rejected sequence for existing-category work. The100,000-report boundary is native coverage; actual PIC admits2,304 reports, not100,000.

Five actual traps cover old reply/like writes plus reading/report/resolution writes. Exact and derived snapshots remain unchanged afterward. Populated same-code KEEP preserves every new owner and an incomplete archive import, then fresh reading/report/resolution and bounded continuation succeed. A greater-than365-day resolution succeeds with explicit exclusion; exact retries remain unchanged. Native app gates pass70 tests before and71 after. The SDK passes324unit tests (one preexisting ignored),49 integration tests and12doctests.

| Large fresh-canister checkpoint | Heap bytes before / after | Stable bytes before / after |
| --- | ---: | ---: |
{chr(10).join(memory)}

Capacity is grown IC memory/high water, not live allocations or host RSS. Same-code KEEP is qualified; no old-to-new production migration is claimed or added.

## Report growth and rejected layouts

The fixed supplemental fixture measures2,304 real reports from distinct user/post pairs, preserving single-call IDs1/32/512/1024/1025/2048/2049/2304, ordinary calls, exact own records, the full pending queue, resolution/retry, actual report/resolution traps and populated KEEP. The selected artifact ties all84 complete-instruction and fee rows exactly, including all admissions and2,296 ordinary admissions. It does not remove work or reserve a giant log.

Two source-reconstructible experiments remain in [rejected/]({E}/rejected/CHUNK-RESULT.md), including their small patches and exact manifests/results. Packed64-byte rows with1024-row chunks passed behavior but added19.2212% across2,304 admissions; ID1025 rose73.84%. At report512, total1,064,311→1,303,319 includes880,000→1,120,000 fees while the remaining instructions fall184,311→183,319. The extra charged regions dominate that small reduction. Ordinary append rollback/KEEP and committed chunk boundaries were tested; exact-boundary trapping was not separately measured.

The [packed Map experiment]({E}/rejected/PACKED-MAP-RESULT.md) improved supplemental admissions only0.2182%, while Large primary submission rose3.9555% (+70,000fees), resolution1.2806% (+20,000fees), and resolution retry1.2448% (+10,000fees). Small resolution retry rose14.2656%. These are distinct fixtures, so supplemental means do not override ordinary workflow regressions. Both layouts were reverted; original80-byte Map records remain. The non-page remainder includes APIs, Wasm and other costs, not isolated CPU execution.

## Broad Minima qualification

All596 matched primary cases retain32 fresh samples each (19,072 calls per side), exact control artifact identities, work/oracle replies and complete instruction/page ledgers. Four are cheaper,592 tie and none cost more; every heap-fee mean ties. Three100-key true-batched CMS rows save about9,813instructions (1.603%); the paper scalar SetSketch joint row saves1,327 (0.1045%). All595 saved business-response rows match; only the noop control lacks one. Body-counter changes are cost observations and are compared separately from business fields.

| Family or unchanged control | Cases | Cheaper | Tied | Costlier |
| --- | ---: | ---: | ---: | ---: |
{chr(10).join(families)}

The [complete table]({E}/minima.csv), independent audit and exact source-qualified debug manifests retain every scalar/grouped/write case. Core/sketches primary/lifecycle qualification uses the previously reviewed narrow host continuation with the original strict validator unchanged. Origin-map limits remain explicit. Raw batches/operations runners FAIL after completed primary rows because strict attribution rejects a corroborated262,144-range origin cap; offline independent qualification covers48/37 primary descriptors and all replies/costs. Batches' two remaining profiles/final layout and operations' five remaining profiles/final capacity observer are NOT_RUN. Papers/writes/slot pass their complete runners. This is not a blanket raw-suite PASS or complete physical stack attribution claim.

## Actual RRT controls

Both engines reran the complete real Heavy16 workload on exact source-qualified artifacts. Their compiled closures exclude the changed Minima/application files, so the selected source inherits the same binary; no invented second binary is claimed. Each run completes18,000root+1,200child workflows,594,000steps,202,800task attempts,180,000endpoint messages,27,600dispatches and360,000Wire items, with no traps or reoffered frames. Instructions, exact work, rounds, calls, latency and capacity exactly match the prior control.

| Engine / exact artifact | Complete replicated instructions | Rounds / physical calls | IC workflow p50 / p95 / max ms | Heap / stable after drain |
| --- | ---: | ---: | ---: | ---: |
| Nyxus `27c8881e…` | {nyxus['instructions']:,} | {nyxus['complete_rounds']} / {nyxus['physical_calls']} | 4,800 /11,400 /18,600 |269,484,032 /0 |
| Hylix `bd0064ee…` | {hylix['instructions']:,} | {hylix['complete_rounds']} / {hylix['physical_calls']} |20,400 /28,200 /31,200 |269,484,032 /279,773,184 |

RRT times are simulated IC admission-to-completion time, distinct from forum host wall time. Discarded observer queries remain separate from replicated totals. Complete cost/page ledgers, exact replies, historical rehosting and final closure proofs are in the [RRT packet]({E}/rrt/RRT-CONTROLS.md).

## Evidence and limits

The [compact packet]({E}/README.md) contains exact result/oracle replies, complete execution metadata/page ranges, source inventories and selected local source text, canonical manifests, native receipts, independent reviews, both rejected patches and a workspace-independent verifier. Run `python3 verify.py` there; the RRT packet also has its own verifier. Original trace and omitted artifact hashes remain explicit. Full external source archives, executable binaries and profiler dictionaries/stacks are omitted. Projected ledgers do not reconstruct original trace bytes. Actual owned sessions are closed; borrowed caches, targets, locks and the user's viewer remain intact.
'''
P.mkdir(exist_ok=True)
# Keep technical identifiers/URLs exact while separating prose quantities.
parts = re.split(r'(`[^`]+`|\]\([^)]*\))', text)
for at in range(0, len(parts), 2):
    parts[at] = re.sub(r'([A-Za-z])(\d)', lambda match: match.group() if match.group(1) in {'p', 'v'} else match.group(1) + ' ' + match.group(2), parts[at])
    parts[at] = re.sub(r'(\d)(users|categories|topics|posts|likes|reading|reports|days|bytes|fees|instructions|unit|integration|doctests|samples|root|child|steps|task|endpoint|dispatches|Wire|profiles|remaining|heap|cost|primary|ties|peer)', r'\1 \2', parts[at])
text = ''.join(parts)
text = text.replace('1%-accuracy', '1% accuracy').replace('wasm 64', 'wasm64')
text = text.replace('per(user,post)', 'per (user, post)')
text = text.replace('top10', 'top 10')
text = re.sub(r'([A-Za-z%]),(?=\S)', r'\1, ', text)
(P / 'growth-2026-10-23.md').write_text(text)
print(P / 'growth-2026-10-23.md')
