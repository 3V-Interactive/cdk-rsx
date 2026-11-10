# Slab cell tickets: batch 9

Qualification source: factory `3089b4c16a8ae09b1b88b464821aad1e5e0c35aa`,
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product sources and installed
tools are unchanged. This is B9-3's fixed class-zero supplied-span export.

## Ownership boundary

[The checked client](../../proofs/slab-tickets/owned.rs) receives a valid typed
[256-byte image](../../proofs/slab-tickets/source.rs): a 32-byte header and
224-byte payload, aligned to 256 bytes. The input is already typed; header
fields and three free links are initialized
before the projection creates field loans. This does not initialize an
untyped buddy span or discharge its typed-header frontier. It never borrows
the broad parent again
while child permissions or requested-byte references remain live.

The actual class-zero capacity remains 28. This fixed client owns a five-cell
prefix; its 184-byte remainder contains the 23 unbumped cells.

`SlabOwner` owns five non-Copy `Guarded` exclusive cell subloan capabilities.
`take_cell` moves the complete capability into a `LiveTicket` and leaves its
owner slot `None`; it does not borrow a caller-retained cell guard. Release
consumes the ticket by value. The checked source release step writes the old
free head into that exact cell only after its requested and padding loans end;
then `return_cell` moves the capability back into the empty owner slot. The
ultimate supplied image and its lifetime remain in scope throughout.

This proves ownership transfer of unique exclusive **subloan capabilities**.
It does not manufacture an independently allocated `Perm`, allow a ticket to
outlive its parent image, or prove arbitrary allocator histories. The separate
checked consuming wrapper composes the source-erased raw release step with the
ghost ownership return; it is not a replacement assumed allocator contract.

## Constructed lifecycle and frames

The initial header has `bump=4, live=1, free=2` and a valid free chain
`2 -> 0 -> 3 -> NO_SLOT`; cell 1 is a live neighbor. Each cell's stride is 8 bytes and
requested length is 1 byte. The client pops cells 2 and 0, releases cell 2 **onto the nonempty chain**
headed by cell 3, reallocates cell 2 at the same pointer, pops cell 3, then executes the selected
source bump of cell 4. Releasing cells 4, 3, 0, 2 yields
`2 -> 0 -> 3 -> 4 -> NO_SLOT`, `bump=5, live=1`.

It checks each unique pointer, empty issued slots, exact link words, the
neighbor's simultaneously live requested-byte loan, another live user loan,
cell tails after the two-byte free word, the 184-byte remainder, other
partial heads, page bins and header reserved bytes. It then ends the remaining
loans and rejoins the original typed image. Framing preserves `MaybeUninit`
values; it does not claim that all payload
cells were initialized. Rejoining the supplied image is not final-release or
buddy-span reassembly.

The selected pop, bump, unlink and nonfinal-release bodies pass strict
source erasure. Singleton `link_slab` remains the existing explicit
source-pinned, native-qualified import: the installed frontend still cannot
strictly match its nested dereference place. The constructed client reaches
link, unlink and relink with valid singleton state. The low-live release client
cannot enter the full-slab relink branch; its
link calls are separate explicit singleton calls. Full-slab and multi-slab
list transitions are outside this export.

## Qualification and controls

[Runner](../../tools/slab_tickets.py) and
[runner/source and provenance tests](../../../tests/verification/test_slab_tickets.py):

```sh
python3 -B tests/verification/run.py discover -p 'test_slab_tickets.py'
python3 -B verification/tools/slab_tickets.py all --imports \
  verification/tmp/slab-tickets-20261106T151109Z-positive-0a126e3f/native-imports.json
```

The ordinary runner freezes the clean source, translates with strict erasure,
enumerates every generated main and helper goal independently before proving,
and rejects extra/missing theory or report files. Normal installed caps remain
5 seconds/depth 6. Every semantic control keeps the true claim and adds a false
claim on the same valid references. Each must leave exactly one designated
client leaf open while every other inventoried goal closes.

| Consumer/control | Output ID | Reports/goals | Closed/open leaves | Actual child exit |
| --- | --- | --- | --- | --- |
| Positive | `7226f8a0` | 11/113 | 113/0 | 0 |
| Issued slot | `bc58dbb9` | 11/113 | 558/1 | 1 |
| Existing chain tail | `027a8c5e` | 11/113 | 558/1 | 1 |
| Live neighbor | `e947479b` | 11/113 | 558/1 | 1 |
| Bump accounting | `c1c1cf53` | 11/113 | 558/1 | 1 |
| Pop body | `f0067de7` | strict erasure | designated rejection | 1 |
| Bump body | `463f7320` | strict erasure | designated rejection | 1 |
| Prepend body | `e2a32c8c` | strict erasure | designated rejection | 1 |
| Consumed ticket | `21f3842a` | E0382 | designated moved ticket | 1 |
| Complete allocator-source native | `09e36d76` | 3 initial-byte cases | pass | compile 0/run 0 |

