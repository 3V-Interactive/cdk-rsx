# Native provider growth boundaries

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This work changes no SDK source,
runtime layout or instructions. It extends the former empty-Vec-only
[nonallocating provider check](platform.md) to arbitrary existing native Vec
contents and lengths.

The [checked shadow](../../proofs/provider/creusot/native_provider_growth.rs)
retains the complete actual `VecBacking::grow_to` body, including its allocating
branch. Strict erasure and a separate byte-identical body comparison bind it to
the SDK implementation. Its explicit precondition admits exactly requests whose
byte multiplication overflows, or whose requested byte length is already
initialized. It proves:

- Overflow returns false and preserves the complete original byte sequence.
- Already-satisfied requests return true and preserve the complete byte sequence.
- Resolving the provider loan reconnects the final bytes to the original Vec.

The result covers arbitrary native Vec contents and lengths, not a finite byte
window. Concrete checked clients demonstrate empty zero growth, requests below
and at an existing two-page length, overflow rejection, and preservation of an
existing partial tail. The last case deliberately does not admit that partial
image as retained storage; [retained admission](native-image.md) rejects it.

No additional `extern_spec!`, trusted allocator operation or assumed provider
growth law is introduced. The pinned Creusot standard library has no
`try_reserve_exact` or `resize` contract: its impossible call preconditions must
be proved unreachable here. This is a check of nonallocating paths, not a proof
of those library methods or successful native growth.

## Qualification and reproduction

Use the existing immutable pinned verifier installation; do not run setup from
a component worktree:

```sh
python3 verification/tools/native_provider_growth.py all
python3 -m unittest discover -s verification/tools -p test_native_provider_growth.py
```

The runner enumerates each fresh main and imported goal before proof search,
requires the complete report population, and rechecks sources, staged files,
installed binaries, configuration and imported translations at consumption.
The semantic control changes the existing-byte witness to a false zero claim;
only that one designated leaf may remain open. All other main/imported goals
must close. A distinct control changes the actual multiplication and must fail
only its exact strict-erasure error. Neither an unrelated compiler failure nor
an incomplete/changed inventory qualifies a control.

Frozen-source qualification at factory
`83754b54bab14f263cb579a18845ecc69d4349cc` on immutable frontend
`6jsb7a72jzazhdgzpil4sh0w75lk8a70` passes **five reports, 23 freshly inventoried
main/imported goals and 23 closed leaves**. The semantic control retains all
five reports/23 goals, closes 34 leaves and leaves exactly its one false byte
assertion open. The multiplication change fails only its designated strict
erasure error. Sources, staged files, binaries, configuration and imported
translations pass their consumption rechecks. The existing five-second/1000-MB
profile and depth six are unchanged.

All twelve focused runner tests pass, covering changed bodies and assumptions,
unchecked original calls, exact report populations, omitted imports, changed or
extra inventories, unrelated open goals and symlinked reports. Documentation
checks pass 1,475 local links in 224 Markdown files; research indexes and the
committed-baseline whitespace check pass. SDK source remains clean and unchanged.
The initial exploratory positive has the same five/23/23 scoped result but is
not relabelled as the final frozen-source run. Generated translations, proof
reports and logs remain ignored and are removed after these findings are
preserved.

## Remaining boundary

Successful allocating growth, empty image provisioning, reserve failure, the
exact newly zero-filled suffix, pointer relocation and live application loans
remain open. The native Vec's ownership semantics, the verifier/compiler and
their standard contracts remain trusted. No Wasm/IC physical-memory refinement,
whole native provider admission or performance measurement is claimed.
