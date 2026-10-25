# Independent checks

These Python standard-library scripts read the stored fixture data without
importing the JavaScript host model or any sketch implementation. Run from the
parent evidence directory with normal Python assertions enabled:

```sh
python3 independent-reviews/audit-costs.py small/results.json.gz small/raw-traces.tar.gz
python3 independent-reviews/audit-costs.py large/results.json.gz large/raw-traces.tar.gz
python3 independent-reviews/audit-accuracy.py small/results.json.gz large/results.json.gz
```

Each command prints a receipt. Optional `--out PATH` writes a new receipt and
refuses to replace an existing file. Inputs may use relative paths. The cost
checker also accepts an original uncompressed `results.json` and fixture
directory in place of the compressed record and tar archive.

The cost checker reconciles every explicit scenario execution with the raw
instruction, page-fee and cycle records, including physical-call counts,
interaction denominators, module/server identities, query disposition and
unavailable query dirty-page tracking. The three bounded profiles are separate
from the 27 ordinary scenarios. Summed scenario totals are an audit checksum,
not a pooled application score. Seed calls, lifecycle calls and canonical
artifact provenance remain with the parent evidence verifier.

The accuracy checker reconstructs seed identities and the deterministic
accepted-event workload in Python. It checks exact event identities/checksums,
all observed kind counts, revision bytes and quantile targets, audiences,
dimension counts and per-post activity. It also checks the sealed snapshot
fingerprints, exact membership/range/audit replies, 32 signed reconciliation
differences and bounded partial refreshes. It compares approximate estimates
with independently reconstructed exact facts; it does not reproduce the
probabilistic algorithms or claim a global statistical guarantee.

`small06-cost-audit.json`, `large02-cost-audit.json` and
`accuracy-independent.json` preserve the original independent review against
Small06 and Large02. Their historical paths identify the reviewed records.
`verification.json` pins the portable inputs and records successful execution of
all three CLI commands above, including the expanded discovery checks.
