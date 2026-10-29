# Explicit Tripwire byte reuse — 2026-10-29

This continues the [first Heavy16 port](../2026-10-29-tripwire-heavy16/README.md),
whose complete instruction cost regressed 7.34%. The original run stays frozen.
The SDK keeps explicit reads: the application retains accepted bytes once and
passes slices rather than adding a source cache.

## Changes under qualification

SDK `58fe22f45e3189ea374ddfc012c5b5a9fd701965` adds a bounded nested source,
one-allocation immutable Nyxus payload construction and UTF-8 owner adoption.
The RRT candidate copies each admitted peer body directly into its final shared
allocation, sizes outgoing data once, avoids temporary Nat owners for Observe,
and borrows the Command already present in its prepared identity when recording
an Action. Native tests check byte identity, bounds, initialization and cleanup.

Generated schemas also use two scalar constant stores. A tiny pinned wasm64
code-generation probe confirms that its static path has no schema data load;
its dynamic control retains the old vector load. The static probe still copies
its returned array through the stack. This proves emitted instructions for this
probe, not a complete-call page saving. See [the disassembly](schema-probe/probe.objdump.txt).
The probe manifest retains its original relative experiment path and is evidence,
not a standalone build fixture.

## Profile findings

[Bounded findings](profiling/bounded-findings.md) separate actual API copies,
Wasm computation and heap fees. A 16-frame receiver made 52 argument copies;
an ACK made only one 42-byte copy. Repeated IC copies cannot explain the ACK's
page-dominated cost. The initial ingress reply's extra read-only region was
opened by a schema constant; the ACK's was opened by a Source vtable, but other
later accesses also used that region. Removing one first opener does not prove
a fee disappears. No broad Source dispatch rewrite was adopted.

[SDK review](profiling/sdk-api-review.md) records the direct-initialization and
lifetime proof. Focused native tests, full Tripwire tests/doctests and generated
byte-equivalence tests passed; logs are retained here. The complete optimized
Heavy16 is not yet qualified. Runtime totals will be recorded only after audit.

[Raw trace references](local-raw-traces.json) list local paths and hashes.
These reductions and receipts are not a standalone raw-trace archive; truncated
profile stacks and origin maps remain explicitly qualified in the findings.
