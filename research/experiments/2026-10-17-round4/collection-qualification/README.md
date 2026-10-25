# Final collection boundary qualification successor

This reuses the existing two-artifact retained/stable qualification driver and normal SDK lifecycle. The historical round3 sources and receipts remain unchanged. It is a correctness extension of the existing 27-artifact campaign, not a new benchmark or runtime.

The original reference-bearing Radix pooled/ordinary transitions, duplicate-reference ownership, trap rollback/retry, settled KEEP, bounded reclamation and ordinary Hash growth controls remain. Four small owner-private maps add unit, all-zero fixed16, fixed17 and variable16 profiles. Identical empty/a/ab keys make structural private-slot counts comparable: unit and fixed16 must match, while fixed17 and variable16 must each own three extra value slots. Exact payloads and missing-key behavior are checked separately.

A second same-contract KEEP preserves all four attached maps and reloads bindings. One-item clears check remaining prefix keys after every removal, then active private slots return to the preceding baseline. This verifies the new inline representation and external fallbacks on actual IC Wasms; it does not claim migration from a prior collection format. Existing V1→V2 conversion cases build both artifacts with the selected format.

Build only after the measurement owner supplies the final selected source and shared target window:

```sh
export RSX_COLLECTION_QUALIFICATION_OUT="$PWD/research/artifacts/2026-10-17-round4/collection-qualification"
bash research/experiments/2026-10-17-round4/collection-qualification/build.sh
python3 research/experiments/2026-10-17-round4/collection-qualification/run.py
```

The unchanged build/freeze/archive pattern records source hashes, both compiler closures, wasm64 profiles, runner and transformer identities. The established PocketIC cleanup helper owns two workers. Earlier sources and executed evidence are never overwritten.
