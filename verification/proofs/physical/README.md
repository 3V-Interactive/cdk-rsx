# Native byte and word checks

Run from the factory root:

```sh
python3 verification/tools/physical.py
python3 -m unittest discover -s verification/tools -p test_physical.py
```

The runner selects complete private `read` and `write` source items from the
pinned SDK. It preserves their bytes but places them in a different `Window`
receiver with an exclusive 24-byte array and inherent `control_ptr`. It does not
implement `page_pool::Backing`, construct a Pool or admit a saved format.

The checks cover every valid window start, arbitrary bytes and new word bits,
exact native little-endian value/frame effects, and a concrete three-word image
client. The ordinary shared oracle is executed and proved, never stubbed or
trusted. A false big-endian correspondence must produce exactly the designated
failure and a reachable asymmetric input.

Read the [physical scope](../../docs/workstreams/physical.md) before reusing the
result. It does not provide a full-page resource, permission transport, native
relocation, Wasm provenance, payload allocation or empty-provisioning theorem.
All source, target and tool identities are refreshed per run; generated files
stay beneath ignored `verification/tmp/` paths.
