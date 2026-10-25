# Takt completed-mailbox discard: independent source review

No blocking source issue found in `57ffa554232248912fac3c887b8bf9f55d5bce9c`,
based on `fbae7a5e`. The [receipt](takt-completed-mailbox-discard-review-2026-10-19.json)
pins five source files. This review ran no builds or tests; the author's focused
native cases passed in test-only `bd30fff5` (seven tests, reported by the author,
not rerun here). Production blobs are pinned separately from these inline test
additions. This establishes no IC gain or lifecycle gate.

The two call sites replace an ignored `take_result(address)?` with
`fence(address)?` only after `result(address)` returned a completed outcome.
Reactor allocates completion IDs with checked monotonic increment, never wrapping
or reusing them. Its deposit path changes pending to completed once; a completed
value cannot become pending again. A synchronous user callback can consume or
fence the entry, but a new completion has a different ID. Thus cleanup finds the
same immutable completed entry or no entry. The branch that fences a pending
request is unreachable on these two validated paths.

Engine address/key/attempt/request checks still precede the first result read.
Reply application still precedes mailbox cleanup and address clearing, including
late negative replies that cannot resolve uncertainty. Coordinator cleanup still
runs only after a decoded event's successful signal; pending, busy, rejected and
storage-error branches retain their ordering. Watch callbacks are cloned after
their transient index borrow ends; no live byte loan spans a consumer callback.
Both calls continue to propagate `Result` errors. Ignoring their successful return
values does not suppress a failure.

This is a path-specific proof. General `fence` semantics differ from `take_result`:
it can fence a pending request and removes the transient watch before lifting the
saved value. For the validated paths, an unchanged completed entry has the same
saved value already read successfully; an entry removed by a callback is absent.
The ordinary Store mutation and IC trap rollback boundaries remain in force.
There is no local recovery protocol or changed callback/physical-permit release.

The plausible saving is the second materialization of immutable reply bytes
whose result was discarded. Metadata reads, ordinary owning-edge removal and
bounded reclamation remain. Expired outcomes have no reply-body copy to remove.
No saved layout, contract, public Reactor API or upgrade representation changes.
Native callback/removal/rejection cases and a matched whole-entry IC screen,
if selected, must establish behavior and cost beyond this source proof.
