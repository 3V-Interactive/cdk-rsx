# RRT IC Wire: matched heavy eight-canister result

The first complete Wire run reduces whole-entry instructions by **15.50%** against
selected `f297780a`, with identical application work and benchmark settings.
Ordinary completion falls from 130 to 114 simulated rounds. Source, canonical
artifacts and the completed run have independent review receipts in the
[qualification packet](qualification/ic-wire-heavy8-2026-10-19/receipt.json).

| Metric | Selected Candid/CandidX control | Native Wire |
| --- | ---: | ---: |
| Whole-entry instructions | 648,637,181,992 | 548,096,775,754 |
| Ordinary simulated rounds | 130 | 114 |
| Physical peer batches | 2,726 | 2,518 |
| Ordinary charged cycles | 1,502,459,439,292 | 1,282,108,569,301 |
| Admission-to-completion p50 | 63.6 s | 53.4 s |
| Admission-to-completion p95 | 72.6 s | 60.6 s |
| Maximum latency | 73.8 s | 63.0 s |
| Ordinary Wasm file | 6,044,840 bytes | 5,291,218 bytes |

Ordinary cycle charges fall 14.67%. Ordinary and observer rounds, batches and
latency bounds agree in both arms. All 19,200 workflows, 594,000 visits, 202,800
attempts, 180,000 deliveries, 27,600 blocks and 360,000 offered frames finish;
there are no retries, rejected ingress, traps or pending transport/callback tails.
The same 512 sampled blocks pass typed canonical decoding, independent parent/hash
checks and certificate checks. The control's published certificate for canister 2
covers index 3,291; the candidate certificates all cover index 3,449. This does not
claim that every control certificate represented its latest block.

This is the explicitly requested protocol change. Internal Takt messages,
Reactor batches/ACKs/continuations, SDK timer units and Rechain action payloads
use pinned `ic-wire` 0.4.4. Their bytes differ from Motoko Candid/CandidX. Public
application endpoints and required management interfaces retain Candid. Rechain
keeps its V2 parent/payload hash framing, source versions and certification paths;
financial identities and retained retry bytes remain exact within the new format.
There is no old-format reader, fallback or queue conversion. Named zero-extent
protocol fields change the compiled root contracts before old bytes can be read.

Reactor serialization still occurs at the existing deferred first poll, borrowing
the prepared packet. Scheduling, zero-timer continuations, the 500-million
instruction budget, callback permits, ACK prefixes and retry policy are unchanged.
The run uses eight canisters, 1,000 ingress requests/second for 30 arrival rounds,
600 ms rounds, concurrency 4,096, 1,024 frames/batch, a 1.9 MB batch bound and 40
callback units. This measures the complete conversion; entry-category changes do
not isolate an individual codec or allocation mechanism.

The observer sum includes receive, turn, ingress, reply, global-timer, timer
executor and timer-scope reply entries. It preserves all 4,455 original Wasm
function bodies. The aggregate allocated Wasm memory length after drain is 13 MiB
lower; initial lengths and stable lengths are unchanged. These are IC memory
metrics, not live Store bytes or resident host memory.

The frozen runtime is `5938b760`, composed from `05df3c3d` (Takt/apps), `6bb9bcb0`
(typed block verifier/harness), `0366bf51` (SDK Wire/raw endpoints), and
`5938b760` (Reactor/Rechain). All 573 compiled inputs stayed unchanged. The fresh
native interface and raw Wasm stages overlap: 94.27 s and 145.35 s respectively,
146.08 s total. Linking the typed host verifier then takes 3.54 s. The ordinary
artifact is `568553b6cd4cb8f5505240d5858eb74172e08d130e2a4f88f5f66676e1cd180d`.

The separate host-only `e9744be6` fix selects a short PocketIC temporary path via
`RRT_PIC_STATE_DIR`; it changes no offered work, round ordering or simulator
settings. Both runs pin the same updated harness before launch. The native
Reactor/Rechain gate passes 79 tests; four Rechain example tests also pass. The
packet preserves the stale test-field compile failure and zero-integer conversion
failure fixed before the frozen build.

As requested, iteration runs heavy RRT/HRRT workloads; broader SDK/API and other
benchmarks are deferred. The heavy fixture does not exercise archive provisioning
or KEEP. The archive upgrade Wire-unit/root-decoder cleanup is a separate,
unmeasured continuation and must not be attributed to this artifact. Market
example conversion likewise proceeds separately. No new archive lifecycle,
Chat, full-sixteen or broad-suite qualification is claimed here.
