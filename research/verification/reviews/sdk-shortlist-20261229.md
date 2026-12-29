# SDK fixes selected for a fresh start, 29 December 2026

Baseline `v0.1.5`, commit `732401aa9d9a412398bb26a3b8589161cd480241`,
SDK tree `4c28d94042d769643ad97a0d17be1956ec885241`. Numbers refer to the
earlier bug record. The selection criterion is a failure under supported use
that can escape an application's tests and workflow model.

| Record | What a correct app can miss | Expected SDK behavior |
| --- | --- | --- |
| 2 | Repacking a valid input for a Wait can add a byte. A blocked control node has no task to resolve and holds admission forever. | Finish an oversized control transition with Capacity. Preserve uncertainty when an action already ran. |
| 17, 46 | A legal retry wakes or dispatches late. The scheduler blocks instead of handling the saved error, even after an authoritative resolution. | At expiry, apply failure policy to a known error, preserve uncertainty and issue no call. |
| 19 | A late native success overtakes a queued retry. After the callback retires, the stale queue entry prevents KEEP. | Check each live dispatch against its queue and ignore work that dispatch itself would discard. |
| 6, 7 | A future changes waiters, then callback cleanup cancels the old waiter. Cancellation of a second in-flight call can also leak its method. | Follow the current waiter and retain the original method through callback retirement. |
| 22 | A transient management rejection can follow an effect, such as a timeout while stopping. | Distinguish whether a retry might succeed from evidence that nothing happened. |
| 43 | A routine stop can refuse a dispatched one-shot before handler entry. The task disappears on restart. | Preserve the still-pending one-shot during stopping. |
| 47 | The generated retry model uses a rejected automatic backoff date as the operator's earliest retry time. | Explore earlier legal manual retries too. |

Keep periodic timer policy and zero delays unchanged. Never reinstall one
canister of a live fleet. A deliberate full reset discards the whole fleet.
No recovery protocol for a partially erased fleet is in scope.

The IC source review used checkout `49a94778d9aff90139cadc4f9c14b98b2aae42a4`
with local modifications. It covered stopping, management timeouts and
callback rollback. The PocketIC binary is a separate test input.

## Reproduction and limits

The runtime checks used commit `f14f56fa608ba2488e9e0034ed77883afeaaa9a5`,
SDK tree `17733abf41e9f99f456be3ccb3f73d806b36a7a7`. The timer runs
used PocketIC SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

* Native regressions reproduced the retained admission slot, the expired
  retry, the false KEEP corruption, both callback ownership faults and the
  incorrect clean classification on 0.1.5. The callback tests supply the
  rolled-back state that cleanup receives. They do not simulate peer effects.
* The installed timer fixture crossed a round boundary. On 0.1.5, seven of
  24 handlers ran and the IC rejected the remaining 17 calls. All 24 ran
  on the candidate and the count stayed at 24. This covers stop, wait for
  stop, then start. A start that cancels stopping before the reject callback
  can hide the reason for a code 5 rejection.
* The old generated retry model exhausted 340 distinct states without an
  early manual resend. With the new timing rule TLC reaches it through
  ResolveUnknown, Wake and Retry. The composed model also reaches a Wait
  capacity failure and a definite refusal at expiry. These are bounded
  witnesses. Payload sizing still depends on the application's values.

The generator already checks that a Wait payload can be repacked for the
next step. An application can supply its own size function. The result can
vary by value and progress variant, so the existing size check remains.
The SDK adds no timer-registration checks or retained formats.

## Matched Heavy16 run

The harness rebuilt the baseline because the existing cache had a different
workload identity. The measured source closures were
`53900ae43fff78844b0885710430c3e1f99e0caef9a66878dc382ac87227d13e`
for 0.1.5 and
`1f664c34f2215918d1096384794e43c5e722ee9a7a2005c24cb1c3ce43338eaa`
for the candidate. Each completed 18,000 root and 1,200 child workflows,
594,000 steps and 180,000 endpoint messages with no rejection or trap.

| Metric | 0.1.5 | Candidate |
| --- | ---: | ---: |
| Instructions | 94,812,443,622 | 94,814,026,944 |
| Workflow p95, simulated ms | 11,400 | 11,400 |
| Heap capacity, bytes | 504,365,056 | 504,365,056 |
| Stable capacity, bytes | 0 | 0 |
| Physical calls | 2,418 | 2,418 |
| Prepared Wasm, bytes | 2,436,438 | 2,440,061 |

The instruction increase was 0.0017%. The matched comparison passed without
warnings. This measurement covers the stated workload only.

## Verification scope

Kani passed the Takt retry, persistence and KEEP suites with the expected
negative controls. Native tests exercise the new late-success queue case.
The KEEP proof uses constructed queued replies and does not establish that
a late success produces that queue state. All ten workflow model tests
passed. The generated examples now require a terminal typed refusal for
their Fail policy. A separate Pause case still requires operator resolution.

Commit `eaad0232bcd8986824d485dbd983582080024fea`, SDK tree
`91ae9a7fdb39ba4ab21788753de6b9c788195b02`, changed only test expectations,
reviewed source records and documentation after the measured runtime.
All 105 source audits passed. The installed replay matched 40 checkpoints.
It includes the expected counterexample to permanent deduplication after
receipt eviction. Neither these checks nor the local upgrade rehearsals
qualify release archives.
