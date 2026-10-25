# Store improvements after the stable baseline

Base: `00ce05b4`. **Integrated and qualified at `f294d1a5`.** See
[combined results](integrated.md) and the [compact receipt](integrated-receipt.json).
Candidates worked in separate sparse worktrees, then underwent
independent review and applicable native/actual-IC gates before integration.
Use at most five active agents, including the continuing IC researcher.

The user explicitly excludes a heap-independent stable root. Stable domain
records may keep the existing small retained Store directory, attachment and
record anchors. Do not spend this round removing that dependency.

| Lane | First candidate | Subsequent work |
| --- | --- | --- |
| Stable performance | Attribute reactor-turn record, codec and collection costs; simplify selected expensive paths | Matched Heavy16 and retained regression screen; current collection/business-state coverage |
| Memory authoring | Generate memory marker/key/contract boilerplate and complete rooted catalogs | Migrate examples and remove redundant manual declarations |
| Service authoring | Generate scoped binding/view/accessor plumbing and simplify lifecycle registration | Apply to examples and runtime services; keep roots declarative |
| Stable ownership and migration | Improve owning-versus-borrowed transfers and reclamation ergonomics without a generic ownership graph | Efficient transformation/builders and bounded temporary space; collection coverage |
| IC and upgrade review | Review metering, experiments and build-time safety throughout | Pending-work and compiler-upgrade constraints, feasible candidates and qualification requirements |

Retained control: `d24e6087…`, 105,190,233,309 complete instructions / 49 rounds.
Stable control: `3080b0ed…`, 2,211,971,170,483 / 349 rounds. Both complete the
same 19,200 workflows, 594,000 visits and 27,600 blocks. Exact source, raw traces,
settings and caveats are in the [baseline report](../2026-10-20-stable-runtime/rrts-heavy16.md).

Generate source-determined checks. Keep compiled safety coverage complete;
removing boilerplate must not remove representation or ownership guarantees.
No legacy APIs, runtime schema discovery, local undo journals, hidden durable
heap substitutes, weakened workload behavior or loosened benchmark settings.
Use whole-workload instructions and latency to select performance changes.

Each lane records its source, commands, results, limitations and review in this
directory. Keep screening evidence compact and reusable outputs outside worktrees.
Root coordinates shared manifests, build leases, integration and current docs.

Final Heavy16 totals are 105,261,812,195 instructions / 49 rounds retained and
1,132,909,046,630 / 179 stable. All selected code and applicable actual IC gates
pass together; stable retains a 48.78% instruction reduction from its first
baseline. Memory/service/root authoring, scoped stable owners, named-field
conversion and pinned local-work KEEP are integrated. The million-row named
conversion crosses two default upgrade slices without frontier growth.
Remaining performance hypotheses are in [stable-next.md](stable-next.md);
they are not implemented claims. Heap-independent stable roots remain excluded.
