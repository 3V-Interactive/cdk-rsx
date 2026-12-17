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
