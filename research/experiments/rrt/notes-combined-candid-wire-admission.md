# Combined Candid, Wire and coordinated admission

Historical integration notes for `5c5ca0b7`. The
[selected runtime](combined-runtime-selection-2026-10-19.md) removes the RRT
coordinated-admission experiment after the combined performance comparison, while
keeping HRRT's version. The original freeze and failures remain recorded below.

This isolated integration starts at main `2851edfc`, including selected optimized
Candid `6b8b0723`. It combines direct bounded Wire `1d7e3a02`, borrowed HRRT
receive `a5f1de0c`, leased-target host builder `c7f1cdf1`, and coordinated admission
`1703534d`. It does not include region, inline-priority or compact-exchange work.
No individual experiment's performance gain qualifies this composition.

The implementation cherry-picks have one conflict, in the whitepaper's codec
paragraph. Resolution retains the optimized public Candid design and describes
the local Wire fork. All Candid, derive and management-type implementation files
remain byte-identical to the selected main. Runtime changes otherwise match the
reviewed component sources. The corrected borrowed-receive allocation attribution
comes from `0c8cf3bf`'s notes file; its report is already on main.

Full locked offline metadata is checked for native and wasm64 before the freeze.
Seven standalone lockfiles required updates: populated app scenarios, SDK app
runner, Candid app fixture, Wire SDK fixture, ValueSlot positive/ABI fixtures and
partial-join fixture. These resolve the local Wire fork; the older ABI and Wire
fixtures additionally resolve the selected local Candid runtime/derive. Existing
registry dependency versions remain pinned. Initial locked failures are retained
in the external integration output directory.

Focused native qualification covers the common bounded Wire decoder, borrowed
receive and both Reactor/Takt implementations, including coordinated FIFO,
capacity, exact request/address publication, synchronous errors and startup cleanup.
Other owners qualify actual heavy16 and the selected SDK/lifecycle paths from the
same frozen source. Their outputs belong outside this sparse checkout at
`rrt/tmp/perf-round8/combined-candid-wire-admission/`.

No fallback decoder, old queued-byte conversion, migration or new persisted
schema is introduced. Borrowed fields never cross receive/user callbacks/await;
current Access and dynamic authority remain required after callbacks. The
registered send-error mapper, older coordinated FIFO, logical capacity and
Reactor physical permits keep their existing semantics.
