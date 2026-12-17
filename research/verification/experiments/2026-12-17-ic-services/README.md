# HTTP, management calls and callback boundaries on the IC

Sending one replicated POST can cause multiple deliveries. Sending the
same inbound HTTP request twice can run two updates. In both directions
the business key, authorization and expiry need to survive independent
transport attempts.

| Question | Finding |
| --- | --- |
| [Can an older request overtake a retry?](turns.md) | For one sender and receiver, the older request executes first or drops. Responses and later work can reorder. One callback failure need not close an incoming call. |
| [Can an unknown outcome still credit cycles?](cycles.md) | The callback reports zero refund. The balance can receive a separate credit. There is also a difference between the specification and the tested implementation for acceptance after staging a reply. |
| [What happens if a stop times out?](management.md) | The waiter fails while the target can remain stopping. Restart cancels unresolved waiters. |
| [What reaches the update after an HTTP upgrade?](gateway.md) | The gateway forwards the original input. The reviewed implementation can also fall back to uncertified streaming for a long query response. |
| [When can an external POST take effect?](outcalls.md) | A provider effect can precede a failure or follow a timeout. The response budget and the callback buffer have different bounds. |

## What was checked

The initial harness revision was `4507930a31708f4de112f539515fdf4767fbe6fe`,
SDK tree `1351abe556bfe30ca145ee5e75cd83a966dfddcd`.
The [source pins](../../../../verification/tools/ic_services.toml) cover
45 files in the local IC tree at `49a94778d9aff90139cadc4f9c14b98b2aae42a4`
including local changes, five specification files and six files from two
gateway dependencies. The [runner](../../../../verification/tools/ic_services.py)
compared all four source sets before and after the searches.

The [five service designs](../../../../verification/docs/workstreams/ic-services.md)
passed five safety searches, 39 reachability checks and 36 deliberate
faults. The [gateway](../../../../tests/pocketic/ic-gateway/README.md)
and [management](../../../../tests/pocketic/ic-services/README.md) probes
matched two inbound snapshots and four independent stop and callback
schedules. Without the receipt check the second POST produced two effects.
The outbound GET used a mock supplied by PocketIC. No external provider
or production gateway was exercised.

The [cycle probe](../../../../tests/pocketic/ic-cycles/README.md) checks
twelve more observations, including a two-subnet deadline. The pinned
PocketIC executable has its own identity. The review did not compile the
local replica, prove implementation correspondence or establish unbounded
application safety.

## Packaged rehearsal

The test run used commit `07c6cd7359e9d38aaa33cc5962e50c686bc7c498`
and SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. All 184 selected
tasks passed with the source unchanged. These included the static,
verification and TLA+ suites, five proof audits, native CLI and release
documentation tests, and the downstream payment, service and cycle probes.
The verification suite ran 1,601 tests.

The [packaging tools](../../../../tests/tools/rehearse-packaged-sdk.py)
staged 67 crates with `cargo package --locked --offline --no-verify`.
Outside the checkout, a fresh Cargo home installed the host CLI from the
local vendor directory with `cargo install --locked --offline --debug`.
The installed CLI exported the kit and checked safety and one witness
for each of the five service examples and `CycleCall`. The exported
runner repeated all 80 service searches with all 56 reference files
checked. This exercise covered the host CLI. It did not qualify an SDK
release or publish any packages.

| Input | SHA-256 |
| --- | --- |
| SDK source manifest, 2,153 files | `9e5e23c60f618f0aced956dbbf306716e24aa83696f488c54c4a4af5a8f65f3d` |
| SDK tools archive 0.1.5 | `203d7001530cede91bfbf8747c7590d642334e8f09a59c0e3e16dc851e18d842` |
| CLI crate 0.1.5 | `b0aeb628a5df6f5f18963f41b328f7315cb6e1606e644f581b71432406451e6a` |
