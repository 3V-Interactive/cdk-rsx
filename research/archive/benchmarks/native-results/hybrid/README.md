# Hybrid routing measurements

Run `./benchmarks/run-hybrid.sh` from `ver1/` to reproduce these four focused native
workloads. The runner stages a complete run, hashes the executable, records its
environment, rejects source changes during build or execution, and only then
replaces the published result. All three source fingerprints match.

One `Kernel<HybridMemory<CountingMemory<VecMemory>, CountingMemory<VecMemory>>>`
provides independent physical meters. Setup alternates insertion into retained
and stable maps, each containing 4,096 `u64` keys and values. Both memories
reopen before measurement and map handles are recovered from the retained root.
Each row performs 4,096 deterministic varied-key operations through fresh
kernel read/transaction scopes. The cases share the graph; lookups run before
replacements. Measured operations use recovered handles directly, excluding
per-operation root decoding, kernel opening and the IC host adapter.

Counts include successful requested backing reads/writes, allocator metadata and
rollback journal reads. They are **not distinct bytes, IC instructions, physical
page faults or replica I/O**. Native elapsed times include instrumentation and
assertions. These are diagnostic single samples, not a statistical comparison
between IC storage modes.

| Workload | Retained bytes read | Stable bytes read | Retained bytes written | Stable bytes written | Native elapsed ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| `retained_get` | 13,127,680 | 0 | 0 | 0 | 4.217 |
| `stable_get` | 1,048,576 | 12,079,104 | 0 | 0 | 4.234 |
| `retained_replace` | 36,501,400 | 0 | 4,860,864 | 0 | 17.255 |
| `stable_replace` | 16,973,824 | 19,527,576 | 2,818,048 | 2,042,816 | 17.204 |

Retained lookup and replacement make **zero stable backing calls after opening**.
Stable operations access their stable collection bytes and shared retained
metadata. Placement is checked explicitly rather than inferred from counters.
Both lookup workloads perform zero writes and zero growth. Opening traffic is
separately measured in [open.csv](open.csv):

| Stage | Retained reads | Retained requested bytes | Stable reads | Stable requested bytes |
| --- | ---: | ---: | ---: | ---: |
| `kernel_open` | 11 | 96 | 1 | 144 |
| `root_open` | 117 | 2,056 | 0 | 0 |

Untimed checks recover stable Cell handles from retained Maps and retained Cell
handles from stable Maps, check saved placement and pin counts, mutate both,
reopen, and verify the resulting values. Every changed and unchanged key is
checked against an independent oracle, including the opposite map. These checks
are outside measured counter snapshots.

Artifacts: [summary.csv](summary.csv), [open.csv](open.csv),
[environment](environment.md), [executable hash](executable.sha256), and the
three `source-*.sha256` manifests. The [scaling suite](../scaling/README.md)
separately measures fresh kernel/root binding and larger resource populations.
Earlier native and locality matrices remain historical results.
