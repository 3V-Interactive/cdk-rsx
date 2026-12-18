# A transfer from the Rust proof to installed Wasm

The [account decisions](../../proofs/typed-dispatch/accounts.rs) are shared
by the [symbolic Rust harness](typed-dispatch.md), a [native driver](../../proofs/installed-transfer/driver.rs)
and a [canister with two private owners](../../../tests/canisters/rrt-typed-dispatch/src/lib.rs).
The canister uses the same unlogged nested dispatch as the Rust proof.
The [recorded transfer](logged-transfer.md) checks Rechain separately.

On a clean checkout use the [root test runner](../../../docs/testing.md)
with the isolated Kani installation, the pinned Rust compiler and Z3,
WABT's `wasm2wat` with memory64 support, Node 24 and the qualified local
PocketIC executable in `POCKET_IC_BIN`. Use a fresh output directory.

```sh
python3 -B tools/test.py run --jobs 3 --task proof:typed-dispatch \
  --task proof:logged-transfer --task downstream:installed-transfer
```

The [comparison](../../tools/installed_transfer.py) checks the build
manifest, hashes the shared Rust inputs and pairs each installed module
with its raw build. The native driver compiles the original `execute`
and `readback` functions with the product compiler. It uses each
specified prestate and checks the local decision, both resulting
balances and both tags against independent widened arithmetic.

## Which claims cover every input?

The fixture keeps `debit` and `credit` out of line on Wasm so their exact
instructions can be identified. No SDK code changes. For each width the
[translator](../../tools/transfer_wasm.py) locates both named functions
in the raw module, checks their body digests against the installed
module and SDK origin map, and requires a common direct caller.
It translates the prepared module's instructions and checks each return
path twice in Z3. The path must be reachable and a violation on that
path must be impossible. Two separate mutations reverse the overflow
test or add on debit. Each must produce the expected counterexamples.

For all `u64` balances, tags and amounts the debit decision refuses zero
and insufficient funds. Credit refuses a sum outside `u64`. Successful
plans carry the original balance and tag plus the exact next balance.
Credit considered alone can accept zero. The Rust tuple checks debit
first.

The translator assumes three valid disjoint memory regions for the return
buffer, account and amount. The two input words are balance and tag.
The result uses byte zero for the Result tag, byte one for the refusal
code on error, and offsets 8, 16 and 24 for the successful plan. Only
the observed loads, stores, integer operations and immediate-return
blocks are supported. Any other instruction stops the check. The
argument trusts this ABI interpretation, the compiler's name metadata,
the SDK origin map, WABT, the translator and Z3.

## Can the caller skip the second write?

The checker also binds the compiled `move_units` caller to both binaries.
It follows the acyclic instruction range from staging the amount to the
local success marker, before the Store frame closes. Both decisions must
use the same request and result slots. The caller must save the debit
plan before credit reuses the result slot.

The check follows both edges of every conditional branch and every
branch-table target within this range. Every path to the marker must pass
16 steps in order. Each decision must be called, take its accepted edge
and save three plan fields. Each install must pass the original balance
and tag checks, then store the matching next balance at offset eight of
its owner. A path to the marker must exist. The checker treats branches
as potentially feasible, so a new instruction pattern or even an
infeasible bypass may require review.

The negative control changes only the decoded caller instructions. It
branches around the credit store for an amount of 17. Both decisions
remain intact. Z3 checks that the debit from 20 and credit to 0 each
accept 17, an amount absent from the installed histories. The checker
must reject a path to success that completes exactly the first 15 steps.
The modified caller runs through the same analysis and is never installed.

This is a control-flow and local-data check for this fixture. It assumes
valid distinct owner bases, disjoint stack space, correctly routed loans
and the expected effects of counter operations and Store helpers. Seeing
two distinct owner locals cannot establish pointer non-aliasing. The check
does not establish which inputs reach the marker, the outcome of an exit
from this range, frame closure, persistence, reply encoding or rollback.
For each owner, the checker matches the complete operands and counts of
the compiled shared and exclusive borrow counter stores. A missing store
or a different destination requires review. This checks the emitted
instruction patterns. The borrow protocol remains a separate obligation.
The [native harness](typed-dispatch.md) checks refusals and ownership
separately under its own assumptions.

## What was observed in PocketIC?

The [observer](../../../tests/pocketic/typed-dispatch.mjs) checks the
installed module hash and queries both owners before and after each
call. Five installations per width exercise 22 updates, including exact
maximum credit, error precedence, amounts above JavaScript's safe integer
range and four traps. For example, sending four from 11 to 1 first
leaves 7 and 5. A trap after the write frame reports those tentative
values. A fresh query must still see 11 and 1. Retrying the transfer
without a trap must then leave 7 and 5.

The native check ends at the local decision. PocketIC supplies the
message rollback evidence. The test requires the tentative values as
well as the unchanged committed state to distinguish a rollback from
skipping the writes. The traces establish these finite histories only.
The runner emits a non-importable summary and separate queries and traces
under `installed-transfer/` in the run directory.
