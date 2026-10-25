# PocketIC host parallelism, pinned release 16

No exposed independent execution-pool setting can make the existing `Tick`
subnet loop parallel while preserving its virtual schedule. This is source
inspection of replica `fc21803c`, corresponding to our pinned PocketIC binary;
no server modification, build or workload was performed. The
[receipt](qualification/pocketic-host-parallelism-2026-10-19/receipt.json)
records exact source URLs and hashes.

The [server entry](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/pocket_ic_server/src/main.rs#L174)
explicitly creates sixteen Tokio workers and sixteen blocking workers. Its CLI
has no pool-size option. Raising an environment default cannot replace those
explicit sizes or parallelize a synchronous loop. Query submission concurrency
does not imply concurrent subnet rounds.

In [Tick::compute](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/pocket_ic_server/src/pocket_ic.rs#L4336),
subnets execute sequentially. Within a subnet, the
[scheduler pool](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/scheduler.rs#L174)
has exactly `scheduler_cores` workers. Those same cores partition canisters and
affect per-round instruction limits; increasing them changes the simulated IC
schedule. It is therefore unsuitable for our matched comparison.

There is also a visibility constraint: each state-machine round refills XNet
from current certified peer streams before building its payload. Concurrent
subnet rounds would require an explicit deterministic visibility barrier and
ordering proof. A larger pool alone supplies neither. This is an inference
from the [state-machine source](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/state_machine_tests/src/lib.rs),
not a measured claim that every tick would change.

Compilation, queries and page copying have distinct host pools, but the exposed
instance/subnet configuration does not offer a separate physical update pool.
OS scheduling changes may relieve physical contention; they cannot remove the
serial subnet dependency. Independent unchanged PocketIC instances may overlap
for iteration, with host wall times reported separately. The observed Chat
`pic.tick` wall share remains a host profiling fact, not proof of a safe knob
or a forecast of speedup.
