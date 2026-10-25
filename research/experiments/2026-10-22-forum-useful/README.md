# Useful forum experiment receipts

The adjacent report is `../../benchmarks/forum/useful-2026-10-22.md`. `forum.csv`
contains all small/large cost rows, including three separate profile captures;
`minima.csv` and `minima-comparison.json` retain all 596 primary collection cases.

Run `python3 evidence/verify.py` from this directory, or invoke that path from any
working directory by supplying its absolute path. `evidence/INDEX.json` maps original paths to deduplicated
objects in `objects.tar.gz`. Exact local source/host bytes and complete primary
trace bytes are retained. The verifier reconstructs raw primary traces and checks
all included payloads, source hash inventories and complete cost rows. Source
archives are projected to metadata plus local source references; their original
hashes are retained, but their original gzip bytes cannot be reconstructed.
Wasm/helper/debug binaries, external registry/toolchain contents and full profile
captures/origin dictionaries are omitted with their original hashes. Profile
ledgers/flags, lifecycle receipts and independent raw audits remain. No original
absolute paths, server executable, package installation or build cache is needed.

The packet preserves the rejected first small clock qualification (PocketIC
setTime needed tick before a query), early host-interface typo, pinned-compiler
persisted Option/fixed-array drop-glue rejections, wrong diagnostic feature name,
unmatched default-profile fixture attempt, and original strict profile failures.
The corrected forum host has exactly the same bytes before and after. No large
population was repeated for a minor host or documentation change.

Core/sketch primary continuation is a separately reviewed host-only derivation.
It preserves original strict validation and guest sequence. It qualifies primary
measurements/lifecycle while retaining the exact active-module 262144-range cap
as FAILED_MODULE_ORIGIN_MAP_CAP. Unknown errors remain fatal. Its pure-wrapper
24-control review and exact source-transform audit are retained in the packet.

Unmeasured future ideas are preserved in minima-results/FUTURE-IDEAS.md inside
the packet. No offset-narrowing/compiler-range or stack-array gain is claimed.
Popular-post preparation/copying and possible stack-region fee tradeoffs require
a separate future round. The current full stack was retained with every measured
regression explicit.
