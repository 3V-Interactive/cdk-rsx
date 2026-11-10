# Chat correctness fixtures

This package preserves the Chat population generator, bounded workload inputs,
acceptance checks and host tests. Its application is
[rrt-chat](../canisters/rrt-chat/README.md). Runtime performance qualification
belongs to [RRT Heavy16](../../bench/rrt/README.md).

```sh
npm ci --ignore-scripts --prefix tests/rrt-chat
npm --prefix tests/rrt-chat test
```

Build the canister with the [canonical SDK builder](../../cdk-rsx/docs/building.md).
`npm --prefix tests/rrt-chat run correctness -- --build-dir=/absolute/artifact/dir`
exercises generated Wire actors using prepared artifacts. Select the qualified
PocketIC binary explicitly. Source pins and earlier Chat performance findings
remain in [research](../../research/experiments/rrt/).
