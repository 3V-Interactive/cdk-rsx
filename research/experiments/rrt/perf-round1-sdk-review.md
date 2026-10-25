# Independent SDK reference-proof review, 2026-10-18

Reviewed production change `789c8b2d1ee21b782969fced72822e582f6e5cf4`
and custom-visitor regression `a9462a02a3332a729fa2e0621ab355a59bbf652a`.
This is a source and test review, independent of the SDK implementation lane.
It makes no IC performance claim and does not rerun the SDK lane's native suite.

No blocking defect was found in the unchanged-reference proof or its call sites.

* Handle implementations compare the complete `ResourceId`, including its Store
  and serial identity. Equal payload bytes in different native resources do not
  count as the same owning edge. A `NativeSlice` comparison concerns its own
  owning slice identity, not the contents reachable through that slice.
* Derived records and fixed arrays compare each owning component. This is
  conservative: moving aliases between fields can return false even when the
  total multiset is equal. Every true result preserves each field's exact edge
  multiplicities. False results retain the prior collect/coalesce/apply path.
* Native enum proofs compare tags before reading the selected initialized union
  members. Optional slots read their payload only for two active `Some` tags.
  Reference-free payloads can return true without reading dormant bytes.
* Byte and bounded-vector conditions match their reference visitors. Inline or
  empty values contain no owning edge; external/nonempty values compare their
  saved payload handles. Different active/empty representations fall back.
* `ReferenceChanges::replace` leaves already accumulated changes intact. Equal
  replacements contribute no delta; failed proofs add the new occurrences and
  remove old occurrences. Existing coalescing and retain-before-release order
  remain unchanged, including across multiple replacements in one writer.
* Map and HashMap keep their existing stored key representative during value
  replacement. New entries still add key and value occurrences. Vec/Deque
  replacement compares copied native values, not a pointer into the mutated
  slot; `Retained` forbids allocator pointers and interior mutation.
* A trusted custom owning implementation without a proof returns false by
  default. The follow-up test checks that its existing visitor is still used.
  The unsafe trait documents that returning true must prove an identical edge
  multiset; no new unchecked interpretation of arbitrary slot bytes is added.

The candidate's tests exercise allocation-free scalar changes to an owning
head, duplicate aliases, optional/nested enum payloads, distinct identities for
equal external bytes, and the custom visitor fallback. Existing native tests
also cover last-alias detachment, changed handles, collection growth and moves,
reopen, upgrade continuations, root cutover and whole-execution rollback.
The SDK lane separately reports 855 passing native tests for its initial
candidate; that is its execution evidence, not a new test result from this review.

Persistence descriptors and native ABI hashes are unchanged by these method
additions. The previous implementation already coalesced equal edge deltas to
zero before calling Store retain/release; the new proof avoids constructing
that known-zero temporary buffer.
