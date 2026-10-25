# Compact typed pages: negative application instruction screen

The isolated FORMAT3 experiment at `14ce343746d4ff4a750f4ad7959ad96f8f3121d9`
passes its native safety checks and the small actual application workload, but
uses **62.017% more complete-entry instructions than the selected Store**. It
remains unselected. No sixteen-canister run was launched after this screen.
The latency improvement is a separate tradeoff, not evidence of an instruction
win. This is the historical Wire 0.4.4 experiment; later production codec changes
are not part of either measured artifact.

## Change and proof scope

Fixed objects replace the 176B universal header with 40B collector state plus a 16B
stamp/page prefix. Homogeneous pages share descriptor and geometry; fixed reads
check the nonzero stamp and compute the payload address from the compiled type.
Fixed stride follows required alignment: an 8-aligned 16B payload occupies 72B,
not 128B. Variable objects retain 96B of metadata, including Data/count. Nonempty
direct Foreign multisets have a separate 40B record; the sole incremental-release
cursor moves into Header. Intrusive queues, exact positive-before-negative
Foreign publication, one-occurrence releases and the collection pressure formula
remain. Allocation traffic charges the new logical extents.

The exact layout at `14ce3437:ver1/crates/cdk-rsx-store/src/region/LAYOUT.md`
records all offsets, dynamic checks, unsafe current-path/frame authority and
omissions. There is no old-format reader or migration. 29 focused tests pass: the
prior 25 kernel/value/mutation/Prefix/B-tree tests plus natural stride/alignment 16/32/64,
wide fixed backing reuse, same-class differing lengths and paused Foreign
release with stale denial/reopen. Four full native/Wasm locked-offline metadata
closures pass; 264 focused inputs stay unchanged. These are native proofs, not
FORMAT3 IC KEEP or rollback qualification.

Canonical compilation takes 392.956s wall (native 282.945s, Wasm 392.119s in parallel),
with 584 inputs unchanged, fresh equal DID, and no compiler-limit change. Qualified
raw/tool/verifier copies live outside targets. Returning-entry instrumentation
preserves original bodies, imports, data, memory and table definitions. The
verifier's unchanged Wire closure is reused by hash.

## Matched actual application screen

Both artifacts run four canisters, the actual weighted heavy workload, 1000 global
roots/s for two 600ms arrival rounds, batch 1024, budget 500M, concurrency 4096,
callbacks 40 and 1.9MB envelopes. Only topology and arrival duration differ from
the qualified 16-canister recipe. Ordinary and observer runs use independent
fresh instances. The tail uses ordinary scheduled rounds before management
memory inspection, with no forced collector or host-side cleanup.

| Complete workload | Selected Wake Store | FORMAT3 typed pages |
| --- | ---: | ---: |
| Observer instructions, including tail | 32,315,708,104 | 52,357,061,941 |
| Primary + tail rounds, ordinary and observer | 14 + 1 | 8 + 1 |
| Completed endpoint deliveries/s, including tail | 1,333.33 | 2,222.22 |
| Ordinary p50 / p95 / maximum latency | 2.4 / 6.6 / 7.8s | 2.4 / 3.6 / 4.2s |
| Physical batches, both arms | 143 | 136 |
| Logical Wasm growth, both arms | 52,428,800B | 56,623,104B |

Every arm completes 1200 roots plus 80 children, 1280 workflows, 39,600 visits,
13,520 attempts, 12,000 endpoint deliveries, 1840 blocks and 24,000 frames. All 256
sampled canonical blocks pass; the tail closes all four certified prefixes at 459.
There are no traps. The candidate has 92 private turn entries versus 46, and 8
private timer-executor entries versus 57. Scheduling/packing differ, so this is
not a per-function cost comparison or a projection onto 16 canisters.

