# Stable-memory capacity foundation

Source checkpoint: factory `9386ed0117ed78188d05cfd4ce760c320bbe66d9`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product source is unchanged.

## Boundary and downstream use

Stable memory is a separate physical address space from Nyxus retained/runtime
Wasm heap pages. The production `StableMemory::acquire` safety contract grants
one capability exclusive authority over **all** stable memory for its entire
lifetime, including between Store scopes. `StableCapacity` caches that domain's
physical page length; it is not a second allocator and does not grant record
ownership. Hylix consumes a `Memory` provider. Minima's arena owns one physical
provider; its Hylix adapter maps virtual contiguous pages through the same
authority. Minima also retains allocation metadata in Nyxus `Rc`/`Vec`; its
downstream proof will need both branches of the foundation.

The checked cache interface is useful to a downstream stable allocator: a
successful growth gives the exact page-rounded accessible byte length; rejected
requests never claim a larger cached region. It does not establish allocation
non-overlap, initialized record bytes, ownership, commit ordering or schema
migration correctness. Those remain separate consumers and proofs.

## Exact arithmetic contract

The page size is 65,536 bytes. Valid cache states are exactly those produced by
`new(pages)` with `0 <= pages <= floor(u64::MAX / 65536)`, including the maximum
representable aligned capacity. Constructor inputs, requested byte lengths and
optional callback responses range over their full `u64` domains. The independent
oracle uses `u128` arithmetic to avoid assuming the implementation's checked
addition, rounding or multiplication.
The callback is assumed to return normally with its chosen `Option<u64>`; its
body, panic behavior and physical side effects are not verified by this cache
arithmetic theorem.

| Condition | Result | Cached bytes | Callback |
| --- | --- | --- | --- |
| Request already fits | Success | Unchanged | Never |
| Rounded capacity exceeds `u64` | Overflow | Unchanged | Never |
| Growth callback returns `None` | Exhausted | Unchanged | Once, exact positive page delta |
| Callback returns a different previous page count | LeaseChanged | Unchanged | Once, exact positive page delta |
| Callback returns the expected previous page count | Success | Exact rounded capacity | Once, exact positive page delta |

The callback count and delta come from the callback passed into the actual
production method. The proof does not invent an unconnected event count.
Constructing a valid state and preserving its invariant in one arbitrary
transition supplies mathematical induction over finite cache histories. It
does not prove an unbounded history of physical VM effects.

## Physical effects and failure

An unchanged cache after `LeaseChanged` does **not** mean physical memory stayed
unchanged. If another authority has grown stable memory, this capability can
request another physical growth, receive an unexpected old page count, then
reject the result while keeping its old cache. The adapter witness starts with
zero pages, grows one page outside the capability, then asks the stale cache
for two pages: physical memory reaches three pages, the cached length stays
zero and the adapter reports `Corrupt("stable capacity lease changed")`.

The method returns an error; it does not itself promise a trap or physical
rollback. Caller abort behavior and IC execution/upgrade atomicity are distinct
contracts. There is no local rollback journal and no multi-message migration
protocol in this work.

The explicit scalar primitive model follows the
[IC stable-memory System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory):
page counts use 64 KiB pages; a successful `stable64_grow` returns the previous
page count and failure returns `-1`. The model admits any resource failure and
rejects unrepresentable byte capacities. It does not implement or verify the
VM, stable bytes, zero initialization, out-of-bounds traps or read/write pointer
conversions. The complete production adapter implementation is retained when
staged, but only acquisition, length and growth are exercised.

## Source linkage and scope

`verification/tools/stable_capacity.py` stages the complete production
`stable_capacity.rs` verbatim and appends only a proof child module. Adapter
selection preserves complete production `StableMemory` and implementation
items byte for byte; the surrounding trait signatures and System API count
semantics are explicit proof infrastructure. Inputs and staged bytes are hashed
before and after every run; generated output remains ignored.

The pinned Kani backend is native `x86_64-unknown-linux-gnu`, version 0.68.0,
Rust `1.100.0-nightly (8925ea358 2026-08-20)`, CBMC 6.11.0. Full-width `u64`
reasoning is **not** a wasm32/wasm64 ABI proof. These methods use scalar `u64`
page/byte arithmetic; actual Wasm imports, VM execution and pointer-sized
read/write behavior are outside this checkpoint. No production annotations,
runtime branches, layout changes or verifier dependencies are added to the SDK.

## Reproduction and qualification

Use the already prepared immutable tool installation through the runner. Do not
invoke the raw Kani launcher, even for help; do not run setup or update in a
component worktree.

```sh
python3 verification/tools/stable_capacity.py direct
python3 verification/tools/stable_capacity.py direct-negative
python3 verification/tools/stable_capacity.py adapter
python3 verification/tools/stable_capacity.py adapter-negative
python3 -m unittest discover -s verification/tools -p test_stable_capacity.py
```

The default invocation runs `direct`. Both positive suites pass with every
mandatory cover satisfied; each negative suite fails only its designated false
assertion. No backend argument warnings occur in these four suites. The complete
inventory and witnesses are in [the proof manifest](../../proofs/stable/README.md).

Optional `contracts-experimental`, `bad-producer` and `bad-consumer` invocations
exercise Kani's experimental function contracts. The positive inventory requires
both producers and the client consuming their summaries. The wrong producer is
bound to the exact failed transition postcondition, function and source clause;
an unrelated failed assertion cannot qualify it. Runner tests reject missing
producers, incomplete/vacuous reports and an incorrectly identified control.

**Reusable contract composition is not qualified.** The pinned backend prints
`not enough arguments, inserting non-deterministic value` inside its own
`enter_contract_clause` / `exit_contract_clause` calls to
`usize::saturating_add` / `saturating_sub`. Those calls maintain the depth used to
dispatch calls inside and outside clauses, so a green summary alone cannot
establish the intended abstraction. A matching isolated rerun of the existing
allocator `contracts` suite exhibits the same warnings. Its previous reusable
composition claim also needs withdrawal; the direct source proofs are separate.
The experimental output explicitly reports `qualified: false`; it does not
export a qualified callee contract to another proof. No tool installation or
upstream verifier source was modified to obtain these results.

No product bug was found in this stable-memory checkpoint. The physical-growth
mismatch witness is expected behavior after deliberately violating `acquire`'s
exclusive-authority requirement. Remaining lower-layer obligations are real
Wasm import/ABI qualification, byte read/write bounds and pointer conversion,
exclusive capability lifetime enforcement by callers, and VM/caller abort
semantics. Higher-level allocator/engine proofs can use the arithmetic theorem
as a documented premise; they cannot claim mechanically checked summary reuse
from the experimental suite yet.
