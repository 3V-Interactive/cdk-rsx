# Actual IC page-charge calibration

The same uninstrumented wasm64 module and 22 update-entry rows produce exactly
identical results on pinned PocketIC16.0 and official16.1.0. No server rebuild,
runtime fork or active pin change was needed. This qualifies the charge behavior
of those binaries, independently of the logical-page profiler being developed.

Each update copies a fixed200-byte argument to heap page0 before measurement.
For stable cases it also dirties the heap destination before measurement. Six
body intervals each call performance_counter(0), execute the original operation,
and call performance_counter(0) again. Output-buffer writes/reply happen after
the intervals. Loads contribute to a returned checksum, preventing unused-load
elision. Each first/repeat pair executes identical work except where stable API
helper selection intentionally differs. One no-op follows committed install;
there are no warmups between the two measured entries per case.

| Work | First minus repeat, first64KiB region | Another4KiB bucket in same region | Next64KiB region |
| --- | ---: | ---: | ---: |
| One-byte heap read |80,000|0|80,000|
| One-byte heap fill/write |160,000|0|160,000|
| Read4096 bytes / crossing4KiB / crossing64KiB |80,000|0|80,000|
| Heap fill4096 |160,000|0|160,000|
| Heap copy4096, distinct source+destination |240,000|0|240,000|
| Passive memory.init4096 |160,000|0|160,000|
| Stable write, heap buffer already dirty |160,000|0|160,000|

Reading then writing the same heap region adds80,000 for the first write. The
source policy and these exact differences support80,000 per first accessed
64KiB region plus80,000 per first dirty64KiB region. The configured5,000 amount
is applied to each of the sixteen OS pages mapped for that region; it does not
establish independently metered4KiB touches. Both repeated update entries show
the same charges, establishing reset across successful messages for these cases.

Stable logical access is not equivalent to actual tracker charging. A first
one-byte stable read costs255 body instructions and its repeat80,255. A read
containing an old4KiB range plus a new range across a64KiB boundary costs160,262,
then262 on repeat. The first-read PageMap-buffer path bypasses stable Wasm
tracking; a later memory.copy path can pay first tracking charges. The observed
first/repeat differences can therefore be negative. Do not multiply logical
stable-page counts by a flat fee and call that actual charged instructions.

Source-mode review goes beyond deterministic.rs: PocketIC's normal config builds
StateMachineConfig from SubnetConfig, then StateMachine calls production
ExecutionServices::setup_execution. That path passes no custom test executor to
setup_execution_helper. It forwards SchedulerConfig.page_overhead to Hypervisor,
which assigns the embedder value. The pinned and deployed-code Wasmtime builder
unconditionally constructs DeterministicMemoryTracker. Application scheduler
config supplies5,000; access/dirty tracker methods expand a Wasm page to sixteen
OS pages before charging. The older optional-tracker flag from603449 is absent.
This agrees with the IC agent's deployed4a0dbb/latest-release/16.1 review, rather
than inferring production behavior solely from a test implementation's filename.
Exact additional source URLs/hashes are in source-tool-pins.json; the broader
source/deployment evidence is maintained by the independent IC lane.

The tests are raw qualification-only WAT exports, not application interfaces or
an alternative runtime. They do not prove profiler correctness, callback/cleanup
resets, trap accounting, source-scope attribution or high addresses yet. Those
are the next independent fixtures. memory.init's memory64 operand types are
[i64 destination,i32 data offset,i32 length]; the initial fixture mistakenly
used an i64 length and failed standard WABT validation. That attempt remains at
rrt/tmp/page-profile/calibration-01; the explicit length conversion fixes only
fixture generation. No invalid Wasm was installed.

Reproduce from the repository root with standard WABT1.0.36:

```
python3 rrt/research/experiments/page-profile-calibration/generate.py --output=/srv/shared/code/icrustmem/rrt/tmp/page-profile/new-calibration
RRT_PIC_STATE_DIR=/srv/shared/code/icrustmem/rrt/tmp/pic bun rrt/research/experiments/page-profile-calibration/charges.mjs --repository=/srv/shared/code/icrustmem --artifact=/srv/shared/code/icrustmem/rrt/tmp/page-profile/new-calibration/probe.wasm --pocket-ic=/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic --output=/srv/shared/code/icrustmem/rrt/tmp/page-profile/new-charge-run
```

Use fresh output directories. The actual two launch commands, source/Wasm/server
hashes, all input descriptors, raw body intervals and differences are embedded
in pic16-results.json and pic161-results.json. Build receipt+exact WAT accompany
them. Both processes exited0 and reaped their PocketIC servers. No Cargo target
was changed; standard WABT was used instead of compiling a new parser/tool.
