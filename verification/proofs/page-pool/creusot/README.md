# Creusot page-control proofs

The [current scope](../../../docs/page-authority.md) covers 25 actual Pool
methods with metadata byte resources and an actual fixed native owning client. It defines the exact guarantees,
physical/target assumptions, partial-correctness limits and remaining work.
The [parallel report](../../../../research/verification/qualifications/batches1-5.md) records source identities,
component qualification, integration and cleanup.

From the factory root, use the separately pinned verification tools:

```sh
python3 verification/tools/resource_admission.py all
python3 verification/tools/creusot.py controls
python3 verification/tools/provider_zero.py all
python3 -B tests/verification/run.py discover -p 'test_*.py'
```

Follow the shared [tool provisioning boundary](../../../README.md#organization).
The integration owner provisions immutable installations; component checkouts
reuse them read-only and own their mutable caches. The Kani runner provides no
setup command. For verifier options use `kani.py tool-help`; the raw Kani
launcher can install default tools even for help commands. Production compiler
selection stays separate.

`resource_admission.py all` proves the complete registered scope, then checks
all seven resource controls. `creusot.py controls` requires four erased-body
rejections, the false owner-chunk postcondition failure and all six registered
model controls, including dirty handoff and the clean-to-byte bound.
The separate `creusot.py run` entry point combines the complete positive with
those eleven common controls. Resource and zero-body controls belong to their
respective runners above.
`provider_zero.py all` separately checks the selected concrete zero body and
both of its controls.
Each consumer first refreshes every comparison/numeric producer and designated
Kani counterexample; stale or incomplete reports do not qualify a consumer.
`run --translate-only` checks compilation/erasure without claiming a proof.

For a focused proof use `creusot.py run --scope initializer`, `--scope handoff`
or `--scope claim`. These select the actual initializer namespace, claim/provider
handoff namespaces or exact claim function respectively. Their reports state
the selected scope and do not schedule the eleven common controls. The default
`all` scope proves every registered producer; focused success is not a whole-core
result.

## Source and trust checks

The runner stages the actual SDK page-pool source and only inserts proof
attributes needed for retaining original bodies. Removing them must recover the
original bytes. Verified shadows then pass `--erasure-check=error`; originals
carry no proof contracts and cannot serve as assumed algorithms.

The exact checked-method set, complete report paths, imported proof trees,
trusted leaf inventory, raw primitive bodies and external stdlib declaration
are audited. The ordinary shared numeric oracles are erasure targets only;
proof calls, imports, aliases and function pointers to them are rejected.
Independent per-page cardinality connects the packed counting loop to its API,
rather than trusting a replacement counting routine.
Every translated Coma file is inventoried. The twenty original-derived files
and their twenty-five goals stay explicitly unproved, with the finite reviewed
helper boundary preventing their use by current checked clients. Their
classification does not count them as verified traits.

The [claim component](../../../docs/workstreams/claim.md) names existing Option
results with immutable aliases so checked arithmetic lemmas can consume them.
Strict comparison still preserves calls, closure captures, order and mutations.
The [toolchain qualification](../../../docs/creusot-toolchain.md) describes the
reviewed frontend changes and their positive/negative fixtures.

## Resource and admission

A nonduplicable metadata byte permission and independent physical count represent
a single backing resource. Both base and count bind it to the actual receiver.
A checked fixed native constructor splits real root/control/payload loans, keeps
a shared root loan live and rejoins the final owner; see the [resource note](../../../docs/workstreams/resources.md).
Pinned control operations require at least one already-exposed control page;
a capacity buffer at count zero is insufficient. Initial provisioning,
relocating Vec transport, live application-payload transport and Wasm execution remain open.
Claim exports exact zero events and immediate Store initialization under its
physical zero/growth assumptions, then handout invalidates continuing clean facts.
Unsafe release still requires the caller to own the exact currently live run;
metadata equality alone is not a generation or liveness capability.

A successful initialization establishes the complete saved format. Validation
accepts iff arbitrary saved words satisfy it. Recovery composes validation,
lookup and release to reclaim only Runtime runs. Allocation composes free search,
checked alignment, growth, range zeroing and marking. The source implementations
of these algorithms are checked, not imported as trusted routines.

The standalone proof crate uses native x86-64 little-endian metadata byte
resources with unaligned little-endian decoding. Word-view padding below the
metadata window is virtual zero, not the real root contents.
Loop progress and whole-function termination are distinct claims; see the
[current scope](../../../docs/page-authority.md) before reusing a contract.

The earlier 101-file checkpoint used factory
`3055228a61f24a93713692ddbf7b514c91df0c51` and SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. Previous 52-file and 21-file
qualifications used `43a1b3cda55e833c600c4519877ffe476658a889` and
`a822cdcf8292a394c5fa70d50993652dbb68e0e0`. Historical identities stay in the
component reports; they are not fresh qualification of changed sources.

All output is fresh and ignored. After recording concise results, remove solver
reports, staged source and binaries; retain authored proofs, notes and reusable
tool installations/caches. No proof dependency enters production Wasm.