These are overlapping source scopes, not summed coverage. Final CLI exit:
**0**. Thirteen runner/source and provenance tests pass.

Root and the Hylix peer independently reviewed the adapter source before the
final run. Root then independently audited the complete frozen consumer source
inventory, all raw theories/reports, staged bodies and raw imported bytes,
original producer identity, exact controls, native compiler/artifact/sentinel
and actual CLI exit. That artifact audit passed before this Markdown-only
closure. No SDK, runtime or performance change is claimed.

All consumers explicitly import the complete six-suite native family originally
qualified at clean factory `f7cfa807126294cc40e4ca2c0b306c948b4e1356` / SDK16:
slab links, link negative, chain geometry, word read/write, and separate word
read/write negatives. Its exact raw ticket SHA256 is
`badc54421961800e0d183c0c927bfe5ecad36a0a5127e7339f6b2aaa12a9116b`.
Root independently reconsumed that original family at its actual historical
checkout and confirmed all 32 native input files are byte-for-byte unchanged.
The old f7 consumer remains unqualified; only its independently passing native
producer family is imported.

The optional component-local `--imports` adapter accepts only this approved
original path, raw ticket, clean producer identity and complete six-suite set.
It checks every original file inventory/hash, canonical stage, source closure,
manifest, native obligation, negative identity, tool and actual exit. It retains
the exact original raw bytes in the current receipt's staged inputs, with
producer and consumer identities recorded separately. All current consumer
sources, tools, checkout and complete Creusot inventories are independently
sealed; before/after reconsumption never rewrites original producer receipts.
The shared same-factory gate and default fresh qualification path are unchanged.
This explicit historical reference does not make relocated evidence fresh.
These records apply to the frozen consumer and its original helper bytes; they
do not claim a fresh run of a subsequently changed main checkout or validator.

Original producer IDs, retained under `verification/tmp/runs/`, are
`47ee5389`, `d0de15da`, `690f1c2f`, `f031e76b`, `2145d736`, `a3c5b0d3`;
their actual exits are 0, 1, 0, 0, 1, 1. The final native record
`09e36d76/native/native.json` has SHA256
`c4908fba56816d8e860e3029687a78fdb30473e3086fcd3e2d42cb22de89339a`.

The exact-span native witness compiles the complete actual SDK allocator source
modules and independently exercises the lifecycle
with three
initial-byte patterns, never allocates or returns a page, and checks the final
chain and parent rejoin. Its finite execution does not establish a universal
Rust alias model or Wasm theorem.

## Explicit leaves and remaining work

Five complete pinned trusted items remain: typed parent/field projection,
raw pointer addition, little-endian two-byte read, two-byte write with tail
frame, and actual singleton link import. Standard `Perm`, guarded borrow,
slice split, integer/pointer and reference semantics remain in the pinned
Creusot/Why3 tool and library boundary. New move/return helpers, byte seed lemma,
alignment, byte views, selected algorithms and the owning lifecycle are
checked; there is no whole-slab/allocator trust leaf or new pointer axiom.

B9-2's exact supplied-page small-order buddy result still lacks the typed
same-span header initialization bridge. This lane therefore keeps a supplied
typed span premise and does not import a broader origin claim. Production
PageSource/Wasm origin, all 28 issued cells/general histories, populated list
transitions, final live release, complete span reassembly and buddy return
remain separate work. Proof code is outside the SDK; no runtime registry,
metadata, scans or representation change was added. Runtime-defect count
remains **2**; this lane found none.

Earlier feasibility outputs and their actual failures remain ignored for
review: parser/Int frontend issues, strict nested-link/consuming-block erasure
frontiers, guard rejoin obligations resolved by explicit inner loans, and two
seed byte facts resolved with a checked bitwise lemma. The unqualified
`f7cfa807` ordinary positive (`0a126e3f`, exit 1) left only the final 184-byte
parent suffix equality open; explicit checked rejoin cut points resolved it.
The same-source `5bcfdb55` solver feasibility then closed 11 reports/113 goals,
with actual exit 0, but has no fresh native import family and supplies no
qualified claim. Two later fresh native attempts at the same source hit the
unchanged 90-second
link harness cap: consumer `0dacdb03` / producer `b2c6ee9c` ended with actual
outer exit 1; the one same-cap retry `ae208849` / `8bdac88d` was intentionally
terminated with actual outer exit 143 after its native family was already
irrecoverably failed by explicit 90-second timeouts. No limits were raised and
these attempts supply no qualification. An early ordinary launch
`33d0b927` was intentionally stopped with exit 143 before qualification to remove
unused multi-class fixture logic. It supplies no proof claim. Qualification
outputs are retained until integration review; none are committed.
