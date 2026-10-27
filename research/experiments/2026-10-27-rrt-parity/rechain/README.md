# Rechain replay and archive primitives

Implementation lane for the 27 October 2026 parity work. This is an inventory of
source and authored tests, not an actual-IC archive-fleet qualification or a claim
of complete Motoko feature parity.

## Sources and scope

- Newstack baseline: `15b4a116`; SDK:
  `33f54b62b46a6693ff6e193a752e052eaa124884`.
- Read-only Motoko Rechain: `2f52302700c5f434653db2c344593a5da5cb6bf4`,
  clean during inspection. Reviewed `src/reader.mo`,
  `src/internal/ArchiveManager.mo`, `src/internal/archive.mo`,
  `src/storage/BlockReader.mo`, the Reader V2 contract and actual Reader/archive
  test fixtures. No neighboring repository or SDK edits were made.
- RRT owns Nyxus data; RRts owns Hylix data. The implementation is mirrored in
  each Rechain crate, with complete private memory contracts for the Reader,
  destination archive and source transfer coordinator.
- Chain-marker/composition hardening is excluded from this lane as requested.

The source audit distinguished absent Reader/archive lifecycle from already
implemented dispatch, idempotency and certification. This work restores useful
independent replay/transfer pieces without adding an archive dependency to every
business block. It does not reproduce Motoko's Region allocator or actor-class
fleet manager in Rust.

## Implemented boundaries

| Boundary | Implementation |
| --- | --- |
| Dispatch | Carry the computed tip hash through synchronous commit, removing a redundant final memory read. Reducer ordering and next-ID publication remain unchanged. |
| History retirement | Retained Queue in both engines. The source keeps a first-index offset, pops only acknowledged records, immediately drops/retires their payload ownership, and leaves next ID and tip unchanged. No full live-suffix copy per batch. |
| Reader binding | One durable source principal and chain per cursor. Rebinding to another source/chain rejects. Cursor, acknowledged hash and poll generation survive reopen. |
| Reader replay | Bounded owned request plans; wrong chains, ranges, conflicting duplicate bytes and invalid parent links reject before application. Decode the complete contiguous retained prefix before invoking the synchronous callback. |
| Reader progress | Application acknowledgements advance exactly the accepted prefix, including partial application errors. Over-acknowledgement traps. Newer generations reject stale callbacks before application. |
| Redirect liveness | Persist bounded earliest/deepest archive continuations across polls. Even a one-request poll can descend one level per cycle; later siblings cannot indefinitely crowd out the first prefix. |
| Reply assembly | Enforce each response's bounds and keep earliest IDs within the aggregate budget. Refetch a deferred later suffix after advancing; two valid large replies do not create a repeated all-or-nothing failure. |
| Archive append | Source authentication; complete request validation before mutation; contiguous ranges; exact retry payload/parent comparison; count and exact payload-byte capacity; accepted-prefix/full acknowledgement. |
| Source transfer | Persist the exact normal-method Wire request before sending. Reopen/retry returns the same bytes and destination. Validate source, destination, chain, start/next, prefix count, archive range, total records/bytes and accepted tail hash before release. |
| Retention/query | Explicit count trigger/settle policy and explicit prefix targets. Freeze targets before provisioning may yield; complete a target even after dropping below the trigger. Publish only acknowledged archive ranges and bounded query redirects. |
| Configuration | Pre-bind owner operation permits raising usable admission limits, updating metadata and adding chains. Validate all expected rejections before mutation. Reject chain removal, recording-mode changes after any transaction, and quotas below retained usage. |

Unrecorded/current benchmark histories attach no Reader or archive/coordinator
memory and allocate no optional archive state. Dispatch has no archive-policy,
archive-state, timer or scheduler read. The carrier change and first-index layout
remain real changes requiring the matched Heavy16 gate; source inspection alone
cannot establish no regression.

## Host composition

A local-history producer still binds only `Runtime` and exposes its usual
queries. An archive-enabled producer additionally attaches/binds
`archive::coordinator::memory`, provisions destinations explicitly, registers
their frozen capacities, and composes coordinator queries with its history view.
An archive canister attaches/binds `archive::memory`, exposes the normal
`append_blocks` endpoint using the actual IC caller, and exposes its query.
Only authorized host composition code registers our own archive canisters.

