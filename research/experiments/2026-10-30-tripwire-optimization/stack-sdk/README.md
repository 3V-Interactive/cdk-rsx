# Generic owned stack encoding — 30 October 2026

SDK candidate `110c5c84711fb1c7c97e801d65359cb303ea2d93` is based on
`74b4e6c93212dd927525aeb70a293509b557fb8d`. The proper standalone worktree is
`/srv/shared/code/newstack/playground/tripwire-opt-20261030/stack-sdk`, on branch
`experiment/tripwire-opt-20261030-stack-sdk`. Its Git root was verified before
edits; only compiler and dependency caches are symlinked. The measured SDK and
application experiment worktrees remain unchanged.

Generated Args gain `args.encode_stack::<CAPACITY>()`, returning
`Result<StackEncoded<CAPACITY>, Error>`. A synchronous Tripwire endpoint can
return this owned `AsRef<[u8]>` carrier directly. Its private initialized
`[u8; CAPACITY]` and length contain no source or Args borrow. `as_ref`,
`as_slice`, `len` and `is_empty` expose only the successful encoded prefix.

The generic runtime constructor calls an encoder once and requires its
successful slice to start at the destination and fit its capacity before
publishing the owner. Shifted, foreign and oversized slices fail with
`Error::Bounds`; encoder errors publish no output. Generated Args use their
existing checked `encode_into` with no additional sizing pass. A const assertion
rejects a chosen capacity below the compiled fixed header. Dynamic payload
overflow remains `Error::BufferTooSmall`, after the existing input bounds.
Typed child/list checks, encoder bytes and native schema identities are unchanged.
There is no heap allocation, unsafe operation, decode, schema registry or new
inline annotation in this helper.

The entire chosen capacity is initialized, and moving the owned carrier may copy
inline bytes. Those are ordinary costs of this API; no new IC performance claim
is made here. This supports replacing an application-specific stack reply owner
if the separately measured ingress experiment is selected. It is not an
additional workload or a change to any frozen candidate.

The [focused native gate](native-summary.json) passes 107 tests/doctests,
including six new functional tests, a positive ownership example, a fixed-header
compile-fail example and the existing primitive-shadowing test extended to this
method. Coverage includes zero/exact/spare capacity, dynamic payload overflow,
field and child/list bounds, exact independent byte recipes, ownership beyond
borrowed Args/request scope and adversarial writer prefixes. All 429 tracked
source hashes remain unchanged; full locked/offline metadata resolves 31 local
packages under the intended worktree. Git status stays clean. No failed gate or
source correction occurred. The [log](native-attempt1.log) and
[source hashes](source-before.json) preserve the exact tested source.

The SDK facade already reexports `cdk_rsx_tripwire::*`, so this carrier needs no
new facade plumbing. Pinned formatting, diff checks and the SDK documentation
check passed; the latter checked 382 local links in 64 Markdown files.
Independent source review also passes initialization, exact-prefix publication,
HRTB ownership, static capacity admission and preservation of the checked
encoder's field/child/error order. No actual artifact or performance result is
assigned to this helper.

Commands used while holding the parent's exclusive target lease:

```sh
export CARGO_TARGET_DIR=/dev/shm/newstack-rrt-parity-20261027/target
export TMPDIR=/dev/shm/tripwire-opt-20261030-stack-sdk-native
source /srv/shared/code/newstack/cdk-rsx/ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --offline --locked --format-version=1
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-tripwire -p cdk-rsx-tripwire-derive --offline --locked
```

The lease was released immediately after source verification. The parent owns
any integration and actual artifact validation; this source does not inherit
the measured `fa4477a` or ingress results.
