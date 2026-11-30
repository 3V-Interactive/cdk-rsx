---
name: cdk-rsx-takt-evolution
description: Evolve a Takt workflow definition or rehearse KEEP with admitted work still pending.
---

# Evolve a Takt workflow

Read `docs/evolution.md` in the app's resolved `cdk-rsx-takt` package.
Use the package's `manifest_path` from `cargo metadata --locked --format-version 1`
or the corresponding crate in the SDK release bundle.
For a runnable generated workflow and pending-work KEEP, see
`examples/takt-pending/README.md` in the tools bundle. For addressed Reactor
calls, use **Keep a queued Reactor reply** in the evolution guide and the
queued-reply rehearsal in `examples/rrt-chat/README.md`.

Confirm the app phase using the app evolution workflow. Inspect each saved
execution's definition, task, wait or address. Choose which existing
executions finish on their installed definition and which have a supported
conversion checkpoint. Pin the old code and owner contract accordingly.

Rehearse a populated KEEP at the supported boundary. Check that existing
execution IDs and deadlines survive, that new starts use the new definition,
and that physical-callback refusal and failed admission preserve the old
installation. Use the installed root's `set_dispatch_paused` switch as
described in the resolved `cdk-rsx` package's `docs/dispatch.md`. Check that
an eligible queued request is sent once and a known saved reply is consumed
without a resend after automatic resume. When the app uses Reactor delivery,
test its separately supported transport boundary and the exact request bytes.

For changed peer methods, keep Wire budgets comfortably above expected traffic
and test proposed tighter limits with the largest legal envelopes. Use
**Limits and owned values** in the resolved Wire guide.
