# Indexed Hylix cache access candidate

21 October 2026. Isolated candidate based on `a093354ca8ef32d26437b8cd1b004410ad8fbfcb`.
This is a source and native behavior screen. No Wasm, actual IC lifecycle, latency
or full-workload performance result is claimed for this candidate.

The selected renamed control is artifact `96fb4fa8…`: complete Heavy16 records
513,930,901,471 instructions for 85 completed workflows, including 67,241,760,000
heap-fee instructions. Mean/P95/P99 latency is 32.4/41.4/45 seconds; calls are
2,570. Reported stable and heap bytes are 288,882,688 and 269,484,032. These are
the parent qualification's control measurements, not measurements of this branch.

The source hypothesis is repeated cache lookup and pin cost. Before this change,
a contained `Arena::write` reads its header through one hashed lookup and Rc
clone, then loads/clones the payload segment and hashes it again to mark dirty.
The candidate validates the header and full logical range through one indexed
load and retains that slot until the payload has been marked and copied. It
creates no temporary Rc pin on this path. These are source path counts, not
measured IC instruction savings. Copied reads also avoid temporary Rc clones;
callback reads keep their Rc pins. Eviction examines slot indexes directly and
dirty-list repair no longer hashes the moved entry's offset.

The offset map stores slot indexes. A separate bounded vector owns Rc segment
controls; each transient segment carries its physical offset. FIFO order and
dirty-list order remain unchanged. Dirty eviction removes the old identity before
refill. Failed refills keep an unindexed vacant slot that cannot be lent until
completely refilled. All-pinned nested reads still use scoped scratch, queries
discard without flushing, and provider teardown drops every cache container.
No new unsafe code, persisted representation, public Storage method, ownership
rule or frame-publication order is introduced. The slot vector and offset word
add transient metadata; their full IC page and allocation costs are unmeasured.

Generation, class, capacity, logical range and physical bounds remain checked.
Header validation precedes dirty registration, which covers only payload bytes.
Fusion is restricted to writable frames so valid writes in a read-only frame
retain the original trapping boundary. Crossing and inactive writes retain the
checked fallback. The normal provider-failure and IC rollback requirements remain.

Focused native proof exercises the existing Hylix arena, codecs, collections,
Store publication/recovery and Nyxus tests with `working-set-profile`. Added gates
cover rejected/empty contained writes changing no bytes, one contained payload
write taking one load and publishing eight bytes, read-only write trapping, and
an outer callback slice surviving cache-slot growth and FIFO rotation. Existing
tests cover all-pinned fallback, dirty-list swap repair with a pinned entry,
failed initial fill/refill, cache invalidation, clean retention and final cleanup.
Full SDK and RRts locked/offline metadata resolve before the freeze.

The final focused run passed **204 tests across 27 groups**, with zero failures
or ignored tests, including compile-fail doctests. Build time was 1.96 seconds;
the complete command took 10.538 seconds. The runtime/test source hashes stayed
unchanged during the run. The first screen passed 203 tests before adding the
slot-growth gate and the read-only-write regression. Both runs used the pinned
nightly compiler with content/checksum freshness and the exclusive native-A lock.

Commands, compiler/freshness receipts and raw logs are retained outside the sparse
worktree under `rrt/tmp/hylix-round1-20261021/cache-path/`. Final native counts and
the frozen source identity are reported to the coordinating agent. Acceptance
still requires the same populated-app and actual lifecycle gates, protected Nyxus,
and matched complete Heavy16 instructions, latency, memory and completed work.
