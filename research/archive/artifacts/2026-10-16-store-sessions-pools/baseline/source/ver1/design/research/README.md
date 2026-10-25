# Research supporting the persistence kernel

Research date: 15 October 2026. All source repositories were inspected read-only.
Only `/srv/shared/code/icrustmem/` contains work produced for this task.

These notes distinguish public platform contracts, observations of pinned source
revisions, proposed design consequences and experiments. An inspected upstream
revision is not evidence of the replica version or configuration deployed on a
particular subnet. No Rust persistence implementation or performance result is
claimed here.

- [IC execution, paging and metering](ic-execution.md): memory units, native
  stable-memory paths, local/upstream differences, rollback, queries and timers.
- [Motoko and mo:fast](motoko-and-fast.md): what their implementations do and
  which mechanisms can transfer to Rust or a generated runtime.
- [Collections and actual workloads](collections-and-workloads.md): storage
  layouts, ownership, allocation, API costs and library-specific requirements.
- [Toolchain and backend opportunities](toolchain.md): generation, compiler/Wasm
  integration and the retained-arena alternative.
- [Design review](design-review.md): material review findings, resolutions and
  remaining qualification gates.

The proposed solution is in [kernel.md](../kernel.md). The larger port inventory
is [needed.md](../needed.md). Research records evidence and alternatives; the
whitepaper identifies the current architectural direction without freezing every
implementation choice.

## Source baseline

| Source | Inspected revision |
| --- | --- |
| Takt | `b7d4291088472309775676a0e7ffaa1da9ce421d` |
| Reactor | `be86e32e6638a2eee7439dfd4a889b654ac651ee` |
| Rechain | `e3e0f24e2f01f6b0239591fc093d134037c5d9ff` |
| Motoko compiler/RTS | `9f6ebeedc547e389a0529b4c91442e46b88fcbe0` |
| Motoko plugins / mo:fast | `d635e59a6dcb23f0ca7a89ddc12b6ec93845e1b3` |
| Local stable-structures | `b5d1650463f477affb3d358e86b1113953fc9937`, package 0.7.2 |
| Local IC replica | `60344996b38c27481445fb45b8f4372cb2673768`, 31 March 2026 |
| Remotely inspected IC replica | `7975589f1cba0bd3a73a1cb5287a20aa9be0ac29`, 15 October 2026 |
| ic-memory evaluated API | `2c4a6871a805214628b35a634fba65e968e7e1ee`, 0.41.0 |
| mosup | Takt vendored 0.1.1 |

The actual Motoko compiler checkout is
`/srv/shared/code/motoko_experiments/motoko_sha`; the initially suggested path was
absent. The IC checkout is `/srv/shared/ic`. Its older implementation is valuable
for comparison but must not silently stand in for current upstream behavior.

## Evidence discipline

A source fact describes the cited revision. A design implication is our inference
from those facts. A benchmark hypothesis requires measurement. The preferred
backend, B+ tree layout, cache policy, node sizes, ownership helpers and compiler
integration remain candidates until their cost and usability are qualified.
Published formats, once chosen, require explicit compatibility or migration.
