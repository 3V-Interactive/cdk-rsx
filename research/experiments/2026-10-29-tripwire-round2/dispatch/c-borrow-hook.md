# C: optional source borrowing with the original view layout

Root reported a complete passing B Heavy16 run but a rounded 95.663 billion
instruction total versus A's 95.443 billion. ACK work improved by about 153
million instructions while receive work regressed by about 352 million, including
244.8 million heap charges and 107.1 million other instructions. These are
parent-provided differential findings, not a run performed by this lane. The
source-carrier growth was selected for the next controlled experiment; it is not
claimed to explain every measured instruction.

SDK candidate `13ccacea507ba84012bb11d5cc2babd0cbf3ddfd` is directly based on
`58fe22f45e3189ea374ddfc012c5b5a9fd701965`. It does not contain the SourceRef
enum, the scalar-reader helper experiment, or the concrete-header adapter.
B's frozen SDK cb0505c6 and factory worktree were not edited.

The Request source file is byte-for-byte unchanged from 58fe22f. BytesView keeps
exactly the original three fields: a borrowed Source trait object, start and
length. Its layout test asserts one trait-object reference plus two usize words,
which is 32 bytes on a 64-bit target and 16 bytes on a 32-bit target. This is a
layout assertion awaiting root's compiler/test run, not an independent sizeof
measurement or a performance conclusion from this lane. No source-kind tag or
per-view metadata field is added.

The Source trait gains one optional `borrow_range(offset, length)` method. Its
default is None and does not copy or allocate. SliceSource validates overflow and
the exact native range before returning its original borrowed bytes. BytesView's
Source implementation validates relative bounds and absolute-offset overflow,
then forwards that optional hook for nested messages. BytesView::as_slice checks
that the returned slice has exactly the selected length. Source implementations
remain responsible for the source's stable contents, as for copy_range.

Generated `with_slice` creates one local SliceSource and calls the existing
higher-ranked with_source entry. Request construction and fixed-header admission
are unchanged. Current IC sources and custom sources that do not override the
hook expose no native bytes. All existing initialized/uninitialized copy methods
and exact destination-span checks are unchanged. The extra virtual method may
add a vtable read when borrowing is selected; no page-fee removal is asserted.

The application-facing with_slice/as_slice calls introduced in B still compile
against this intended API. In addition, the existing explicit SliceSource path
can now lend original bytes, and a selected byte field can forward optional
borrowing for a nested generated with_source entry. This is explicit access to
existing backing bytes, with no cache, format branch or conversion layer.

Six focused slice tests cover the original SliceSource pointer, custom-source
None with header-only reads, selected/range/overflow bounds, nested Source
forwarding, original copy/owned-read behavior and the view layout assertion. The
compile-fail example rejects returning borrowed payload bytes from with_slice's
scope. Root should run the existing Tripwire/derive suite and doctests, then
combine this commit with the separate u16 inline-response and raw row-validation
changes before an exact new C artifact/full comparison.

Pinned rustfmt, git diff --check and the documentation check passed (379 local
links in 64 Markdown files). This lane ran no Cargo invocation or compiler build.
The isolated SDK worktree is clean and frozen at 13ccacea5.
