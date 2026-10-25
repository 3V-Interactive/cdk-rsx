# Checked scoped byte mutation

Source prototype on encoded-moves `b5b4cf05429f1b37ae68bd365d70934df2b8582a`.
This is separate from the frozen SIMD candidates and adds no SIMD code.

`Storage::edit_bytes` lends one exact initialized payload span after checking the
live allocation generation, full logical range and writable authority. Its
infallible callback cannot return a borrowed slice. It must not reenter the same
provider; the ordinary exclusive context loan rejects captured/global reentry.
Arena reuses the existing mutable Plain workspace path: a contained resident
span uses unique segment bytes, and crossing/inactive access uses initialized
workspace. Header validation and payload mutation still make separate cache
visits. No new cache, arena layout, persistent format or borrow machinery exists.

The default implementation keeps observing wrappers' checked read/write boundary
and uses an exact-length initialized Vec. An empty write preflights writable
authority before invoking the callback; custom providers must honor the same
authority for empty writes. Existing providers may trap at that boundary rather
than return an error. Any write failure after callback entry traps, including a
partially successful first fallback write or a later crossing refill after an
earlier dirty flush. Native recovery must restore the complete provider image;
catching a panic does not simulate IC rollback.

Map owns the packed layout. Existing-key replacement edits only its value slot,
zeroing before encoding. A missing key in a nonfull root leaf ends the comparison
read loan, then shifts encoded planes in resident bytes, zeroes/encodes the new
slots and publishes count last. Map length overflow is checked before mutation.
Spare capacity remains unchanged; existing encodings move without ownership
hooks. Keys that can read external stable bytes are compared before the exclusive
edit. Deeper insertion and splits retain the base implementation; extending the
direct path to every leaf would overlap the separate traversal experiment.

Pinned native full Hylix/Collections checks pass: **136 unit/integration tests
and 19 doctests**. These include ownership, model, rollback and reopen coverage.
The new allocation probe checks every insertion index for root-leaf counts
1..30, followed by replacement: 990 measured operations use no collection node
allocation or copied provider bytes with a directly loaning fixture. This is
not a claim about total arena allocation or IC instruction savings. Six focused
edit tests cover exact dirty spans, initialized boundary/crossing spans,
generation/range/null/readonly checks, one callback, both context-reentry
directions and post-mutation failures. A compile-fail doctest rejects a leaking
slice. The final six-test rerun passes after adding the read-pin assertion.

Full locked/offline dependency metadata resolves for both SDK and RRts. Commands,
raw logs, hashes and runtime diff are outside the sparse tree at
`rrt/tmp/hylix-round1-20261021/byte-edit/`. The first run exposed an incorrect test
assumption that default readonly preflight returned an error; its raw failure is
preserved and the test now checks the existing provider trap before callback.

No Wasm build, actual IC lifecycle/rollback gate, populated-app run or matched
Heavy16 was performed for this prototype. The diagnostic `hylix-profile`
CountedStorage wrapper deliberately retains default fallback traffic; its cost
does not represent the canonical direct-Arena path. Whole-call instruction,
latency and heap/stable capacity evidence must decide whether removing node
materialization outweighs callback, checks and dirty-span costs.
