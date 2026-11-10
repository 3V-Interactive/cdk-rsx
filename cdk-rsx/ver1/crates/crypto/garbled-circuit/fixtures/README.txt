These are public, deterministic known-answer fixtures for the specified baseline.
They contain no application or participant secrets. The Python oracle never
imports or executes the Rust implementation under test.

Regenerate with Python 3 and an OpenSSL command line executable:

  python3 generate_reference.py --openssl /absolute/path/to/openssl

Check the retained bytes without modifying them:

  python3 generate_reference.py --check --openssl /absolute/path/to/openssl

An additional Node/OpenSSL check implements the equations byte by byte, instead
of using the Python generator's integer arithmetic:

  node check_reference.mjs

This checks the same independently generated values; both AES oracle interfaces
use OpenSSL, so it is not a differential between two independent AES libraries.

The generator first checks zero-key/zero-block AES-128 and the standard
000102...0f-key/001122...ff-block AES-128 example. It then derives 12 gate-hash
rows, eight half-gate rows and all four Boolean evaluations of each half-gate.
The JSON keeps the complete intermediate values. TSV rows support Rust tests
without a JSON or hexadecimal dependency. Each file starts with a header;
every hexadecimal byte string is in memory/transmission order, not a printed
big-endian integer. Large gate indices and tweaks are decimal strings so JSON
consumers cannot silently round them through IEEE-754 numbers.

hash-vectors.tsv columns:
  name, label_hex, tweak_decimal, tweak_le_hex, doubled_hex, aes_input_hex,
  aes_output_hex, hash_hex

half-gate-vectors.tsv columns:
  name, gate_index_decimal, a0_hex, b0_hex, delta_hex, tg_hex, te_hex, c0_hex,
  c1_hex

The source is the 2015 Zahur/Rosulek/Evans Figure 2 and Definition 2, instantiated
with the explicitly selected byte order, polynomial and public zero AES key.
The paper does not itself fix this repository's byte order or gate-ID mapping.
All labels have 128 bits. Byte zero bit zero is the select bit. Doubling shifts
the LE128 polynomial left and conditionally XORs 0x87 into byte zero. Tweaks
2*g and 2*g+1 are computed as u128 values before encoding. TG followed by TE
is exactly 32 bytes. The same tweak is used for a wire's two candidate labels.

These fixtures establish equation/encoding agreement, not protocol security.
The 2019/1168 concrete-security analysis applies to the fixed-key baseline;
128-bit labels alone do not establish 128-bit concrete security. A malicious OT
implementation would not supply malicious-garbler security, input consistency,
fairness or output authenticity. The fixed public Delta here is only a fixture;
real independent garblings require caller-supplied fresh secret randomness and
must not reuse their encoding information as independent one-time garblings.

All fixture generator code and generated vector data here are original and
licensed under LICENSE-MIT. No implementation code or paper text was copied.
OpenSSL is an external oracle, not bundled source; the run used OpenSSL 3.4.3
(Apache-2.0). Research/source identities and the verified backend selection are
recorded under crypto/research/experiments/2026-10-31-garbled-circuit/review/.

Primary sources:
  https://www.cs.virginia.edu/evans/pubs/ec2015/halfgates.pdf
  https://eprint.iacr.org/2019/1168
  https://csrc.nist.gov/CSRC/media/Events/mpts2020/slides/mpts2020-2c1-brief-xiao.pdf
  https://www.openssl.org/source/license.html
