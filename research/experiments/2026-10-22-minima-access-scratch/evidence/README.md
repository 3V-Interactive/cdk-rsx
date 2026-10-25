# Compact access and scratch evidence

The single archive `minima-access-scratch-2026-10-22.tar.xz` preserves the new
combined and selected 590-row cohorts, workspace placement variants and lifecycle
controls, sorted singleton supplements, installed Wasms, interfaces, manifests,
source patches and reviews. Selected compiled source is `614c714f`; the combined
`8f8ea9d8` cohort remains distinct. See the [study](../README.md).

The earlier qualified baseline corpus is referenced rather than copied:
`research/experiments/2026-10-22-minima-writes-round2/evidence/minima-writes-round2-2026-10-22.tar.xz`,
13,081,148 bytes, SHA-256
`5d4e12c73d5c95d3953eab74ddbd68a12806d8d92a57f18f5504f788a86c48dc`.
The newly measured baseline lifecycle and singleton controls are included here.

[verification.json](verification.json) records the archive identity and stored
member verification. [members.json](members.json) lists every retained payload;
[omissions.json](omissions.json) records exclusions and original trace hashes.
Derived trace JSON removes only top-level `modules`; every other parsed value is
retained, including execution attempts, fees, ledgers and truncation flags.
Original gzip/raw hashes and matching receipts remain. Raw/debug Wasm, source
archives, server executables, compiler/dependency caches and temporary servers
are excluded. This is a measurement/review packet, not a self-contained compiler
or full symbolization environment. Existing recorded raw-audit results remain
distinct from the stored-byte verification below.

From this directory run:

```sh
python3 verify-evidence.py .
```

The verifier checks archive and manifest hashes, then streams every stored member
without extracting files or executing payloads. Packaging tools, plan, source
preservation receipt and the original-hash projection rule are retained for review.
