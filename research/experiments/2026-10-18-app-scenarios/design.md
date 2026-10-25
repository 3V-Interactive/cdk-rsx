# Ordinary application endpoint comparison

Four controls run identical scalar business rules: RSX retained Map, RSX stable
Map, ordinary Rust BTreeMap under RSX, and upstream ic-cdk StableBTreeMap. Public
methods are typed transfer, checkout and preview, not a generic benchmark request.
RSX uses one declarative root attaching an opaque market module with accounts,
inventory and receipts. Business failures are validated before persistent writes.

For scale N, populate N account balances, N inventory counts and max(10,N/10)
historical receipts, all u64/u64 maps and the same shuffled even-key history.
This explicit 2.1N-record workload keeps the ordinary-heap control within the
current 14-MiB runtime arena without silently reducing any control's population.
Heap exhaustion is a reported failure, never permission to change its allocator.

Measure successful transfer (receipt miss, two balance gets, two replacements,
one new receipt), successful three-item checkout (receipt miss, buyer and three
stock gets, balance and three stock replacements, one new receipt), duplicates,
rejections with unchanged state, and preview with point lookups plus receipt
absence. Fresh populated snapshots isolate trials. Every measured sequence begins
with exactly one ordinary no-op update; no query occurs between sequence calls.

The benchmark-only observer wraps the actual generated exports after original
function return. All business methods share three aggregate counters and no-op
has separate counters. Full endpoint instructions are primary; whole-call cycle
debits, actual main/stable bytes and exact logical counts are separate. No fixed
no-op subtraction, hidden map prewarming or body-only speed claim is permitted.

Typed PocketIC16 calls validate exact responses and touched state against an
independent in-runner model. Population is verified before the first snapshot;
success, duplicate and rejected operations verify balances, stock, receipts and
counts afterwards. Three sizes (100, 10000, 100000) and three trials are intended.
This is a controlled application-operation comparison, not a production financial
service or proof that the current ordinary heap profile scales to arbitrary size.

The final campaign also includes three 32-call distributed traces, with rank
shuffle seed 0x9e3779b97f4a7c15 independent of population order. Each selects
32 distinct sender pairs or buyers/SKU combinations and unique operation IDs.
Four distributed previews include missing stock. The raw actions preserve the
exact trace; all controls use it unchanged. Three trials repeat that input set
for reproducibility rather than claiming 96 independent inputs. One no-op
precedes each full trace and all32 calls contribute to its per-endpoint mean.
