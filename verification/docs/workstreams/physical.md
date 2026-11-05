# Physical byte and word boundary

This workstream starts at factory `9386ed0117ed78188d05cfd4ce760c320bbe66d9`
and SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4`. It examines the actual
`page_pool.rs` raw read/write helpers, `provider.rs` proof boundary,
`WasmBacking` and native `VecBacking`. It changes no production source.

This historical result is a native byte-access checkpoint. The later
[resource work](resources.md) replaces the former aligned whole-page surrogate
with real metadata byte permissions and a fixed native owner. It retains the
raw physical TCB and does not admit built-in Vec/Wasm growth.

## Minimum legitimate contract

A raw read of a `u64` requires eight initialized, addressable bytes in the same
live allocation, valid pointer provenance and no conflicting writer. A write
requires exclusive mutation authority over those eight bytes. The allocation
and byte address remain stable during the operation; computing the endpoint
cannot wrap. `read_unaligned` and `write_unaligned` do not require `u64` alignment.
The former `Perm<*const [u64]>` representation required an actual aligned
typed permission; a byte-aligned buffer alone cannot manufacture it.

On a little-endian target, byte `j` of a word is `(word >> (8*j)) as u8`, for
`0 <= j < 8`. A read returns exactly the word represented by its eight bytes and
preserves the allocation. A write replaces exactly those eight bytes with the
word's bytes and preserves every other byte. These value/frame conditions are
separate from proving that a caller owns the allocation or can construct a
nonduplicable permission to it.

For a byte view represented as words, the relation is:

`words[i] = decode_le(bytes[8*i .. 8*i+8])`.

An eight-byte write at a multiple of eight changes exactly one component of
that word view. An unaligned write can affect two components. The control-table
proof's one-word frame is consequently conditional on aligned relative offsets,
as well as matching little-endian representation, stable storage identity and
the byte/typed-permission relation. Native small-window checks do not establish
that relation for every address of an actual provider.

## Checked checkpoint

The [runner](../../tools/physical.py) selects the complete, byte-identical private
`read` and `write` items from production `page_pool.rs`. Their containing receiver
changes deliberately: an owned 24-byte `Window` supplies an inherent
`control_ptr`, without implementing the unsafe `Backing` trait. There is no fake
page count, abbreviated page allocation, unsafe Pool attachment or assumed saved
format. This is a selected-body proof in a different receiver context, not a
proof of the complete Pool/provider implementation. The
[ordinary value oracle](../../proofs/physical/shared/byte_word.rs) is executable
Rust checked over all input bits, not an assumed callee.

The scopes are deliberately separate:

- The selected-body window harnesses quantify over all 192 initial byte bits, every
  start offset from 0 through 16, and all 64 new-word bits. They check read value
  and no mutation, exact write bytes, all 16 surrounding frame bytes, and
  read-after-write. This includes every offset residue modulo eight and both
  object endpoints. The object is not presented as a page provider.
- The oracle harness checks both inverse directions of eight bytes and a word,
  and agreement with the actual Rust standard-library little-endian conversions.
  No intrinsic/conversion is stubbed.
- A representation client writes one of the three aligned eight-byte components
  and checks that decoding the resulting image changes exactly that component,
  preserving the other two. This is the concrete three-word byte/image relation,
  not an admission or permission-transport theorem for an 8,192-word control page.

Every positive harness requires reachable covers. The negative endian control
requires a counterexample to treating native little-endian loads as big-endian
loads, with no unrelated failures. The runner rejects incomplete reports,
timeouts, unsupported properties, source changes and stale staged files.

At the source identities above, **four positive harnesses pass, with 373 passed
property checks and all 11 covers satisfied**. The endian control has exactly
its designated assertion failure, 62 passed checks and its reachable cover.
The positive reports also record four unreachable checks; these are retained
and validated, rather than counted as exercised assertions. Pins: Kani 0.68.0,
CBMC 6.11.0 and Rust `1.100.0-nightly (8925ea358 2026-08-20)`, native
`x86_64-unknown-linux-gnu`. These counts describe this standalone suite and are
not added to the separate Creusot page-authority goal count.

The source selector requires unique complete method anchors and preserves each
item's exact bytes. Changed signatures, missing/duplicate/truncated items and
string/comment syntax needing a richer parser are rejected. Nine unit checks
exercise these failure cases and exact item preservation. Source and staged-file
hashes are checked before and after each solver invocation.

The byte/image client directly executes the selected write body and the checked
ordinary oracle. No Kani function/loop contract or `stub_verified` is used; these
results do not import a new assumed producer specification into Creusot. The
existing trusted word read/write and provider leaves remain trusted. In
particular, native bounds/byte effects do not establish Rust provenance,
permissions, or Wasm execution for a global canister memory provider.

## Resource frontier after the native constructor

The later fixed native constructor borrows a real metadata byte permission and
preserves separate root/payload ownership. It does not admit arbitrary providers.
At this earlier checkpoint `PhysicalState` had private fields and no safe constructor. A caller
must not replace that missing proof with an arbitrary ghost page count plus
pointer equality. A legitimate constructor needs exclusive authority over the
actual provider/world observation: physical pages, actual initialized allocation,
the byte/word representation and the precise pointer permission. The zero-sized
`WasmBacking` value cannot itself represent a changing global memory count.

Three producer obligations remain distinct:

1. **Existing pinned Wasm memory:** obtain the actual control-page permission
   from an exclusive linear-memory capability, tie count observations to that
   capability, and preserve it through actual Wasm growth. The native count
   model and the fixed integer control address do not prove this step.
2. **Empty provisioning:** no control-page permission exists yet. Perform the
   actual allocation/growth, establish exposed initialized bytes and their
   permission, then admit the formatter. Initialized but unexposed capacity is
   insufficient: first growth can legitimately zero those bytes. This is why
   `physical_ready` requires `page_count >= 1`.
3. **Native relocation:** `Vec<u8>` growth can move its bytes, while the existing
   pinned permission contract preserves identity. A native proof must end old
   loans and transport the byte/value representation to the actual new allocation
   and its permission. A pinned local fixture proves no such transport.

Payload zeroing and preservation need their own owned byte ranges, including
disjointness from controls and other live payload loans. Neither a metadata word
frame nor a page-count theorem grants those payload resources. Compiler
correctness, Wasm32/Wasm64 execution, flat-address lifting, alias/provenance
transport and upgrade quiescence remain outside the native checkpoint.

## Reproduction and cost

Run `python3 verification/tools/physical.py`. It uses the existing pinned Kani
environment without installing or updating tools. Source and staged-file hashes,
factory and SDK identities, full reports and logs are written only beneath
ignored `verification/tmp/` paths. No experimental Kani function/loop contracts
or verified stubs are used.

All harnesses and source staging live under `verification/`. Normal SDK builds
include none of them. There are no production annotations, runtime checks,
allocation changes, layout changes or instruction-cost claims.

The first exploratory full-page read with a symbolic start across all 65,529
valid positions timed out after 60 seconds. CBMC produced about nine million
Boolean variables and fifty million clauses. A second honest full-page fixture
checked fixed positions; its read harness timed out at 180 seconds. Its two
fixed-write cases finished, but the incomplete suite is not qualified or retained
as a production-method theorem. Neither timeout is evidence of a product bug.
The repeatable gate uses the small, explicitly different window context above.
