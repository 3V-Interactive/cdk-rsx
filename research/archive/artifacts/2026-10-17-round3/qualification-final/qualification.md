# Round3 final-source existing lifecycle qualification

PASS on the five selected changes with the complete encoded Radix pooling cutoff at 1024 bytes. Both actual PocketIC runners exited 0; all owned servers stopped and temporary directories were removed.

The earlier combined source passed 1,116 overlapping native executions and static/format/source-policy checks. After the reviewed cutoff/test delta, 42 affected native executions and format checks passed on the final source. These counts overlap; they are not unique coverage or a claim that the full native suite reran at 1024. [Native counts and exact two-file lineage](native-summary.json).

Fresh builds installed 13 Wasms (10 application revisions and 3 memory-demo revisions). The final freeze covers 333 inputs; both build guards cover 322 inputs. All 51 artifact entries, archived source bytes, runner binaries and PocketIC 16 identities match. [Build receipt](build-execution.json), [execution and cleanup](execution.json), [provenance](execution-provenance.json).

The application and IC reports verify generated root installation, real typed and nested conversion, query discard, checked-out Store trap rollback, retry, retained/stable growth, KEEP upgrades, bounded reclamation and sparse addresses above 4 GiB. The actor install consumed 4,103,642,197 instructions over 3 rounds; its late failure restored both backing images and the old binary. Store-open samples range 241,463–241,568; the same-geometry lookup is 1,037,352 with and without the 8,192-retirement backlog. [Application report](apps-report.json), [IC report](ic-report.json).

The separate [new-collection lifecycle/conversion campaign](../new-collection-qualification/) and [pooled-value boundary campaign](../pooling-qualification/) have their own artifacts and receipts. The [full operation benchmark](../../../../bench/results/2026-10-17-032600/) uses ordinary update-call measurement boundaries; lifecycle figures here are correctness probes, not collection throughput results.
