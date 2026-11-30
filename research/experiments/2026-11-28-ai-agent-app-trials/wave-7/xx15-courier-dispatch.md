# Courier dispatch network

The original Sol 6.2 Max delegate was stopped by an automated cybersecurity
check. Its workspace in `playground/xx15-wave7/` contains the runnable
draft, prepared artifacts, and two installed reports. The SDK stage and
public PocketIC pin matched the wave inputs.
[Release inputs](overview.md#release-inputs-and-control)

## Classification

The first installed attempt stopped at a Node `deepStrictEqual` assertion.
Generated IC Wire records had null prototypes, and the expected fixture
records were plain objects. Their fields matched. A local JavaScript-only
check reproduced the assertion and passed after comparing the copied fields.
The runner's second attempt passed using the same prepared Wasm, generated
client, and build manifest. The observed failure belongs to the app runner.

The passing report shows that Reactor released its exchange permit after
an unusable reply, preserved the queued work, and let the quiet depot
deliver before the busy depot retried. The retry bytes matched and the
busy depot delivered once per job in FIFO order. The populated follow-up
drained all 29 jobs and returned a full 16-row page. The maintained Reactor
fixture has separate evidence for the reply-boundary behavior.
[Reactor qualification](../release-replay/reactor-reply-bounds.md#focused-checks)

| Input or artifact shared by both attempts | SHA-256 |
| --- | --- |
| Prepared wasm64 | `b8953fe26f4591a1da81816e44b7c0c42067f5a0834aefe6569782b6fad28624` |
| Build manifest | `76d98eca01fd391a7d7974c4745a88757b6372d62548b68719c053f691c27504` |
| Generated TypeScript client | `eee517e19a8cacb3aec8377d8f2b27d622bfcda54a9a98c38f3ac607d465f0ee` |

The passing replay was found after an ordinary-delivery follow-up had
started in `playground/xx15-wave7-delivery/`. Cancellation of that follow-up
was requested once the original installed result was verified.
