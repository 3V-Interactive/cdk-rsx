# Independent empty stable owners

**Fixed and native-qualified at `1388fb32`**, based on exact
`7d89560f3021a85893e4e07d65bdab0b8e721a4d`. The new first regression fails
with `Borrowed` before the fix: two different stable modules with `Codec::SIZE=0`
both receive `Block::NULL`, so `FrameRecords`' `(Block, TypeId)` key aliases their
decoded `()` and borrow state. Distinct native module loans do not disambiguate
that shared entry.

The production change is confined to `Record::new`: allocate `T::SIZE.max(1)`
and write `[0]` when `T::SIZE == 0`; otherwise write the original encoded bytes.
Empty codecs retain width zero. Their actual allocation now has a distinct
offset/generation and one initialized payload byte, including after reuse.
Neither Record's native fields nor the cache key, APIs or frame ownership model
change. The size decision is a monomorphized associated constant, with no new
per-record flag, runtime metadata check or nonempty encoding/publication step.
No fake identity, compatibility reader or migration is introduced. This is a
fresh prototype allocation policy; no old zero-owner image is claimed compatible.

`stable::Cell::new` was already correct at the exact base: it allocates
`T::SIZE.max(1)`, initializes that full extent and encodes only `[..T::SIZE]`.
Its decoder rejects NULL. **No production Cell change** was made.

All **12 Store stable tests and one focused Cell regression pass**. New coverage
proves independent empty module readers/writers, same-module exclusion, and
owner-local replacement followed by old Record Drop or `into_value` while a
different module remains read-held. Reuse must preserve the physical offset,
change generation, reject the old handle and zero a deliberately poisoned byte.
Native reopen and a real module conversion retain independent access; every
allocation is reclaimed exactly once. `Upgrade::convert` keeps its existing
no-live-loans boundary; the held-reader case uses the permitted owner-local
Record replacement/value-conversion path. The Cell test similarly exercises
independent guards, retirement, stale alias rejection and initialized reuse.
Existing nonempty encode/read/write-count and ownership tests remain passing.
The IC reviewer independently confirms the production and test proof.

The [compact native receipt](../../../rrt/tmp/stable-round3/empty-owners/receipt.json)
pins the original failure and passing logs. Commands export
`CARGO_TARGET_DIR=.../rrt/tmp/perf-round12/ownership-native` and the lane TMPDIR
before sourcing `ver1/tools/env.sh`, resolve full locked offline SDK metadata,
then run `cargo test --manifest-path ver1/Cargo.toml --locked --offline --package
cdk-rsx-store --test stable` and the named Cell regression in
`cdk-rsx-collections --test stable`. Content/checksum freshness is enabled.
The isolated `empty-owners` worktree leaves main and promoted artifacts untouched.
No Wasm build, new IC fixture or full SDK rebuild was performed in this lane;
root owns subsequent actual main workload/lifecycle qualification. The native
target lease is released.
