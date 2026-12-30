# Developer-facing PR

Adapt this outline to the actual change. Fill every applicable cell from evidence. Avoid absolute local paths in the PR. Link tracked tests, docs, research and public CI artifacts. Keep local-only evidence references in the maintainer handoff. Report a material regression or blocked upgrade in the opening paragraph.

## What changes for developers

Lead with the user-visible outcome. State who is affected, what they should pin, regenerate, migrate or retest, and which APIs or defaults stay compatible. Include a short before/after example when behavior changes.

## Confirmed bugs and solutions

| Symptom and affected users | Reproduction on starting revision | Cause and fix | Regression test and recovery |
| --- | --- | --- | --- |
| … | … | … | … |

Separate confirmed defects from policy decisions, deferred findings and
unconfirmed observations. For any new runtime check, retained state or
alternate path, explain why deletion, an existing path or a build-time fix
could not address the failure. Identify any newly rejected apps or upgrades
and the compatibility tradeoff or remaining workaround.

## Application rehearsals

| App and contract | Installed behavior and refusal verified | Agent friction | Improvement and replay outcome |
| --- | --- | --- | --- |
| … | … | … | … |

Summarize package versions, CLI, first-pass failures, assistance, skills, docs, example changes and remaining gaps. Identify the final kit and any runs on older inputs.

## Performance compared with the base

| Workload and equivalent work | Metric and unit | Base | Candidate | Change | Verdict and reason |
| --- | --- | ---: | ---: | ---: | --- |
| … | … | … | … | … | … |

Show exact revisions and measured scope. Include the worst measured losses, zero-baseline changes, missing counters and unmatched cases. Distinguish source-level expectations from installed results. If a screen blocked before measurement, say so. List results from any diagnostic patch under its own revision. State explicitly whether the evidence shows a regression.

## Can existing users upgrade?

| From → to, app, target and features | Retained reads and new writes | Rejection and rollback | Old clients | Verdict and required action |
| --- | --- | --- | --- | --- |
| … | … | … | … | … |

Distinguish a tested upgrade, a known unsupported transition and an untested one. Identify any fresh-install-only features and separate the full release chain from app rehearsal results.

## Verification and recommendation

Give the base, head, tested merge when available, SDK tree, relevant archive and Wasm identities or links, commands, task totals, failures and retries, exact host/target coverage and outstanding reviews. Distinguish local evidence from hosted status. End with separate decisions for merge and release. Name any remaining blockers and who can clear them.
