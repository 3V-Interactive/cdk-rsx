# Check Vec, Queue and receipt retention

Use [OwnerSequences](../../proofs/app-kit/OwnerSequences.tla) from either
[model target](app-kit.md#choose-a-proof-target). Project each collection to
a sequence in logical iteration order, front first. Elements can be records,
tuples or other application values. A reducer can check its own invariant
on the sequence and separately check the reply and the next state.

## Choose the retention rule

For a recent activity feed, `Q!Window(Append(feed, item), limit)` keeps the
last `limit` entries. Zero capacity yields an empty feed. Dropping the
oldest item can lose a live receipt if the same policy is used for retries.

The [receipt example](../../proofs/owner-sequences/ReceiptQueue.tla) protects
each effect until the request expires. The application defines the request
identity and compares the fields that affect the outcome.

```tla
Q == INSTANCE OwnerSequences
Key(v) == <<v.sender, v.nonce, v.until>>
Expires(v) == v.until
Same(a, b) == a.amount = b.amount
Decide(receipts, proposal, now, limit) ==
    Q!Admit(receipts, proposal, now, limit, Key, Expires, Same)
```

Here a proposal includes a tentative receipt serial. Only a `"new"` decision
commits the effect, removes expired entries and appends the proposal.
A `"duplicate"` returns the original serial, even if the table is full.
`"conflict"` rejects a different amount for the same live identity.
`"expired"` rejects requests at or past their deadline before lookup.
`"full"` refuses a new identity when all slots are live. Each decision
returns `[kind, state, receipt]` with the next sequence and either a singleton
receipt or `<<>>`. Only new and duplicate requests return a receipt.

Use `Q!AdmitFIFO` with the same arguments for a fixed ring that replaces
only the head. It keeps expired records until an insertion needs the slot.
At capacity, a live head blocks a new effect even if a later record has
expired. An expired head may be replaced at exact expiry. A key retained
with a different deadline conflicts. The model uses a sequence for lookup.
The application can maintain a bounded key index and inspect just the
victim for eviction.

The owner starts with unique keys and a fixed nonnegative capacity. Bind
the sender, amount and absolute deadline to the authorized request. Assume
monotone time and an atomic commit of the effect and receipt. In this example
a later deadline gives a **different** identity. If the nonce can never be
reused, add a durable replay fence such as a per-sender high-water mark with
an ordering rule. Model callbacks and uncertain remote effects separately.

## Use the operations independently

| Expression | Result |
| --- | --- |
| `Q!Get(s, i)` | Zero-based read, `<<value>>` or `<<>>` if absent |
| `Q!Insert(s, i, v)` | Insert before offset `i`, allowing `Len(s)` |
| `Q!Remove(s, i)`, `Q!Replace(s, i, v)` | Edit an existing offset |
| `Q!PushFront(s, v)`, `Q!PushBack(s, v)` | Prepend or append one value |
| `Q!PopFront(s)`, `Q!PopBack(s)` | Record with next `state` and optional `reply` |
| `Q!Take(s, n)`, `Q!Drop(s, n)` | Keep or remove up to `n` leading items |
| `Q!RetireFront(s, n, Accept)` | Record with remaining `state` and `retired` prefix, stopping at first rejection or budget |
| `Q!Live(s, now, Expires)` | All unexpired entries in original order |
| `Q!Unique(s, Key)` | Every projected key occurs at most once |

Model invalid edit requests as explicit refusals before calling an edit.
Out-of-bounds edits assert. Supply a pure acceptance predicate to prefix
retirement. If deadlines are unordered, an expired item can sit behind a
live one. Prefix retirement can then reclaim less space than `Live`.

## Reproduce the checks

Use the [pinned jar](async-delivery.md#run-the-checks) and fresh output paths.

```sh
cdk-rsx model export --target portable kit
cdk-rsx model check --target portable --tlc-jar "$jar" \
  --model kit/verification/proofs/owner-sequences/ReceiptQueue.tla \
  --witness NeverFull --witness NeverConflict --witness NeverReplay \
  --witness NeverReuse --witness NeverExpired --witness NeverBlockedTail \
  --witness NeverFifoReuse --out-dir receipts
```

TLC visits 2,946 states across both policies with two slots, times 0 through 2, two senders,
one nonce, two deadlines and two amounts. The example uses an independent
effect history to check replies, uniqueness, live retention and the activity
feed. The seven witnesses include a duplicate at capacity, refusal with
a live head and expired tail, and repeated FIFO reuse.

From a provisioned SDK checkout with Z3 4.15.4 (64 bit) run the
[comparison](../../proofs/owner-sequences/check.py).

```sh
export RUSTUP_AUTO_INSTALL=0
source tools/env.sh
python3 -B verification/proofs/owner-sequences/check.py --native \
  --jar "$jar" --output tmp/sequence-check
```

The runner requires five mutations to fail their intended invariants.
They charge at expiry, repeat a charge, evict a live entry, recompute a
duplicate reply or compact an expired tail despite a live FIFO head.
[Window.smt2](../../proofs/owner-sequences/Window.smt2)
checks an induction over mathematical indices for arbitrary history length
and fixed nonnegative capacity. Starting empty, one append and any required
front drop preserve the suffix length and each retained element's original
position. Noncommits leave both sequences unchanged. The controls exercise
retention of an old entry and detect dropping the newest entry instead.

The [sequence graph](../../proofs/owner-sequences/SequenceGraph.tla) covers
all 15 binary sequences of length 0 through 3 and 26 actions per state.
The [native fixture](../../proofs/owner-sequences/native.rs) compares
outcomes, replies and successors for all 390 edges with Nyxus and Hylix
Vec and Queue. It implements indexed Hylix Queue edits by moving a prefix.
A separate wrapped Hylix queue checks retirement past a 64-item read window.
Switching a front pop to a back pop must change both reply and successor.
Omit `--native` to run only the model and arithmetic checks.

The arithmetic argument, model and Rust comparison are linked by hand.
The native graph covers sequence operations on these inputs. It leaves
receipt policy integration, allocation failure, upgrades, installed Wasm
and distinct physical layouts with the same logical projection open. See
[reducer graph checks](reducer-graph.md) to compare an application's own
actions and replies.
