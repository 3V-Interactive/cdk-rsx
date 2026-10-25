# Immutable origin reuse: source review

No source blocker found in `2672a433` plus the explicit contract/test follow-up
`34e2fa05`, on selected `8b239b71`. The [receipt](qualification/immutable-origin-source-review-2026-10-19/receipt.json)
pins all three production files. This is a read-only review, with no new build
or execution; a later composition onto compact/body `623f8d6b` is separate.

Bounded bytes and text retain complete owned data and deep Clone behavior.
Private hints never affect equality, ordering, hashing, debugging, codecs or
persistent ownership. A hit requires one nonwrapping Store-open session, the full
resource identity, matching revision and normal current-resource/root admission.
Expected stale/owner/session misses copy the owned data; corruption and backend
failures propagate. Birth, migration and custom adapters default to copying.
Normal reference publication still attaches reused slots before releasing old
ones, including supported zero-inbound reattachment within a write scope.

The open session protects native rollback hosts that restore resource counters
while detached owned snapshots escape an aborted scope. Such hosts reopen Store;
IC rollback restores the owned heap too. No new writable-fork model is implied.
The token disables reuse on exhaustion instead of wrapping.

The unsafe author contract now explicitly includes detached owned snapshots and
deep clones carrying private hints: raw mutation of immutable NativeBytes must
publish that resource's revision, even when no borrowed view remains. Safe raw
writes already do this. Other resources' NativeMap mutations need no global
invalidation.

The owned wrapper grows from 24 to 72 bytes and Store gains eight bytes. Revision
changes from alias bookkeeping also cause conservative misses. Keep those costs
and small/empty native regressions visible. No ABI, persisted format or wire
framing changes here; host speed does not establish IC savings.