All 28 candidate engine regions end Idle with `needs_collection=false`, after 32
completed cycles. 16 regions still have `pending=true`: 12 unused bootstrap regions
and four relay regions below the pressure threshold. Allocation traffic is
245,309B across 1322 objects. This is **not a remaining-dead-byte count or a
reachability proof**; unreachable objects can remain unswept below the threshold.
Reported 11,450 live objects include unswept objects; 1,670,817B is payload only;
151,442 allocated slots are retained reusable capacity. The
control has no corresponding Region debt/Store-retirement closure query. This
screen therefore does not prove complete garbage closure on either backend.
Management memory values are logical Wasm lengths sampled after the measured
tail, not live bytes or RSS.

## Structural reading after the result

The totals do not apportion FORMAT3's remaining cost. Source establishes several
larger differences that compacting a header cannot eliminate:

- Selected `NativeMap` already uses one collection resource with private value
  slots. There is no ResourceId/ledger per workflow head: `NativeMap` wraps
  `IndirectMap<K, T::Slot>`, whose index is `Map<K, u64>`. Its packed index has
  **4B child links, 8B value addresses and separate leaf/branch layouts**. The
  experimental index retains 16B generation-qualified links and the full child
  array even in leaves. Source: `0c34661c:ver1/crates/cdk-rsx-collections/src/retained/native_map.rs:23`,
  `retained/map/indirect.rs:3` and `:77`, and `retained/map.rs:50` in the same
  crate; compare `14ce3437:ver1/crates/cdk-rsx-collections/src/region/map.rs:92`
  and `:120`. Those selected source files are byte-identical in the experiment.
- Region `Value::new` always lowers and allocates a separate immutable object.
  Selected `ValueSlot` inlines native slots up to **384B** in the containing head.
  Source: `0c34661c:ver1/crates/cdk-rsx-store/src/retained/inline.rs:11` and
  `:110`; compare `14ce3437:ver1/crates/cdk-rsx-collections/src/region/value.rs:26`.
  Nonempty Region bytes and
  vectors allocate fresh local objects; this lowering does not carry the selected
  bounded-byte/text immutable-origin reuse optimization. Source:
  `14ce3437:ver1/crates/cdk-rsx-store/src/region/value.rs:346` and `:413`, versus
  `0c34661c:ver1/crates/cdk-rsx-store/src/retained/dynamic.rs:683` and `:757`.
  These are allocation and representation choices, beyond RC-versus-GC accounting.
- The interpreter still stages full Node/Execution heads around callbacks. Queue
  push/pop copies and rewrites a 32-element chunk, and publishing a head lowers
  and rewrites its complete slot. Callback-free helpers still reacquire module,
  region and collection contexts. Narrow payload reads do not remove that work.
  Source: `14ce3437:rrt/crates/cdk-rsx-takt/src/engine.rs:138`, `:220` and `:650`;
  `ver1/crates/cdk-rsx-collections/src/region/vec.rs:234`, `:349` and `:426`.

Saved Map/Vec/Value slots already contain only Local links, with ResourceId
qualification restored transiently on lift. Head loads restore Value handles;
they do not automatically deep-copy Progress payloads. Fixed reads already avoided descriptor lookups before
FORMAT3. No measured fraction can be assigned to these source differences from
this screen, and the earlier perturbed 643 profile is not a FORMAT3 profile.
A useful next design would remove whole operations—inline small snapshots,
compact index links/layouts and use short typed field updates in callback-free
interpreter sections—while preserving the existing callback publication boundary.
Changing GC thresholds is not supported by this result. No implementation of
those followups is included here.

## Reproduction pins

[Compact comparison and artifact/raw hashes](qualification/typed-region-pages-screen-2026-10-19/comparison.json)
records every arm, source/build receipts and limitations. External reusable
commands and complete derived rows are in
`rrt/tmp/perf-round8/typed-region-pages-driver/`; raw results are the four
`typed-region-pages-screen-{control,candidate}-{ordinary,observer}-4` directories.
`region-typed-pages-native/focused-01` holds commands, guards and native logs;
`typed-region-pages-fourcans-canonical` holds the frozen snapshot and markers.
A descriptive launch composition string incorrectly said b591 had 29 focused
tests; `metadata-corrections.json` preserves the correction to 25. Candidate 14ce
has 29; no command, source, binary, raw counter or test result was changed.
