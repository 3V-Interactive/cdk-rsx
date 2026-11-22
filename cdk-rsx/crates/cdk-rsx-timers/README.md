# Canister timers

One-shot and periodic async timers, driven by the IC global timer and bounded
self-calls. `set_timer`, `set_timer_interval` and `set_timer_interval_serial`
return a `TimerId` that `clear_timer` can cancel. The serial variant skips a tick
when its previous invocation is still running.

Recreate transient timer registrations during application restoration. A
bounded self-call timeout leaves the occurrence's outcome uncertain. An
eligible retry may execute the same occurrence again. Make periodic handler
effects idempotent and use an application-owned operation identity when an
effect needs deduplication. Only a regular tick schedules a successor.
[Timer API](src/lib.rs) · [SDK upgrade rules](../cdk-rsx-store/docs/upgrades.md)
