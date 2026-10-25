# RootHot and census diagnostic packet

This packet preserves the closed **48c diagnostic** captures from actual Main5c
and Mainc865. Broader production, Heavy16 and lifecycle conclusions belong to
separate **2e qualification** records; these totals do not establish equivalence
between server versions.

| Exact get | Main5c instructions / heap | Mainc865 instructions / heap |
|---|---:|---:|
| FixedVec |574698 /560000|414722 /400000|
| SortedMap |668611 /640000|508635 /480000|

Census removes H18 in both complete access/dirty/read sets: 160000 fewer page
instructions and 24 more static instructions. Both adjacent unprofiled/profiled
instruction deltas are zero. The fixture still allocates its one-item index Vec;
the captured `indices().collect<Vec<u64>>()` caller is preserved. This allocation
is endpoint preparation, not a requirement of every SDK call.

All **eleven** actual census page-fault events map through the exact canonical
prepared/raw origins, archived DWARF and source capsule. RootHot's fifteen events
also map. Outer traces, page events, accessed/dirty sets and read masks are complete
and unsaturated. Runtime origin dictionaries and physical-stack details remain
truncated. First faults identify openers; masks do not assign per-byte Rust origins.

The packet contains original trace gzip bytes and dictionaries verbatim, both full
canonical core artifact bundles including raw DWARF, exact official source/debug
capsules, native census receipts, source reviews and source snapshots/patches for
7516/5c/c865. Identical source bytes are stored once using the existing proven
Minima packet codec; every original compressed capsule must reconstruct to its
recorded SHA256. No server executable, cache, build, new capture or protected user
file is included. Main7c/packed32 images are context only; their raw trace/debug
bundles are outside this packet.

Verify and optionally materialize readable files and images:

```sh
python3 packet.py verify
python3 packet.py verify --extract /tmp/census-evidence
```

Keep `packet.py`, `codec.py` and `packet.json` next to the archive. Verification
checks the archive, every stored object and every reconstructed logical file.
Exact gzip reconstruction uses recorded zlib 1.3.1. It executes no Wasm, guest,
native artifact or compiler. The extracted `INDEX.md` links all eight PNG capture
rows; only the four RootHot/census rows have full traces and artifact replay here.
Canonical `tools/wasm-symbolize.py` and the exact native origin tool are included
for optional source remapping with official LLVM tools.

Actual Main builds recorded HEAD7516 with uncommitted candidate code. The closed
capsules preserve those exact compiled bytes. Git snapshots cover the 1737 frozen
package paths; commit objects and three scoped patches preserve exact source
identity without claiming a complete repository checkout or compiler environment.
No live source or excluded draft is needed to inspect the packet.

The viewer was intentionally kept alive at <http://127.0.0.1:38337/> on PID4056539,
with collection stopped, no retained snapshots and a seven-day inactivity TTL.
That is a dated runtime observation; exported images remain usable after expiry.
Cleanup of that owned instance, while still present: `kill -TERM 4056539`.
