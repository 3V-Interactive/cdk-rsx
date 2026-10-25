# Borrowed HRRT receive ownership on heavy16

The isolated borrowed-receive candidate finishes the matched heavy16 workload
with 158.148B complete-entry instructions, 14.50% below its direct-Wire parent
and 14.78% below selected HRRT. Latency and logical allocated memory also improve.
Keep it ready for composition with production Candid; this screen does not show
that their gains add, and no combined runtime has been measured here.

Runtime `a5f1de0c728c0742130b590ad34179069d777fed` is based on direct decoder
`1d7e3a02acb15716de140b3af4fb12f44727409d`. Build source
`c7f1cdf16bfc52073e552f128cc9b9b52e3c8755` adds only a host build-cache
containment adjustment for an explicitly leased target inside repository scratch.
It retains upstream Candid 0.10.38, `codec-locality`, selected scheduling and app
behavior. It contains no optimized Candid, compact Exchange, priority-observation
patch or region machinery.

| Complete heavy16 measurement | Selected HRRT | Direct Wire parent | Borrowed receive |
| --- | ---: | ---: | ---: |
| Observer instructions | 185,574,923,298 | 184,975,524,092 | 158,147,941,040 |
| Ordinary cycles | 554,473,040,958 | 553,727,449,276 | 501,564,774,178 |
| Primary + publication rounds | 54 +0 | 54 +0 | 54 +0 |
| Ordinary p50 / p95 / maximum | 6.0 /16.2 /24.0 s | 6.0 /15.6 /24.6 s | 4.8 /14.4 /22.2 s |
| Physical batches | 2,291 | 2,328 | 2,428 |
| Initial logical Wasm bytes, all 16 | 23,068,672 | 23,068,672 | 23,068,672 |
| Post-tail logical Wasm bytes, all 16 | 277,938,176 | 277,282,816 | 241,106,944 |

Ordinary cycles fall 9.42% from the direct parent and 9.54% from selected HRRT.
Memory is the management-reported logical allocation, not live payload or RSS;
stable memory is zero. The normal Wasm file is 2,603,924 bytes, separately from
the management binary-size field of 652,645 bytes per canister.

The sole bounded decoder now permits borrowed input lifetimes. `BatchRef` owns
transient metadata vectors but borrows byte/string fields until synchronous
receive returns. Accepted frames construct their existing individual Rc owners
from those slices after the codec allocation scope closes. No packet owner,
shared-batch retention policy or second decoder is added. A small survivor cannot
pin a whole received batch. IDs, field/variant order, wire bytes, authentication,
shape checks, required-reader handling, budget/sequence prefix boundaries and
publication order are unchanged. Rejected suffixes do not construct final Rc
owners; no input borrow reaches a handler, completion or await.

The allocation-origin distinction matters. Route/body previously decoded to
String/Vec in codec scope, then copied into final System Rc buffers. They now
copy directly into those final buffers. However the old Origin.operation Vec
moved unchanged from decoder output into Rc<Origin>, potentially retaining a
codec-pool allocation across delivery/reply. Its new owning Vec is created after
the codec scope on System. Both paths make one operation-byte copy. This removes
a possible escaping-pool owner as well as removing route/body temporary owners;
it is not an isolated copy-elimination experiment.

| Complete observer category | Direct parent | Borrowed | Difference |
| --- | ---: | ---: | ---: |
| Public start | 79.142B | 51.793B | −27.349B |
| Reactor receive | 26.681B | 24.867B | −1.814B |
| SDK reply/reject | 29.813B | 31.971B | +2.158B |
| Timer executor | 47.970B | 48.072B | +0.102B |

Most savings occur in public admission, which is not directly changed. This is
consistent with an allocation-lifetime/locality interaction, but the measurement
does not isolate it from type geometry, code/heap layout, working sets or changed
packing. Source removes specific temporary owners; allocation counts and pool
occupancy were not measured. The independently qualified optimized-Candid-only
sibling (`6b8b0723`, 158,386,064,097 instructions/53 rounds) reaches similar cost,
so additive savings are unproved.

All byte fields already use bulk-byte serde, preserving node/depth visitation.
The same allocation-budget constant charges smaller borrowed metadata types;
its effective metadata allowance changes intentionally. Exact boundary tests
cover this distinction. The native gates pass Reactor 31 tests plus two
compile-fail docs, shared Wire 10 tests and coordination three tests; Fourcans
and Chat native checks pass. Cases cover byte-equivalent producer schemas,
borrowed pointers, invalid/truncated/trailing inputs, quota boundaries, partial
prefix/duplicate/retry behavior and blocked/resumed values after the raw input
is overwritten and dropped.

The plain canonical build passed in 94.34s. Full locked/offline all/native/wasm64
metadata for SDK/RRT/HRRT/packer resolves; both checksum/content freshness controls
were enabled. All 294 inputs match committed build source before/after build and
run, with a complete prebuild source archive. Fresh native DID exactly matches
control. Observer preserves original bodies and startup/data/memory structure.
Candidate ordinary and observer have identical complete round rows, per-canister
state, latency, packing and certified tips. Both finish all 19,200 workflows,
594,000 visits, 202,800 attempts, 180,000 endpoint deliveries, 27,600 blocks and
360,000 frames; verify 1,024 deterministic block samples and all 16 tips 1724.
Pending workflow/transport/permit tails and traps are zero. All callback and
private Wire timer entry counts close. HRRT remains heap-only with unsupported
upgrades. Workers are reaped and targets released; no additional run is claimed.

Evidence is outside the source tree, under `rrt/tmp/hrrt/borrowed-receive-evidence/`:

- `full16-vs-direct.json`: `8030b88d091ebcf2ffd4de6fc78ac0aec05a16bb85a8fdc9592253792b90deda`.
- `full16-vs-selected.json`: `044511dc2fcf9007d0b3a02075b8ce467739624db8f148717460af7eec46ea0b`.
- `full16-pair-memory.json`, build/package/native/metadata/process receipts and
  `hrrt-source-before.json.gz` preserve the source and measurement details.

Raw runs under `rrt/tmp/perf-round8/hrrt-borrowed-receive-tail-full-{ordinary,observer}-16/`
have SHA `9fd841e97dfad5d4d8cc185dc12f3acdb6a8822744fd65a81f1a8340b68d67ed`
and `5be19b9011b114043799853df490024cc4538160152e7564307b9e4ac7084919`.
Ordinary/observer artifacts at `rrt/tmp/hrrt/fourcans-borrowed-receive(-outer)/`
have SHA `94c407a42a6235c8cfce720ec3b394a5206a839ecb4281344c77cf51f3d9822d`
and `08bbc40579dc2475a7f2de419002bb1e707695595f120031dfe524d033972f81`.

Independent source/artifact/raw review PASS:
`borrowed-receive-evidence/independent-heavy16-review.json`, SHA
`4bf36f6ca8ff023422cb02bc51d82f541d524fc1c272e1853c05e2f7a44b6466`.
The source note correction and this report follow the measured freeze; runtime
remains a5f/c7f. No main runtime import is claimed.
