# SDK checked-slice-copy candidate — 30 October 2026

Candidate A is SDK `fa4477a`, based on `74b4e6c93212dd927525aeb70a293509b557fb8d`.
The independent proper worktree is
`/srv/shared/code/newstack/playground/tripwire-opt-20261030/sdk` on branch
`experiment/tripwire-opt-20261030-sdk`. Its Git root was verified before edits;
all SDK source is checked out locally. Only the pinned `.rustup` and
`.cargo-home` caches are symlinked to the main SDK checkout. The factory source
baseline is `4287cf9c`.

The runtime diff adds `#[inline]` to `SliceSource::copy_range`. The maintained
call trace is refreshed separately in the same commit. Offset overflow,
source-range admission, destination copying, lazy validation, source lifetimes,
message layouts and wire bytes are unchanged. There is no new API, tagged
source representation, automatic payload cache or persistent state.

The selected prior artifact's
[packed-row iterator inspection](../../2026-10-29-tripwire-typed/reviews/usage-inline2-static-review.json)
still contains a direct call to `SliceSource::copy_range`; that checked function
ends in `memory.copy`. Making its body available at the known slice call sites
may let the compiler replace fixed-header copies with direct scalar reads.
This is a source/codegen hypothesis, not a measured instruction reduction.

The prior source-window constructor/copy inlining is already in the baseline.
The earlier rejected shared-writer/sizing and executor-Control outlining
experiments are not repeated. The candidate changes neither initialization nor
persistent representation.

Before Cargo, `git diff --check` passed and `python3 tools/check-docs.py` checked
381 local links in 64 Markdown files. The focused native gate passed all 99
tests/doctests, including Window6/List8/Structure7/Nested10 and slice/source
bounds and ownership coverage. Full locked/offline metadata resolved 31 local
packages beneath this independent worktree. All 428 tracked source hashes
remained unchanged and Git status stayed clean. The parent's exclusive lease
of `/dev/shm/newstack-rrt-parity-20261027/target` was released immediately after
these checks. See [the native summary](candidate-a-native-summary.json),
[native log](candidate-a-native.log), and
[source hashes](candidate-a-source-before.json).

Focused native commands, from the candidate SDK root with the pinned environment:

```sh
export CARGO_TARGET_DIR=/dev/shm/newstack-rrt-parity-20261027/target
export TMPDIR=/dev/shm/tripwire-opt-20261030-sdk-native
source /srv/shared/code/newstack/cdk-rsx/ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --offline --locked --format-version=1
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-tripwire -p cdk-rsx-tripwire-derive --offline --locked
```

Facade tests were not repeated: this annotation does not change facade or
generated interfaces. Both Tripwire package doctest suites were included.

The parent owns canonical builds and actual Heavy16/callback qualification.
Compare exact installed Wasm bytes against 3,644,159 bytes (approximately ±2%),
then compare complete Heavy16 instructions and cycles with unchanged work,
traffic, latency, memory, retries and traps. Inspect the matching raw Wasm's
`FrameListIter::next` and its call targets; native timing or the source annotation
alone does not establish a gain. Frozen selected Heavy16 remains 82,695,510,009
instructions, 42,319,040,000 included page instructions and 350,570,464,018
cycles until the new artifact is measured.
