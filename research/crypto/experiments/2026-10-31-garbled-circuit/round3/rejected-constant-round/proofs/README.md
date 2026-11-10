One constant-round key-addition candidate

`constant-round.patch` applies to the current scratch-reuse AES source. `git apply --check` passes. Baseline core SHA256: `fb3bfabfd38b88c82ccf030ec32a9544709fc1ae5c31ccfe0a2001e90a9a2f1f`. Candidate core SHA256: `1f72cfb587990c80937a9dc9ba8243d4d95561a2c7255c20f0a0c68b867ef245`.

The private `KeySource::add_to` method now takes its round as a const generic. Both key-source implementations explicitly XOR each of the eight planes. The encryption kernel calls the nine rounds with constant pairs `(layout,key-round)` of `(1,1),(2,2),(3,3),(0,4),(1,5),(2,6),(3,7),(0,8),(1,9)`, with key rounds 0 and 10 also const generic. There is no runtime selector or key-source trait object. Each call remains statically dispatched for its owner type.

All zero-key indices are now compile-time constants after inlining. That allows the compiler to fold immutable public schedule loads into vector constants and eliminate XORs against zero. The source still declares the identical private static schedule; a separate encoding or new key construction is not introduced. Whether the prepared Wasm actually removes data loads, storage, instructions or page admissions must be established by root's compiled inspection and matched measurement. Fully unrolling the round calls can also change compiled code size.

Generic secret-key expansion, its private owned schedule and `Drop` are unchanged. The general key source also uses eight explicit constant-index plane XORs. MixColumns, S-box, vector arithmetic, transpose, final row conversion, output methods and reused wiped scratch lifetime are byte-identical. No public API, profile or frozen GC suite bytes change.

Validation is in `check_constant_round.py`, `research/model-results.json` and `research/constant-round-proof.json`:

- Parses the candidate's exact explicit XOR plane mappings and nine round calls, comparing them with the baseline loop's complete sequence.
- Proves the unchanged generic expansion/Drop, equation bodies, scratch guards and other primitive source files by direct source comparison.
- Reads all 1,408 actual public zero-key array bytes from Rust, checks they are unchanged and verifies every byte against independent GF(2^8)/FIPS expansion. Schedule-byte SHA256: `a3e4fb0508bd668790781ae0ca6ad88f9df19dd4d826a90d57baece10f696dd9`.
- Executes the parsed constant-round model against native OpenSSL 3.4.3: 7,680 general-key candidate blocks over 256 keys and widths 1/2/4/8 including reversed lanes, plus 512 public-zero blocks.
- Passes FIPS known answers, 1,024 transpose basis bits, all 256 S-box values, 2,048 linear-layer blocks, all 12 frozen GC hashes, all 8 exact half-gate tables and 32 evaluator results.

This is source-model/native-oracle evidence. The Rust candidate was not compiled or executed by this agent. Main files, Cargo/lockfiles/caches and PocketIC were untouched. Root owns native crate tests, actual-Wasm general/public-zero key byte probes, compiled folding inspection and matched IC instruction/page measurements.
