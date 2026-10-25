# Existing application and IC qualification — new collections integration

PASS on the frozen integrated Store/Collections source. Both actual PocketIC 16 runners exited 0, all owned servers stopped and temporary directories were removed. This record covers the existing 13 Wasms; the new four collections have a separate 12-artifact qualification.

| Gate | Result |
|---|---:|
| Workspace all features | 692 passing executions |
| Shop V1 | 4 passing executions |
| Store without derives | 141 passing executions |
| Collections without derives | 253 passing executions |
| Frozen application/tool/harness inputs | 331 |
| Actual installed Wasms | 13 |

The 1,090 native passes overlap between configurations; three existing documentation cases remain ignored. Formatting, source policy, compile-time codec/cursor bounds, and Wasm contracts passed.

Actual execution covers changed-binary application upgrades, typed root conversion, installed contract rejection, synchronous trap rollback across both physical memories, SDK cached-host growth/query discard/retry, async cleanup and upgrade gating, nested ownership and reclamation, and sparse retained/stable addresses above 4 GiB. The actor upgrade consumed 4,103,701,840 measured instructions across 3 observed rounds; queued updates waited for conversion. Late failure restored 1,327,616 retained bytes and 1,376,256 stable bytes exactly.

The scale probe opened Store in 241,463–241,568 sampled instructions; the same-geometry nested lookup remained 1,038,418 instructions with and without 8,192 pending retirements. These are the qualification probe's explicit counter intervals, not whole-call timings.

Evidence: [source freeze](source.json), [native counts](native-summary.json), [application scenarios](apps-report.json), [IC scenarios](ic-report.json), [execution and cleanup](execution.json), and [source/artifact provenance](execution-provenance.json). The expanded thirteen-family benchmark is an absolute baseline and is recorded separately.
