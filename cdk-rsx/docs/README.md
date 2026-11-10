# Documentation

These guides describe the implemented system. Start here instead of searching
historical source snapshots for an example.

| Task | Read |
| --- | --- |
| Build or deploy an app | [Building](building.md) |
| Structure private module memories | [Conventions](convention.md) |
| Choose persistent heap or stable memory | [Engines](engines.md) |
| Use experimental fixed-width stable collections | [Minima](minima.md) |
| Change a memory version safely | [Upgrades](upgrades.md) |
| Qualify an implementation or compiler change | [Persistence compatibility](compatibility.md) |
| Choose or implement a collection | [Collections](collections.md) |
| Maintain typed tables, indexes and foreign keys | [Ashroot authoring](ashroot/authoring.md), [conventions](ashroot/convention.md), [engines](ashroot/engines.md) |
| Store or query exact relationships | [Graphs](graphs.md), [collection choices and costs](collections.md#graphs) |
| Compose durable delivery, history and workflows | [Orchestration](orchestration.md), [Takt authoring](takt-authoring.md) |
| Define public and peer messages | [Wire](wire.md) |
| Reject or process large requests with selective reads | [Tripwire](tripwire.md) |
| Understand the persistence machinery | [Kernel whitepaper](kernel.md) |
| Understand runtime allocation and KEEP | [Runtime memory](runtime-memory.md) |
| Run correctness checks | [Testing](testing.md) |
| Measure or attribute execution costs | [Benchmarks](benchmarks.md), [profiling](profiling.md) |
| Understand and optimize call entry and heap-page charges | [Call path](initpath.md) |
| Find incomplete or experimental features | [Status](status.md) |
| Understand package responsibilities | [Crate map](crates.md) |

The [conventions](convention.md) contain inline application examples. The
[workspace index](../ver1/README.md) links to SDK packages and tools; each crate
keeps its own implementation and local tests.

## Keeping documentation useful

- Each topic has one canonical guide. Link to it instead of copying its rules.
- Guides describe behavior and limits, not the latest benchmark totals, build
  durations, test counts or artifact hashes. Those belong in dated evidence.
- Keep experiment output separate from living guides. Record the source revision,
  artifact identity, method, omitted guarantees and outcome, including failures
  and rejected ideas. Distinguish proposals from implementation and do not
  relabel measurements from an older engine as current results.
- Keep crate READMEs for package-specific API/provenance and workspace READMEs
  for source navigation. Source snapshots remain historical evidence.
- Keep links within this checkout when referring to SDK documentation, tools or
  source. Update links when moving files and run `python3 tools/check-docs.py`
  from the repository root after documentation changes.
