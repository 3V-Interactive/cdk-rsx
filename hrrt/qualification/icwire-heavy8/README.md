# Frozen Wire heavy8 evidence index

This bounded index preserves paths, sizes and hashes instead of duplicating raw
runs or Wasm binaries. [receipt.json](receipt.json) records the exact 270 frozen
inputs at measured `230e996d`, artifact/tool-verifier and raw-run pins, selected
features, settings, exact work, independent review receipts and every integration
difference against the existing main shared sources at `5db3c33a`.

The comparison is 258 identical inputs plus twelve explicit differences: five
HRRT documentation files, the disabled diagnostic self-call fix, one shared Wire
README, workspace declaration ordering, and four existing main Store files used
only through the native Wasm checker. No selected heap canister runtime code
changed. The Store paths are host build-tool inputs, not a canister dependency or
Store initialization. New README/evidence files are documentation only. Later
main shared-source changes need their own comparison; this index does not claim
a new build or measured result after integration.

Normal and observer runs complete exactly the same heavy workload and placement,
including all 512 block samples and zero errors/tails. Raw runs remain under
`rrt/tmp/hrrt/fourcans-icwire-full8-{ordinary2,observer}`; old Candid controls stay
historical under `fourcans-codec32-published-full8-*`. The first deep temporary-path
launch is separate infrastructure evidence and submitted no application work.
See [current result notes](../../../research/experiments/hrrt/notes-icwire.md) for costs and measurement limits.
