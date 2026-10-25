# Paper-collection evidence packet

The [plan](plan.json) is FROZEN. Selected ic-v3 passes both independent final
audits: 32 scenarios / 1,024 primary committed updates, 13 profile/control pairs,
32 I/O diagnostic companions and nine lifecycle checks. Three older runs remain
partial: smoke-v1, failed ic-v1 and incomplete ic-v2. The
[dated report](../../../benchmarks/minima/papers-2026-10-21.md) and
[experiment](../README.md) explain the variants and measured scope.

The [sidecar](packet.json) records the archive/index/verifier hashes, sizes,
logical file counts and exact prepared modules. The archive includes the report,
all selected raw results/receipts, canonical manifests/interfaces/build/toolchain
receipts and embedded guest source, exact final/failed host sources, frozen
review audits, owner notes, independent oracle drivers, commands and licenses.
Within an extracted packet, selected result/audits are runs/ic-v3/result.json,
notes/review/ic-audit-ic-v3.json and notes/sync/ic-v3-final-audit.json.

From this directory:

```sh
python3 -B packet.py verify --sidecar packet.json
python3 -B packet.py verify --sidecar packet.json --extract restored
```

Verification needs only Python's standard library and no checkout, compiler,
server or network. The content-addressed tar.xz holds an index and SHA256-named
byte objects. It checks the archive/index, every object, safe unique logical
paths and every reconstructed file's original byte count/SHA256. Optional
extraction never replaces an existing file. Exact gzip reconstruction requires
the recorded zlib encoder (1.3.1); uncompressed source/trace byte slices remain
in the object store as well.

Canonical source files deduplicate across the three variants. Immutable trace
module catalogs and charge rules are exact byte slices, never parsed and
reserialized. Gzip headers/levels are retained and compressed hashes must match.
Prepared Wasms are included; optional raw/debug Wasms/native builder tools are
external under canonical output hashes. PocketIC/compiler/dependency binaries
remain external under source/session/toolchain pins.

Whole BuRR/PHOBIC/ZOR and summary-reference clones, downloaded papers/extracted
text, unlicensed/research-only upstream implementations, targets/caches,
executables and PocketIC state/server logs are excluded. Selected licenses/tree
metadata and reviewed revisions remain. The protected user draft is excluded
before file hashing. The original notes checkpoint was filtered before
publication to remove incidental named-target fingerprints/generated metadata;
all selected original note bytes remain unchanged.

Historical [native](native-final.json), [smoke](smoke-checkpoint.json),
[known-input](known-inputs.json) and [notes](notes-checkpoint.json) checkpoint
statuses describe their recorded scopes. They do not replace the final actual
audits. [Failure notes](../failure-notes.md) distinguish harness identity/stack
limits from library behavior. QSketch, ExaLogLog and Aeris have partial bounded
physical stacks but complete reconciled cost/block/API/page ledgers.

The [small packager checks](packet-selftest.json) cover exact identity/source
gzip/factored trace round trips and corruption, unsafe-path, wrong-size and
wrong-recipe rejection. They do not run the library, compiler or benchmark.
Maintainer assembly uses packet.py build only after an explicit final freeze;
it requires selected PASS results/audits and refuses to replace sealed evidence.
