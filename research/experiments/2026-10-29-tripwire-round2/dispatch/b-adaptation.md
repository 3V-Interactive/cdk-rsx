# B owned-byte application adaptation

The SDK Tripwire/derive native tests and doctests for candidate 241e5a2 passed
under root's shared target ownership; root preserved the output in
`native-tests.log`. This app-adaptation lane did not run Cargo.

Root handed this lane exclusive write access to the proper B factory worktree
`../b-integration`, initially factory `226dc45c839d55e41b5b8e6d752a6f7f8150ab2a`
and SDK `cb0505c6a77a00314cfbec804114c20c9fa2fe36`. The SDK includes the tested
SourceRef change plus root's separate inline response experiments. This lane
made no SDK change.

B app changes are frozen at factory
`373f1f67781e121c32811334eb55fafbd745b13a`. Factory and SDK worktrees were clean
after commit; SDK stayed cb0505c6. Seven application/fixture source files changed:
Fourcans protocol, common Tripwire helpers, Reactor turn/ACK decoding and native
fixture, Rechain record-header decoding, Takt coordination decoding, and the
callback probe's owned raw-input fixture.

All actual owned-byte `with_source(&SliceSource::new(...))` calls in RRT now use
`with_slice(...)`. Source-backed IC and spy/custom-source paths still use
`with_source`. The ordinary public IC lazy entry is unchanged. No message schema,
integer width, saved bytes, effect identity, admission rule, graph, memory version,
retry or physical/logical accounting changed.

Common's B source did not contain the anticipated nested helper, so this change
adds the small `nested<T: Decode, const MAX: usize>` field helper requested by
root: borrow `view.as_slice()` when explicitly present, otherwise perform the
same selected-field `bytes(view)` copy before decoding. Two focused common tests
check the original input pointer on the explicit slice route, and the exact
prefix/suffix/selected-payload custom-source reads plus copy-error propagation.

Nested Action commands use this helper. Known slice-backed dispatch result/error
messages and scheduled block-list parsing also borrow their selected fields
instead of allocating temporary encoded buffers. Required owned Nat, text,
retry-payload and retained carriers are still constructed. ObserveAdmission's
owned and custom-source entries share the same ordered validator; no Nat is
narrowed and the existing error-before-u64-domain-panic behavior remains.

At root's explicit request the ACK result vector now uses
`Vec::with_capacity(data.len() / 9)` after the divisibility check. The compiled
prefix field bound is 27 bytes, so this reserves the known zero-to-three item
count and preserves iteration/validation order.

Pinned rustfmt and `git diff --check` passed. The ACK/owned-byte tests and exact
canonical B artifact/full Heavy16 qualification belong to root's next build
lease. Suggested native package coverage: common, Reactor, Rechain, Takt and
rrt-fourcans-canister, enabling each relevant package's Tripwire feature. Existing
protocol tests cover all dispatch error tags, arbitrary-width Nat values,
observer validation ordering, exact prepared Action bytes and block-header
hash bytes. No performance result is asserted here.
