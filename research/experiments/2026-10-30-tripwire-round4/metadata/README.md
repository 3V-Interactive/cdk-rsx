# Common-route batch metadata candidate

The isolated factory is
`/srv/shared/code/newstack/playground/tripwire-r4-20261030/metadata`, based on
`bb17d9535865f9c5b9f2e041a273812997bcc693`. Its independent nested SDK worktree
remains at `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`; the factory gitlink
already names that exact revision. No SDK macro or runtime changes are needed.
The qualified native candidate is frozen at factory
`3f71c504d706e497a6ea7261f32d523576340a53`, comprising the implementation
`aabd100d3647673162fad02684fa1f811c9c4d8f` and a two-line explicit-type fix.
Both worktrees were clean before and after native validation. The complete
candidate patch is [factory-final.patch](factory-final.patch), with identities
and file hashes in [source-final.json](source-final.json). The earlier
[factory.patch](factory.patch) and first source guard remain frozen.
The factory uses the verified `combined1` sparse patterns and excludes historical
research copies. The only source-independent symlinks are the two compiler/Cargo
caches and the three host `node_modules` caches.

## Representation and selection

The existing 18-byte `BatchPacket` fixed area is unchanged. Bit `0x40` of its
integer-width byte selects common-route rows; `0x80` and invalid reader width
codes still reject. One `u32` full-route byte length precedes the row table and
the complete route bytes precede ordinary per-row payload data. Request, Reply,
Expired and Notify rows omit their four-byte route end in that mode. Event rows
keep their existing representation. The ordinary mode remains the current
complete representation for mixed, single-route and route-free batches. There
is one compiled contract with two representations, without a compatibility
reader, negotiation, registry, route ID, hashing or route domain restriction.

Selection compares exact byte slices during the existing sizing pass over the
actual selected batch. A mismatch disables further equality comparisons. Common
mode needs at least two route occurrences. It never changes priority, sequence,
batch membership, timing or stored frame content. The write pass emits each
operation and application body exactly as before. For `n` equal route
occurrences of byte length `L`, its encoded size is smaller by
`(n - 1) * L + 4 * n - 4` bytes. This is representation arithmetic, not a
whole-workload performance claim.

## Receive, admission and lifetime

Authentication, installed version checks and segment-count admission still run
before row materialization. Materialization validates the route preamble, all
fixed rows, principal tails and monotone data boundaries before invoking any
frame consumer. It reads no common-route or application payload bytes. The
private validated segment keeps a bounded source-backed view of the common
route, and each logical frame's admission bound still includes the route's full
length. Events never charge that route.

An accepted frame copies its fields directly into the existing bounded retained
chunk. After the first accepted route copy in a chunk, subsequent accepted frames
reuse its immutable span. The cache resets whenever the chunk changes, so no
route in a later chunk pins an earlier chunk. All views remain inside the scoped
synchronous receive callback. Persisted field types, queue ownership, physical
accounting, retry identities and exact application payloads are unchanged.
Partial ACK and retry behavior remains under the existing Host receive tests.

This is a fresh-install peer-contract experiment. Every communicating peer must
use this compiled contract. Unresolved bytes from another contract are not
converted, retried as new identities or accepted by a fallback decoder.

## Native qualification and remaining scope

Pinned rustfmt and `git diff --check` pass. Independent source review found no
blocker, while noting that the transient `Layout` gains one boolean and needs
stack/page measurement. No Cargo or build invocation occurred before the
shared-target lease. The candidate adds coverage for full-width
integer boundaries in common mode; mixed Event and route-bearing rows across
three priority segments; empty, NUL, Unicode and 70,000-byte full routes; ordinary
mode fallback; per-chunk common-route ownership; and malformed preamble, row,
principal, boolean, count and data extents rejected before payload reads. The
Host partial-ACK spy accounts for the shared prefix and newly accepted suffix.

The [passing native receipt](native-2/receipt.json) records locked/offline full
RRT and SDK metadata, 75 Reactor Tripwire checks (70 unit, one integration and
four documentation tests), 51 ordinary Reactor checks (46, one and four), 44
Fourcans Tripwire-workload checks including the frozen application producer
corpus, and callback-feature compilation. The existing corpus printer is the
only ignored test. All sources and Git identities match before/after; the
shared-target lease was released immediately after the final check. The
[first attempt](native-1/receipt.json) preserves a compile-only failure from
missing explicit `usize` cursor and `u64` fixture-sum types, fixed before
attempt two without changing behavior.

Canonical Wasm, lifecycle, callback qualification and matched complete Heavy16
selection belong to the root integration run. Runtime selection requires lower
complete instructions and cycles, exact work and semantics, and Wasm within the
agreed size budget. Native success is not an IC performance claim.

The initial source guard is
[source-before-native.json](source-before-native.json), and the exact commands
are in [gate-plan.json](gate-plan.json).
