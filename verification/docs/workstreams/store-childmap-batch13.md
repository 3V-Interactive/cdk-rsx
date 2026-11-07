# ChildMap prefix removal — batch 13

Work starts from factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane checks a new conditional
metadata contract and separate finite public SDK executions. It does not close
actual BTreeMap/RefCell/Context representation or physical owning-module proof
composition. SDK implementation and runtime-fix counter **2** are unchanged.

## Source and proved relation

The runner selects the actual complete `ChildMap::take_first` and `clear` bodies
from SDK `children.rs`. Their original control flow, borrow/error-conversion
chain, pop-before-detach ordering, break and count increment remain unchanged.
It explicitly specializes signatures/key/Identity to scalar u64, removes the
single `detach::<M>` type argument, and projects the immutable interior-mutable
receivers onto exclusive mutable carriers. Reversing the declared type-argument
normalization must recover each exact original body. The raw normalized bodies
are erasure targets only; checked methods have strict compiler erasure equality.
The scoped result applies to that projection, not the original representation.

The projection supplies executable, separately checked Vec adapters for ordered
pop, exclusive borrow success, owner-copy success and scalar directory/pending
detachment. These adapters define the assumed lower interpretation. They do not
prove actual BTreeMap ordering, RefCell permission, owner validation, native
identity generation or Context::detach's full guards. The qualified finite B11
ChildSlot/detach components are earlier evidence, not an imported arbitrary
state refinement theorem. One private standard-library TCB leaf restricts
Result::map_err to the already-proved successful borrow carrier and Error type;
the stateless error-conversion closure is therefore not invoked.

For an arbitrary finite valid ordered map and any usize limit, checked clear:

- Removes exactly `min(limit, original_len)` entries, preserving the exact
  remaining ordered suffix and owner scalar.
- Zeros exactly removed children in the directory; every other entry is framed.
- Appends their identities in order to pending, preserving its existing prefix.
- Preserves range, unique child identity, ordering and attached/pending agreement
  for the remaining entries. A separate checked corollary proves every newly
  enrolled identity occurs once, allowing unrelated old pending duplicates.
- Has a decreasing limit-minus-count loop variant and no unchecked overflow.

Checked take_first returns the exact first key/identity or None for empty input,
with the same single-entry partition/frame. The two-row constructive client
executes partial clear then take, preserving a separately populated directory
entry. No finite map-length bound, false no-effects-on-Err claim, physical memory
capability, owning key or module destruction theorem is supplied by these scalar
results. The projection excludes borrow/owner refusal and physical failure;
those complete runtime paths remain open. Partial correctness of successful
allocation does not prove memory/instruction budgets or OOM freedom.

## Independent controls and finite public execution

A reachable nonempty clear caller makes one false zero-count assertion. Only
that designated caller root may have one open leaf; every actual clear/adaptor
goal and the rest of the complete declaration inventory must be admitted. The
strict-erasure control changes only checked `count += 1` to `+= 2`. A separate
resealed source control changes both raw and checked increments; canonical
reconstruction must reject it even though its local receipt matches.
Original-artifact audit independently checks complete declaration, source/tool/
stage, commands/environments, actual exits, all goals/reports and summary.

The native witness uses complete public Store/Actor/Scope APIs, actual Nyxus
allocator, noncloneable keys with owning Nyxus Boxes, two real ChildMaps and a
ChildSlot sibling. Three fresh processes cover payloads 0, 1 and 255. Each
checks zero/partial/full clear, take_first plus reattachment preserving child
identity, exact key Drop, stale retired-child bindings and surviving sibling
bytes. Symbolic native test module tags are not ABI certificates. This is finite
native execution, separate from the conditional metadata proof; it proves
neither general owning histories, retained Wasm startup nor IC rollback.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_childmap.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_store_childmap
python3 verification/tools/store_childmap.py audit --output /original/output --seal-sha256 ORIGINAL_SEAL
```

## Diagnosed boundaries

Initial actual populated BTreeMap/Context callers at `8d3c8dbf0` (two keys,
original global unwind36), `406c90a0f` (default4 with explicit observer7 bounds)
and `961067d62` (one-key grouped forest) each reached the normal90-second Kani
cap. Standard generic node search/balancing continued expanding despite these
small concrete prestates. No assertion, unwind check or timeout was relaxed;
no partial output was admitted. Superseded callers are in Git history rather
than retained as dead proof code. Actual owning composition remains open.

The first projection at `ed6b0bc1b` stopped at two fixture typing mistakes;
`357b8c27a` then rejected the absent Result.map_err contract. The initial private
specialization at `061bab5f4` was rejected because extern-spec generic identity
must match std. At `c8d495bed`, adapters/witness proved but high-level goals
exposed overly strong Vec object/sequence identity demands. Later contracts use
exact extensional sequence frames, with explicit checked transition cuts.
Producer `d76cbc2b0` proved seven files/59 goals; `d7f6bb4f2` added the checked
pending-uniqueness corollary, eight files/60 goals. These are development runs,
not fresh qualifications of later runner/admission changes.

Final original cohort and independent review are recorded below after audit.
Generated reports, translations, binaries, receipts and caches remain ignored;
only authored proof/fixture/runner source, Cargo.lock and concise notes are kept.
