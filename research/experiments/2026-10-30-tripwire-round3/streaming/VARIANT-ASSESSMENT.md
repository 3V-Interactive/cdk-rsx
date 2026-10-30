# Common Call layout assessment

Current frozen candidate SDK `6f9b0805` has a `RawArgs` enum containing either
`Cow<[u8]>` or the complete `RawArgParts`. The latter carries two Vec headers and
one usize. Its layout may enlarge ordinary Call and the Prepared variant of
CallFutureState. Native and actual-Wasm allocation classes need measurement;
no claim of unchanged ordinary Wire or RRts call cost is justified from source.
The generic parts coalescer could also be inlined into common submission code;
Wasm stack placement and access regions need inspection.

After qualifying this frozen candidate, the leanest possible second candidate
is a flattened enum with Borrowed(&[u8]), Owned(Vec<u8>) and
Parts(Box<RawArgParts>). The Vec capacity invariant may provide enough niche
values to keep the enum at the original Cow's three words. That is a hypothesis
until the pinned compiler reports actual layouts. A separate non-inlined parts
append function would keep the 4-KiB scratch frame off the ordinary Bytes path.
The tradeoff is one small Box allocation per parts call and one function call.
This needs the same matched complete-workload measurement as the current path.

A generic Args parameter on Call and CallFuture can instead select separate
contiguous and parts states. It isolates ordinary argument representation more
directly, but Args must flow through Prepared, CallFutureState, callback and
cleanup, because their allocation/layout depends on Args. It adds lifetime
plumbing (the present second lifetime would otherwise be unused for a generic
Args), changes public type signatures, and creates callback/response
monomorphs. Wasm duplication needs measurement. Splitting Prepared outside the
callback state would be a wider executor/ownership change and is outside the
lean experiment.

No second candidate has been implemented. The frozen runtime remains unchanged
while waiting for the native lease and root canonical qualification. An actual
native size probe should prefer private-type debug info from compiled test
binaries over an unlabelled hand-mirrored type declaration. Public Call and
RawArgParts sizes alone do not reveal allocator size classes or actual Wasm
stack/page fees.
