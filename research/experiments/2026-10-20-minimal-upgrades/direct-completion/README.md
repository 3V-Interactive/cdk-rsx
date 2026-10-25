# Direct completion commits

This candidate removes whole Execution/Node clone-and-reinsert operations from
Takt's native/addressed completion path. It keeps the saved representation,
ordinary immutable payload owners and per-workflow Store module unchanged.
It branches from `0e438796`, before the independent NodeTable experiment.

`inspect_key` privately reads only the mapper inputs and Copy metadata. Its
loans end before policy, next-event or reply callbacks. `receive` and
`receive_address` then invoke the same mapper against the original stored node
and mailbox. The reply is freshly validated after that callback, so a nested
resolution still fences the outer reply.

`apply_reply_to` preserves the existing order: finish logical accounting and
remove the timer first, evaluate a custom pure `PayloadSize` with no row guards
while the persisted Node remains unchanged, then commit the accepted transition.
`edit_key` borrows the existing rows for a private synchronous edit; it neither
clones an entire row nor inserts a replacement. `edit_traced_key` stages runtime
accounting outside that borrow, acquires fallible state/node/history loans before
editing, and preserves history key, attempt, sequence and queue publication.
Displaced reply owners leave the edit and are dropped after the guards end.
The fresh outcome stays in an outer Option until every fallible loan succeeds;
a failed history loan therefore also drops that application value after the
State/Nodes guards end.
Address attachment/clearing use the same short edit with Copy address fields.
No row identity changes, raw pointers, new per-record cells or Store ownership
metadata are introduced.

The interpreter, wake/timeout path and normal definition processing retain their
detached clone/callback/save sequence. This avoids broadening the experiment
into a rewrite of every callback boundary. A future NodeTable combination needs
one private `get_mut` that never changes `Node.id`, its sorted key.

The existing phase profile establishes workload relevance: 792,000 scheduled
workflow commands and 178,800 addressed completions in exact Heavy16 work.
Those overlapping body counters do not isolate clone/copy costs or predict an
instruction reduction. Performance selection requires the ordinary complete
workload after fresh canonical compilation.

The [native receipt](evidence/native-receipt.json) records **67 passing checks**:
12 Fourcans and 55 Takt checks, with no failures or ignored cases. Existing
timeouts, late replies, attempt fences, partial certainty, history ordering,
capacity, parallel joins, inline reentry and exact saved requests remain covered.
Three added behavior regressions establish:

- A native reply mapper reads the complete original Calling snapshot and admits
  another execution through the same engine before the outer reply commits.
- A mapper's reentrant positive resolution remains authoritative; the outer
  reply rechecks live state and cannot overwrite it or release accounting twice.
- A real custom `PayloadSize` reads the actual private node cell without a held
  mutable loan and sees original Calling/wake/no-reply state. Its oversized reply
  blocks on storage limits; the original operation later resolves and drains.
  The same regression holds a history read loan to reject the final commit and
  verifies that the fresh payload Drop can borrow Nodes after all edit guards
  end. This last native case establishes Drop ordering, not IC rollback.

The last test is inside the private cell owner's test module. Its temporary
observer exists only on rejected/error replies, so no back-reference is saved and
the production data whitelist is unchanged. The addition changes frozen semantic
source bytes conservatively; it does not change any persisted physical type.

Independent IC source review found no callback/loan/ownership blocker under the
declared pure-size contract, including failed-history-loan destructor ordering.
Arbitrary mutating size functions are not admitted by that contract.

The ordinary canonical Fourcans build used frozen engine source `d2ea2429` and
677 unchanged input records; generated public Wire is exactly the reference.
Its [manifest](evidence/ordinary-build-manifest.json.gz) and
[build log](evidence/ordinary-build.log.gz) preserve that artifact. Parent-run
exact Heavy16 passed at **125,641,551,522 instructions**, about **4.45% below**
the `0e438796` baseline of 131.499B, with 51 rounds and 387.625 MiB peak memory.
Heap-page charges were 80,629,360,000 instructions and nearly unchanged; the
residual is not a pure CPU measurement. The parent also passed all five ordinary
application IC gates. Their raw workload evidence remains parent-owned.

Fresh [callback results](evidence/callback/actual-ic.json) pass all **11 existing
real-IC recovery gates**, and [IC logs](evidence/callback/callback-trap-logs.json)
prove one Reactor acknowledgement trap, one native mapper trap and two handler
traps. These are real awaited SDK callback/cleanup paths. Exact packet/request
identity, pending-KEEP rollback, capacity-one reuse, explicit reconciliation,
logical/physical lifetime separation and fresh operation after drained KEEP all
retain their existing assertions. No callback cases or runtime code were added.

That callback build uses `f0f745c8`, whose only source difference from the
ordinary artifact is fixture `callback-probe/build.rs`: allocator policy v2 now
pins the SharedSlice implementation `srrt-arena/src/shared.rs`. All engine and
runtime input bytes are identical. The fresh callback Wasm SHA-256 is
`a901c77e3008290a2517eab3aa1562349e30ff3e70b9cbe26dd61eb9c7a131dc`.
Both builds freeze 677 inputs; the runner verifies 689 callback input/output
records. Only owned PocketIC instance 73 was deleted; the pinned shared server
at port 42653 remains unchanged. The [receipt](evidence/callback/receipt.json)
records source/artifact identities, original runner and collector hashes,
compressed source pins and build/run logs. The unchanged collector retains an
old descriptive artifact label; current identity comes from the dynamically
bound actual result and matching manifest.

This qualifies the bounded direct-completion implementation against those
ordinary application and callback gates. Same-catalog, fully drained KEEP does
not establish arbitrary live upgrades, every callback combination or unrelated
collection/runtime experiments.
