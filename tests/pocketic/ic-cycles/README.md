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

A attaches 10 billion cycles to a guaranteed-response call. B attempts to
accept 4 billion except when it traps before acceptance. The expected
amounts below follow the [IC message execution rules](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/#message-execution)
and [cycle calls](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
in the interface specification.

| Case | Committed to B, billions | Refunded to A, billions |
| --- | ---: | ---: |
| `reply`, `reject` | 4 | 6 |
| `trapBefore`, `trapAfter`, `replyTrap` in the same execution | 0 | 10 |
| `laterTrap` after B commits, calls itself, tries to accept the rest in its callback and traps | 4 | 6 |
| `callbackTrap`, `cleanupTrap` on A after B replies | 4 | 6 |

The report's `kind` describes B's response. Explicit reject is code 4.
Each callee trap must give code 5 and the intended diagnostic. A reads
`msg_cycles_refunded128` on both reply and reject. When A's reply callback
itself traps, it encodes this amount in the trap diagnostic before its
writes roll back. The `cleanup` flag records whether A's cleanup committed.
The peer's `accepted` and `suspended` fields come from its committed memory.

Both balance deltas are checked separately. `callerCost` and `peerCost`
are residual costs after accounting for the value transferred. Their
magnitudes depend on the execution environment. This bounded probe covers
a single application subnet with fees, sufficient balances and no message
loss. It does not characterize best-effort timeouts or the full fee schedule.
