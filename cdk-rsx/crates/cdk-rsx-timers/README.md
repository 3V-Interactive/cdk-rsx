# Canister timers

One-shot and periodic async timers, driven by the IC global timer and bounded
self-calls. `set_timer`, `set_timer_interval` and `set_timer_interval_serial`
return a `TimerId` that `clear_timer` can cancel. The serial variant skips a tick
when its previous invocation is still running.

Timer registrations and futures are transient: they do not survive upgrades.
Recreate them during application restoration. Periodic handlers must tolerate
duplicate execution after a self-call timeout; timer delivery alone does not
provide business idempotency. See [the API source](src/lib.rs) for scheduling,
cancellation and shutdown rules, and [SDK upgrades](../cdk-rsx-store/docs/upgrades.md)
for the full drain and restoration boundary.
