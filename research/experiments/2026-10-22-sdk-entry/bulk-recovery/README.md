# Runtime recovery and Nyxus allocation intent

Combined product source `c5c905dc2b3b7da6b9888336bd084d38c244cad3`, measured
from Main with receipt HEAD `904f811d`. This follows the separately frozen
[c865 entry-placement qualification](../qualification/README.md). Receipt HEAD
identifies the build checkout; source manifests identify the compiled product.

The [benchmark overview](../../../benchmarks/sdk-runtime-2026-10-22.md) and
[26-family tables](../../../benchmarks/minima/sdk-costs-2026-10-22.md) present the
measured costs. [Qualification](qualification-final.json) preserves the raw gate
outcomes; [parent selection](selection.json) records accepted tradeoffs separately.

Two changes are combined: optional numeric intent for new small Nyxus allocations,
and executable-replacement recovery of leftover Runtime page ownership. Ordinary
Global allocation keeps its own placement. Known-owner teardown, physical work,
memory loans and Hylix publication/flush barriers remain; the allocation census
and the requirement to free every ordinary byte buffer are removed. No previous
prototype handoff marker or allocator layout receives a compatibility adapter.

Persistent-to-Runtime exclusion comes from recursive data admission and audited
opaque kernel edges, not physical layout hashes alone. Recovery never interprets
old Runtime payload or guesses a forgotten retained owner's destructor. See
[runtime memory](../../../../docs/runtime-memory.md) and
[upgrades](../../../../docs/upgrades.md) for the supported contract and limits.

The [diagnostic](diagnostic/README.md) separately maps the current two-get entry
path on PocketIC `48c5543e…`. Complete matched qualification uses `2e1dae35…`;
their instruction numbers are not interchangeable. Baseline controls are reused
by hash. Native checks, source review, actual-Wasm lifecycle tests and performance
audits establish different guarantees.

The experiment deliberately leaks ordinary byte Vec/Box allocations, proves
successful reclamation over repeated KEEP upgrades, and checks that a rejected
or late-failed upgrade restores the old executable, ownership and byte contents.
Independent Hylix, callback and timer probes keep their original rejection
oracles. The exact source-only review and native checks are retained with the
qualification receipts.

[packet.json](packet.json) verifies the closed 233-file
[qualification archive](evidence/c5-qualification-2026-10-22.tar.xz), including
original compact results and complete derived execution/header ledgers. Raw
trace dictionaries and canonical binary/debug/source capsules are excluded and
remain pinned by their original receipts. The derived ledgers are not complete
raw-trace reconstruction. The earlier c865 control packet remains an external
published dependency. [Post-capture prose corrections](post-capture-prose.json)
identify the two noncompiled documentation/log-message changes after source
release; measured files and their hashes were preserved.
Verify either packet without extracting files using
`python3 verify.py packet.json diagnostic/packet.json` from this directory.

Raw working results remain below
`playground/sdk-entry-20261022/results/bulk-recovery/`; active and completed
measurements must remain distinct. The [parent experiment](../README.md) also
records rejected allocation policies and other unmerged attempts.
