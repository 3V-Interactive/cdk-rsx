# SDK fixes selected for a fresh start, 29 December 2026

Baseline `v0.1.5`, commit `732401aa9d9a412398bb26a3b8589161cd480241`,
SDK tree `4c28d94042d769643ad97a0d17be1956ec885241`. Numbers refer to the
earlier bug record. The selection criterion is a failure under supported use
that can escape an application's tests and workflow model.

| Record | What a correct app can miss | Expected SDK behavior |
| --- | --- | --- |
| 2 | Repacking a valid input for a Wait can add a byte. A blocked control node has no task to resolve and holds admission forever. | Finish an oversized control transition with Capacity. Preserve uncertainty when an action already ran. |
| 17, 46 | A legal retry wakes or dispatches late. The scheduler loses the saved error even after an authoritative resolution. | At expiry, apply failure policy to a known error, preserve uncertainty and issue no call. |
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
