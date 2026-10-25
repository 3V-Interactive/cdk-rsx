# Verify the allocator trial packet

From the repository root:

```sh
mkdir -p playground/allocator-evidence-check
tar -xf research/experiments/2026-10-21-allocator-papers/evidence/allocator-trials.tar.xz \
  -C playground/allocator-evidence-check
python3 -I -B playground/allocator-evidence-check/allocator-trials/verify-manifest.py
```

The verifier is inside the packet and checks every included file against its
manifest. [Packet hashes](manifest.json), the [full manifest](trials-manifest.json)
and [recorded isolated verification](verification.json) pin the copy retained here.
It runs no builds or canisters and does not re-audit external raw Heavy16 traces.
The packet explicitly lists those omitted inputs and preserves strict live audit
receipts. The earlier paper-review packet has its own unchanged hash receipts.
