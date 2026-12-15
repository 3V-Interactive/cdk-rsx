# Fresh Schnorr and checked coordinate hints

The primary workload verifies 100 BIP340 records from 100 different signers in
one update. Every record supplies its standard 32-byte x-only public key,
64-byte signature and 32-byte message, plus optional 32-byte even-Y coordinates
for the public point P and signature nonce point R. There is no scalar inverse
hint in Schnorr. The extra coordinates are public hints; they are accepted only
after canonical field decoding, curve-equation, matching-X and even-parity
checks inside the measured call. P-only mode omits one square root; P+R mode
omits both square roots in aggregate input preparation. Raw standard signature,
public-X and message bytes remain identical across modes and coefficient
transcripts do not include hints.

`fresh_verify_schnorr` calls pure call-local code without a root service, key
plan, preparation update or key/result cache. Individual mode parses every row
freshly. Its hinted implementation uses a single joint multiplication, without
singleton-batch transcript or coefficient overhead. P-only individual mode
checks the resulting parity/X; P+R compares against the checked R point.

Aggregate variants use the existing prototype transcript-weighted BIP340 policy
with Pippenger W5, Jacobian W6/W7 and Jacobian GLV W7/W8 controls. An accepted
aggregate marks all rows accepted under that policy and reports
`aggregate_attempts=1, individual_checks=0`. It is not a report that 100
independent point equations were evaluated. A false equation or malformed
admission triggers complete independent verification of every row, rechecking
each supplied hint; both the attempted aggregate and every fallback check remain
inside the body interval. `aggregate_error_code/index` distinguish malformed
admission from an aggregate equation returning false. Partial admission never
becomes a claim that all 100 hints were checked by the failed aggregate.
`logical_operations` counts supplied rows visited and `individual_checks`
counts single-verifier invocations. Malformed scalars or bad hints can reject
before a complete point equation; their counters do not imply full arithmetic
on every rejected row. Each fallback invocation preserves all required checks
in the same order as the corresponding individual verifier.

The body counter starts before output-buffer allocation and counts descriptors,
fresh terms/scalar encodings/buckets, all crypto work, verdict writes and
temporary destruction. Caller scratch is dynamically sized to the actual
cohort, including N500, without a large default array on the Wasm stack.
`workspace_bytes` reports backing storage for terms, scalar encodings and the
selected bucket implementation; it excludes descriptors, input/output buffers,
allocator metadata and stack usage. Actual endpoint traces include Wire decode,
lifecycle, body, output encoding and page charges. No control or page costs are
subtracted. Fresh records do not guarantee cold allocator or heap regions.

Each Wire record carries fixed 32-byte fields and a variable-length signature.
The handler checks for a 64-byte signature and reports malformed signatures
per row. A request can carry up to 500 rows in 128 KiB, subject to IC Wire's
built-in traversal, depth and allocation limits.

The maximum-width test fills all 500 records with `0xff` bytes and supplies
both hints. It roundtrips the 97,505-byte request and checks that both
encoding and decoding fail with a 97,504-byte cap.

The host uses the installed `@noble/curves`1.9.7 signer and verifier under
`tests/pocketic/node_modules`, with no new dependency. Native and host tests use
the official BIP340 vector corpus. Synthetic keys/messages/auxiliary values are
deterministic test fixtures; the host archives all exact signed records and
independently rechecks signatures, curve coordinates and population uniqueness
before starting a server, including when `--corpus` reuses an archive.
`many-keys-distinct` is primary. `one-key-distinct` and `same-tuple` are separately
labeled diagnostics; even repeated tuples are checked on each visit.

Run the focused host checks without a canister or server:

```sh
node --test benches/crypto/schnorr-wire-vectors.test.mjs
node benches/crypto/schnorr-wire.mjs --corpus-only --batches 100 \
  --out crypto/tmp/schnorr-corpus100
```

After the root owner builds a fresh canonical debug artifact using the ordinary
SDK builder, run from the repository root:

```sh
node benches/crypto/schnorr-wire.mjs \
  --artifact /absolute/canonical-artifact --out /absolute/new-results \
  --pocket-ic /home/devbox/.local/bin/pocket-ic \
  --batches 100 --populations many-keys-distinct \
  --backends individual,pippenger-w5,jacobian-w6,jacobian-w7,jacobian-glv-w7,jacobian-glv-w8 \
  --hints none,public-y,public-and-nonce-y \
  --patterns valid,invalid,mixed --samples 3 --profiles 0
```

Reuse `--corpus /previous-results/generated-corpus.json` for exact input matching.
The default diagnostics include wrong P-Y, wrong R-Y where present and
noncanonical S; optional odd/noncanonical Y controls are listed by `--help`.
Changed-message invalid/mixed cases preserve canonical scalar/point inputs and
exercise the complete aggregate before fallback. Wrong-hint and malformed-S
costs are rejection diagnostics, not full-equation throughput.

`--profiles 1` captures only the first selected row's valid verify/control pair
with matched unprofiled companions; select the desired backend and hint mode
first. Traces retain committed message instructions separately from all
physical attempts/DTS round instructions and cycle debit. Profile ledgers,
bounded stack details and source-boundary completeness stay explicit. The host
owns and stops only its own server and removes only its verified executable
copy after successful shutdown. This source/native lane makes no fresh IC
performance claim until a canonical artifact is installed and measured.
