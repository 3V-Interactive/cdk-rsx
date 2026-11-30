# Used-equipment marketplace

Astra 6.2 Max used the packaged app-create, app-evolution, and Takt evolution
skills. The shipped Chat and Quickstart examples led to Takt JSON, Reactor
startup, and Store owner wiring. The lock resolved 142 external registry
packages. The agent checked all 4,965 staged package file hashes. Source,
frozen V1, and the runnable generated-client rehearsal stay in
`playground/xx3-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

The marketplace and mock ledger ran on separate local application subnets.
The ledger committed 287,500 mock cents and returned an empty inner reply.
The order showed `PaymentUncertain` and the item stayed reserved. A buyer
looked up the receipt using the original saved operation bytes. Reconciliation
settled the same Takt execution with one debit request, one debit, and one sale.

| State during the old image's KEEP check | Call and timer callbacks | Result |
| --- | --- | --- |
| One incoming addressed reply and one Reactor completion | 0 and 0 | Reactor refused pending addressed transport |
| Transport drained, order still uncertain | 0 and 0 | App refused an unsettled checkout |
| Receipt lookup in flight | 1 and 0 | SDK refused live callbacks |

The refusals preserved the Running module. The addressed refusal also
preserved the pause and queued reply. After full drain, V2 resumed dispatch
automatically. The original client read the retained order and full 12-row
catalog page, and V2 issued a buyer-only pickup ticket and completed a fresh
purchase. The receipt stayed readable past workflow result retention. The
recorded prepared images matched the installed report. Independent payment
timeout recovery and real ledger integration were outside the exercise.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `7dd0774c7137fd9f38fb62573db8d17b400c3425288a4765323add2806fc9024` |
| Prepared V1 wasm64 | `69a8673083b3eea8c735bbf64e8ae0ffcc6d768471a9c5ec4f3a359e2b24c538` |
| Prepared V2 wasm64 | `4d2753e0d55a79813fcbd967120cb8b221daae49e8fabfbb21894bd9dca0f6f9` |
| Original V1 generated client | `24e527691ee5a6ff1c8da4af410fc439c0c8757f54f21daf49bcdcbd776b540f` |

## Authoring findings

- A retained `Option<u64>` failed with `native enum requires an explicit
  tagged representation`. The agent reproduced it in a small owner edit and
  used explicitly tagged persistent states. Store already documents the
  representation rule. A field or reflected type path would make the
  compiler diagnostic more actionable. [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)
- The public server expired at its 60-second idle TTL during the first
  V2 build. The passing runner read the paused order every ten seconds while
  building. Separate subnets let the runner observe a live receipt callback
  that had already retired by the pause in the single-subnet trial.
  [Archive timeout reproduction](xx6-local-history-archive.md#authoring-findings)