A maintenance turn calls `prepare_retention` or `prepare_prefix` inside one Store
write frame. The resulting `Transfer.bytes` are the saved `(AppendRequest,)`
parameter tuple for `Transfer::METHOD`. Leave the frame before dispatching those
bytes. `Transfer::call` supplies them verbatim using SDK `with_raw_args`; ordinary
typed SDK endpoints use unframed Wire tuples and direct reply values. Reactor's
method-ID framing belongs to its explicitly raw controlled protocol and is not
added to the normal archive method. The interop test exercises the SDK's actual
normal argument-decoding and reply-encoding helpers. A lost/uncertain call leaves `pending` unchanged; repeat its bytes.
Acquire a fresh frame for `finish`. Its validated acknowledgement is the only
path to local prefix release; there is no arbitrary public truncation API.

A Reader consumer attaches/binds `reader::memory`. Begin a poll in a write frame,
execute its owned plans under the shared Reactor callback permits, drain every
launched request through `accept`/`fail`, then apply in a fresh write frame. A
transport failure for a later archive may still permit an earlier verified
prefix; a structurally invalid response rejects that poll. No view/guard/future
is persisted or carried across await. The host supplies fair scheduling,
absolute polling/backoff policy, physical completion and upgrade drain.

## Tests and qualification

Authored mirrored native tests cover source/chain binding and reopen, exact
partial application hashes, nested redirects, out-of-order callbacks, gaps,
conflicting duplicates, malformed payload/parents, stale generations, Start::Last,
physical request drain, and over-acknowledgement traps. Additional regressions
repeat polls with request budgets 1/2/16 and crowded later siblings, and split two
linked 800KB actions across local/archive replies while keeping assembly bounded.

Archive/config tests exercise lost replies and exact retry after reopen, frozen
capacity and rotation, sticky settle targets, resuming a full local history,
complete-batch validation, source authentication, count/byte partial acceptance,
invalid/zero/full acknowledgements, accepted-prefix-only release, public redirects,
Reader replay across rotated archives, and startup capacity/catalog transitions.
The ABI compile check rejected a native `Option<Pending>` carrier; the fresh
contract now uses explicit `repr(C,u8)` plus `Tagged`, without weakening the SDK.

The root agent owns Cargo, Wasm, PocketIC and matched Heavy16 runs. This lane ran
none of those commands. Root's first native Reader run compiled and passed its
functional cases, with one native-only trap-message expectation subsequently
made portable. Use the parent campaign's final receipts for current results;
no earlier report is evidence for these new sources.

## Remaining experiment scope

- No archive canister package, IC provisioning/install, cycle reserve/funding,
  fleet upgrade/health loop or archive lifecycle PocketIC fixture is supplied.
  Frozen count/payload-byte limits are not physical stable-page ceilings.
- Reader and archive transport plans are explicit primitives. Automatic shared
  Reactor maintenance/polling drivers and actual pending-call upgrade scenarios
  still need composition and qualification.
- Retention supplies count thresholds and explicit prefix targets. Automatic
  age/byte thresholds, delayed cleanup and their restored deadlines are absent.
- Registering a newest destination that cannot fit the next block can currently
  return `NeedArchive` even when an older eligible destination has room. Hosts
  must provision a destination that fits the admitted maximum payload; automatic
  fleet selection/funding is not claimed complete.
- Live Runtime rebinding/configuration in the middle of a message is unsupported.
  Run `memory::configure` only during startup before the one Runtime binding.
- Fresh prototype contracts only: no historical memory upgrade, previous block
  format reader, request conversion or compatibility adapter is provided.

## Selectable commits

The history/hash changes were isolated before feature work so the root can
measure or select them independently: `68ed1ddf` carries the tip hash,
`3875b326` selects queues, and `a01931b2` adds Reader primitives. Follow-up source
commits contain the archive/config implementation, explicit ABI carrier, Reader
liveness repairs and complete saved-request interpretation inputs. Consult the
lane's Git log and the root integration receipts for their exact final identities.
