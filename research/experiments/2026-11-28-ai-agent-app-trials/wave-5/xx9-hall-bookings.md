# Community hall bookings

An organizer holds a room, renews once, confirms, or releases it. Another
organizer sees the room as busy. A stale hold ID cannot release a replacement.
The private Nyxus owner retains the schedule and ordered deadlines. A transient
SDK timer reads the earliest retained deadline, expires a bounded batch, and
registers the next wake after closing the Store frame.

## Installed rehearsal

The Git-free app resolved 23 SDK archives and IC Wire 0.34.0 and used both
packaged application skills. A fresh V1 prototype passed ownership, renewal,
confirmation and stale-release checks. The local production rehearsal froze
V1 and its generated client, then seeded 50 maximum-title bookings. The full
48-row reply was 5,000 bytes and the largest legal request was 102 bytes. The
client continued to the two remaining rows. An oversized 409,601-byte raw
request failed the installed Wire byte check.

The controller paused timer dispatch and successfully tested manual resume.
In the later paused upgrade trial, a deliberate restore trap left V1 and two
durable deadlines intact and kept dispatch paused. Both candidates matched
the baseline compiler policy. Running KEEP to V2 then reopened dispatch,
expired the due hold once, and rearmed the future deadline. The original
client read the retained page and confirmed a fresh replacement. The V2
client observed the tagged `renewable` field absent on V1 and present on V2.

The precise-time replay renewed one nanosecond before the deadline and
refused renewal at equality. It used the pinned local PocketIC clock endpoint
with a raw JSON integer to preserve nanosecond precision. Clock readback before
and after ingress verified the exact boundary. An independent replay from the
original builds passed.

## What the agent changed

- The timer README describes transient registrations. The agent combined
  that with the typed root and the controller guide to rebuild the wake from
  durable deadlines during restore. A packaged example of a private timed
  owner could show the complete clear, restore, rearm and idempotency recipe.
  [Timer guide](../../../../cdk-rsx/crates/cdk-rsx-timers/README.md) ·
  [Controller switch](../../../../cdk-rsx/crates/cdk-rsx/docs/dispatch.md)
- The generated client and PocketIC host helper needed application-specific
  constructor and transport setup. The shipped Quickstart contains the
  components. A short adaptation example could show the runtime import and
  where Node resolves the bundled host dependencies.

## Replay inputs

The ignored `playground/xx9-wave5` app includes `README.md`, `NOTES.md`, and
`test/rehearse.sh`. The runner builds V1, V2 and the restore fault from the
same real paths and uses distinct artifact directories. It also has a
prototype-only mode. [Common release and tool identities](overview.md#release-inputs)

- Cargo lock SHA-256 `b32eb62954b1a45d507bc687ae3d9a87b9345a27290bd4f936e838e1f0702041`.
- V1 Wasm SHA-256 `ee3024b06e01328661a194358425a5e3eb40a6aaec836fb5ac13dd4b9b6b694a`.
- V2 Wasm SHA-256 `a315671346ee0c4552dedd8886bd8c9bc57dedf9d0a781bbdb31b84888e8a6f5`.
- Restore fault Wasm SHA-256 `8b1461f1312789dfffa01a81c9cba498fad5b2f6153214c2fb19f6888df31c42`.
