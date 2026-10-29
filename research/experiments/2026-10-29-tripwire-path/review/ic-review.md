# IC boundary review: Tripwire into persistent storage

Read-only local source review, 2026-10-29. IC checkout:
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`; no fetch, build or server run.
SDK baseline inspected: `2b4884840bb97e8851d8d8a4b4a3203848e83606`.
The subsequent SDK additions are reviewed in [code-review.md](code-review.md).
The ownership/publication approach below is consistent with the inspected
contracts; runtime evidence remains separate.

`ic0.msg_arg_data_copy` targets the ordinary Wasm heap. The linker obtains
`WASM_HEAP_MEMORY_NAME` and supplies a checked `Heap` to the system API
([linker.rs:304](/srv/shared/ic/rs/embedders/src/wasmtime_embedder/linker.rs:304)).
The implementation checks the destination heap span and incoming-message
subrange, then copies exactly that subrange
([system_api.rs:2660](/srv/shared/ic/rs/embedders/src/wasmtime_embedder/system_api.rs:2660)).
No guest pointer into IC-owned argument storage is returned. Nyxus can therefore
use its final retained heap allocation as the copy destination, avoiding a full
transient decoded body. This is one argument-to-final-heap copy.

Stable memory is a separate address space. In this checkout, stable writes are
replaced by generated Wasm, rather than implemented by the fallback linker
stubs. Both replacements explicitly emit `MemoryCopy { dst_mem:
stable_memory_index, src_mem: 0 }`
([system_api_replacements.rs:941](/srv/shared/ic/rs/embedders/src/wasm_utils/system_api_replacements.rs:941),
[stable64 at 1173](/srv/shared/ic/rs/embedders/src/wasm_utils/system_api_replacements.rs:1173)).
They check stable bounds; stable64 also checks addition overflow and heap address
width. The admitted API inventory contains argument size/copy and stable
size/grow/read/write in their supported widths, with no argument-to-stable copy
API ([validation.rs:291](/srv/shared/ic/rs/embedders/src/wasm_utils/validation.rs:291),
[stable64 write at 554](/srv/shared/ic/rs/embedders/src/wasm_utils/validation.rs:554)).
Thus Hylix/Minima require argument → reusable heap scratch → stable writes.
An engine cache may add bounded buffering; its concrete write path must be
checked before claiming exactly two physical copies or a particular peak size.

Keep the existing selected-field checks: schema/header admission, declared
field bound, checked source offset plus length, source extent and destination
capacity/owned stable extent. An IC heap/stable bounds trap does not prove SDK
allocation ownership. Perform normal business rejection before persistent
mutation. Copy only each successful chunk's initialized length; the final short
chunk must not write stale scratch suffix bytes. Keep the source and storage
loan synchronous within the current call.

The current `Source::copy_range` accepts initialized `&mut [u8]`. It can fill an
initialized final Nyxus destination directly. Creating a byte slice over spare
uninitialized Vec capacity before the syscall would violate Rust's contract.
The SDK already provides
[`msg_arg_data_copy_uninit`](/srv/shared/code/newstack/cdk-rsx/ver1/crates/cdk-rsx-sys/src/lib.rs:40),
which accepts `&mut [MaybeUninit<u8>]` and fully initializes it or traps. The
candidate reviewed in `code-review.md` uses that established boundary, then
publishes bytes only after an initialized-slice return matches the exact
destination pointer and length. Do not assume initialization based merely on
`Ok(())` from an arbitrary safe `Source` implementation: it can safely omit
writes. Such an assumption needs a sealed/unsafe capability or a safely
produced initialized-slice result.

Publication and errors need particular care. Newly allocated output can remain
private until every byte is filled, then publish its owner/length. Source errors
may leave the current destination partly modified. An error after earlier
persistent writes must either discard an unpublished allocation correctly or
trap through the existing IC rollback boundary; returning an ordinary error
must not commit partially replaced live bytes. This follows the SDK's existing
owner/flush rules, without a local rollback journal. Mid-copy failure, exact and
short final chunks, empty input and out-of-range/overflow cases should exercise
that contract in the implementation's focused checks.

The storage proposal uses engine-independent reader closures and engine-owned
sinks. Existing Hylix `Storage` explicitly leaves newly allocated/exposed bytes
unspecified
([arena.rs:55](/srv/shared/code/newstack/cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/src/arena.rs:55));
allocating a private Block, filling it completely, then transferring it into an
owning Blob fits that contract. The existing Blob constructor takes a complete
slice, so a chunked constructor is an API addition rather than a requirement to
materialize that slice. Minima's byte-specific append can write each filled
chunk through `Collection::write_at` without the general FixedVec encoder's
second workspace. Preserve its existing representation and checked owner/range
path. Minima's
[`Storage::allocate`](/srv/shared/code/newstack/cdk-rsx/ver1/crates/cdk-rsx-engine-minima/src/storage.rs:390)
promises exclusive, all-byte-zero whole blocks, including reused blocks; that
initialization promise must remain intact even when the incoming body will
overwrite most of a block. These conclusions accept the proposed boundaries,
not an unreviewed implementation or performance claim.

These are source/API constraints. No new performance result or equivalence to
the previously measured PocketIC binary is claimed here.
