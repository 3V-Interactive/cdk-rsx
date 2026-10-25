# Cached workflow driver Wake candidate

Candidate base: main `6c61f9279b63852d4c17dc1d81642e1813a2ced6` in the separate
`experiment/cached-base-wake` worktree. Only RRT and HRRT `driver.rs` and this
note change. No queue, payload, protocol, persisted memory, scheduler policy,
callback permit, timeout or retry representation changes.

Both drivers previously allocated a new Rc base Wake before each ordinary
Host::step, including Progress/Idle paths that did not use it. The closure captures
only the bound Weak<Driver>; Target carries operation/attempt/address identity.
A private OnceCell now lazily constructs that same closure on first use and
returns Rc clones thereafter. Existing startup binds the Weak before first use;
RRT recovery still receives it before registration. The per-request closures
capturing key/attempt stay unchanged. Cache access ends before Host/callback
invocation. The closure owns Weak rather than Rc, so it cannot keep its driver
alive. The cache is process-local runtime machinery, not persisted state.

Focused pinned-compiler native checks pass for both crates (three driver tests
each). Coverage retains the original due-visit FIFO/dedup test and adds callback
reuse across ordinary steps/recovery, exact Target routing, synchronous Host wake
publication and harmless outstanding callbacks after driver destruction. Shared
metadata resolves with --locked --offline for the full HRRT, RRT and SDK
workspaces. Cargo content and checksum freshness were enabled, with one owner
of the external reactor-native-target. No broad SDK suite was run.

This is native/source evidence only. No canister build, IC run, allocation-count
claim or instruction-saving claim is made. A later selected comparison must use
fresh ordinary and unchanged complete-entry-observer heavy8 runs against the
qualified Wire controls (`5938b760` RRT and `230e996d` HRRT), preserving every
work/budget/certification/empty-tail check. Initialization, the first cached
allocation and changed heap placement remain part of the actual artifact;
normal ownership/free costs must not be subtracted. Temporary Work queue and
allocator experiments remain separate.
