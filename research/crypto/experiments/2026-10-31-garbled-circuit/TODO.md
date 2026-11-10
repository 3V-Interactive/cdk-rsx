# Garbled-circuit functions and measurements

Build reusable cryptographic functions and benchmark fixtures, not a game or application.
The fixed eight-bit equality circuit is a composition/correctness fixture.

- [ ] Portable label XOR, Free-XOR/NOT, GF doubling, cached public-key AES and normative gate hash.
- [ ] ZRE Half-Gates garbling/evaluation with exact little-endian fixtures and structural counts.
- [ ] BLAKE3 derive-key/XOF private RNG with chunking, domain and overflow tests.
- [ ] Fresh equality fixture; separate party state, constant-time output recognition and secret cleanup.
- [ ] Independent vectors, exhaustive 65,536-pair native circuit test and actual Wasm comparisons.
- [ ] Pin Chou–Orlandi and revised malicious SoftSpokenOT source, parameters, dependencies and checks.
- [ ] Qualify portable OT backend before exposing or measuring chosen-message OT. Report a blocker instead of substituting a weaker protocol.
- [ ] IC Wasm64 primitive/batch measurements, raw and harness-adjusted counters, whole execution/page fees and exact build receipts.
- [ ] JSON/CSV results, concise API/security documentation and one reproducible command.

Keep historical baseline evidence immutable. Never include signatures, simulated OT or
estimated instruction counts in gate-cost results. Malicious OT does not make honest
garbling maliciously secure or prove consistency with external state.
