# Attached cycles across IC message boundaries

[Run the probe](run.mjs) with Node 24, the [pinned PocketIC host
dependencies](../README.md), the qualified local PocketIC binary and
`wat2wasm` on PATH. The runner compiles [one Wasm module](turns.wat) in
memory and installs a fresh pair of canisters for each case. This tests
the IC System API directly. It requires no application SDK or Wire build.

From the repository root, set `POCKET_IC_BIN` to an absolute path and use a
fresh result file.

```sh
source tools/env.sh
mkdir -p tests/tmp
run=$(mktemp -d tests/tmp/ic-cycles.XXXXXXXX)
node tests/pocketic/ic-cycles/run.mjs "$POCKET_IC_BIN" "$run/result.json"
```

A attaches 10 billion cycles to B. B attempts to accept 4 billion except
when it traps before acceptance. Eleven cases use guaranteed responses
on one application subnet. The last uses a bounded wait across two
application subnets.

| Case | Committed to B, billions | A's callback refund, billions |
| --- | ---: | ---: |
| `reply`, `reject` | 4 | 6 |
| `trapBefore`, `trapAfter`, `replyTrap` in the same execution | 0 | 10 |
| `laterTrap` after B commits, calls itself, tries to accept the rest in its callback and traps | 4 | 6 |
| `callbackTrap`, `cleanupTrap` on A after B replies | 4 | 6 |
| `afterReply`, `afterReject` accepting in the same execution after staging the response | 4 | 6 |
| `noResponse` returns without replying or calling a peer | 4 | 6 |
| `deadline` expires after B commits | 4 | 0 |

The [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
specifies zero availability after reply or reject. The two
`after…` cases check the behavior observed on the pinned PocketIC
binary. The [TLA+ model](../../../verification/docs/workstreams/ic-cycles.md)
explores both interpretations. Accept before replying or rejecting
in application code.

The report's `kind` describes the response delivered to A. Explicit reject
is code 4. Both a callee trap and a normal return with no response can
give code 5. The probe checks the diagnostic and B's committed state.
The [IC execution rules](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/#message-execution)
allow that normal return to commit. A reads
`msg_cycles_refunded128` on both reply and reject. When A's reply callback
itself traps, it encodes this amount in the trap diagnostic before its
writes roll back. The `cleanup` flag records whether A's cleanup committed.
The peer's `accepted`, `savedAvailable` and `suspended` fields come from its
committed memory. A trap can roll back the saved availability observation.

Both balance deltas are checked separately. `callerCost` and `peerCost`
are residual costs after accounting for the value transferred. Their
magnitudes depend on the execution environment. In `deadline`, the runner
checks that B has accepted and A has no callback yet, advances time by
four seconds on a two-second bounded wait and checks for `SYS_UNKNOWN` (code 6).
After three more ticks A has recorded one callback. The net debit bounds
are consistent with a separate balance credit. They cannot establish its
exact route or amount. Never assume such a credit arrives.
