# Final selected Ashroot scale gates

Both actual IC gates pass against exact factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22` / SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Complete canonical outputs and source identities were verified before and after. All owned servers exited 0 and removed their short temporary directories.

| Gate | Public methods | Declared Rust DTOs | Published Wire definitions | Prepared uncompressed Wasm | Measured calls | Guest instructions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| API100 V1 | 107 | 208 | 20 | 1,651,049 B | 211 | 154,541,991 |
| Shared V1→V2 | 7 | 8 | 8 | 1,002,827 → 1,125,336 B | 127 | 265,414,671 |

The API100 gate roundtripped every distinct method's actual artifact-owned request/response codec across six payload families and rejected oversized input before transport (two tests passed, none skipped). It then called all 100 extra methods on IC and verified their private-storage point reads and payloads. The independent World verified all 1,000 rows, all primary/score reads, all 50 ordinary/reverse indexes, CRUD, uniqueness, prefix/admission behavior, relationships, cycles and budgets. This supplied V1-only image is labelled V1_ONLY, with no migration claim for that cell.

The matching shared-protocol pair passed FULL: exactly one actual KEEP preserved edited stored fields/digests across all 1,000 rows and verified every rebuilt index, changed V2 relationship policy and fresh writes. The KEEP itself executed 131,558,409 guest instructions. Its management compilation debit is recorded separately in JSON and is not added to an operation's guest count. Forced late-callback trap rollback belongs to the separately scoped D1 lower-memory mechanism evidence.

Prospective private closures matched byte-for-byte before and after each gate: 1,965 files for API100 and 1,970 for the pair, including the unchanged exclusive 1,903-file package copy, exact Node/PocketIC binaries, actual helper code and artifact-owned SDK runtimes/codecs. No npm, shared dependency mutation, source change or compiler was used. The next/tests/pocketic dependency link remains unchanged for other owners' read-only use.

Exact result, artifact, closure, shutdown and codec-test hashes are in final481-scale-gates.json. Full raw traces, state/World checks and per-call counters remain in the two result directories. Inventory: final481-scale-inventory.json. No archive assembly has started.
