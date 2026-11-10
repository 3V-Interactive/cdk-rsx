# Nested native lifecycle fixture

This fixture checks populated nested module conversion, allocator ownership,
rollback and KEEP. Build four independent images through the
[SDK builder](../../../cdk-rsx/docs/building.md), using package
`rrt-arena-probe-canister`, this directory's `Cargo.toml`, name `probe` and
separate output directories under `tests/tmp`: no features for V1,
`business-two`, `revision-two`, and `incompatible-layout` respectively.

Run from the repository root:

```sh
node tests/pocketic/arena-lifecycle.mjs --source-root="$PWD" \
  --pocket-ic="$POCKET_IC_BIN" \
  --v1="$PWD/tests/tmp/arena-v1/probe" \
  --business="$PWD/tests/tmp/arena-business/probe" \
  --v2="$PWD/tests/tmp/arena-v2/probe" \
  --incompatible="$PWD/tests/tmp/arena-incompatible/probe" \
  --output="$PWD/tests/tmp/arena-result"
```

Arguments identify canonical artifact stems. Use fresh output directories.
This is a lifecycle fixture; it makes no Heavy16 performance claim.
