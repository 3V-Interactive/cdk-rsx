# Rechain archive Reader probe

One prepared wasm64 image runs as three canisters. The source publishes
scalar records and hands an acknowledged prefix to an archive. The independent
indexer applies verified prefixes to a Nyxus vector and stores its Reader
checkpoint under the same typed root. The fixture uses Reactor permits and
bounded Wire calls for peer reads and transfer.

The host runner checks the source's archive redirect, accepts one record,
then performs drained KEEP of the indexer using the same prepared image. A
controller-only fault changes one returned archive payload. The Reader must
reject that response while preserving the checkpoint and projection. Once the
fault is cleared, the Reader resumes at the saved archive route, reads the live
tail and leaves each source value in the projection exactly once.

Run this local fixture with the repository test runner and a qualified
`POCKET_IC_BIN`.

```sh
python3 tools/test.py run --task integration:rechain-archive-reader
```
