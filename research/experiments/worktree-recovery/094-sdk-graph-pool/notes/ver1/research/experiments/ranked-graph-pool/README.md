# Ranked-source private graph pool: native prototype

This isolated fresh-format-12 candidate is based on selected runtime `8b239b71`.
It changes only Store's descriptor, graph and private-pool implementation. It
contains no writer/e210, compact-value or widened-body changes. It is not selected
and has no actual IC or broad SDK performance qualification.

A ranked source promotes at its ninth **distinct** target. Its captured eight-
target tree has at most fifteen old nodes; copying/publishing/freeing does not
change target custody. Private 64-byte slots replace per-node ordinary blocks.
Unranked and smaller graphs retain ordinary generational nodes. Current admitted
source/root reachability grants private-node authority; matching a pool class
does not. Mode/tag/child boundaries remain checked, and no saved path crosses
promotion, unlink/reuse or an application callback. Reclamation drains graph nodes
before backings, including retired sources. Public pool APIs remain active-only.
The descriptor remains 240 persisted bytes; decoded descriptor-cache groups
remain 2,304 bytes with an eight-byte outer cache.

The focused gate passes 108 Store library tests plus all 11 graph-scaling tests.
Eight new graph tests cover promotion/alias counts, stable and retained placement,
130-target retired slab collapse with budget one/reopen, payload-class sharing,
repeated grow/shrink/reuse, late-trap rollback, pending detach/reattach, corrupt
links/kinds/modes and stale/foreign-owner sources. Cargo compilation took 32.12s;
the two test groups ran in 0.15s. A filtered earlier attempt ran no graph-scaling
tests; the unfiltered gate above closes that gap.

Fifty fresh native processes produce 1,200 rows with the same workflow outputs,
branch order, commands and zero runtime tails. Full explicit cleanup asserts zero
retired resources and live resources equal initialization. Five rotating matched
pairs reuse qualified `8b` control binaries by hash and verify unchanged runtime
sources outside the three intended files. These are host measurements, not IC
instructions or simulated-time throughput.

| Workload | Median total host-time change |
|---|---:|
| Serial singleton | −4.16% |
| Serial 128 executions | −15.27% |
| Four-branch, 64 executions | −3.68% |
| One fork, twelve branches, one execution | −5.04% |
| One fork, twelve branches, 128 executions | −7.96% |

The first implementation's singleton median was **+2.06%**; its full raw table is
preserved. The second removes only checks already proved at root and child
boundaries. Native timing does not isolate those checks from host noise.

The twelve-branch geometry has material tradeoffs. At 128 executions, active
bytes fall 6,150,144→5,663,232 and active blocks 7,731→3,774. After logical
completion but before full drain, bytes rise 2,637,824→2,838,784, active resources
833→849, and retired resources 1,033→1,208. The same 8-unit Actor prepass runs
before every command. Ordinary graph blocks are freed inside an edge turn;
promoted classes leave a control and warm slab for subsequent allocation turns.
Residual explicit cleanup rises 3,576→4,088 units (+512), then fully drains. The
one-execution case similarly needs 20→24 units, while its final allocation is
identical. The first runner assertion on intermediate retirement counts failed
(7→8); that attempt and every count are retained, and domain/final-drain checks
remain strict. No extra cleanup or warmup was inserted into measured work.

Promotion is one-way. An emptied long-lived source retains its class control and
at most one warm empty slab: **4,352 bytes** for an otherwise unused graph class.
The large concurrent fixture's final bytes are 725,504→729,856; the singleton fork
fully destroys its promoted transient sources and returns to exactly 49,920 bytes.
Memory/backlog changes are part of the cost, not evidence of equal geometry.

The independent source review finds no blocker at the three frozen hashes. The
[receipt](receipt.json) and compact archive pin source, commands, raw rows,
controls, failures and review. Controls and reusable binaries remain outside
worktrees. The next authorized trial composes only this Store delta onto the
final compact/body runtime, repeats focused graph and early SDK gates, and uses
that runtime's canonical IC control; old-cost native gains are not projected onto
it.
