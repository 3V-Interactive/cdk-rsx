# Compilation charging and raw install-cycle variation

The pinned replica can charge different compilation work independently of an
identical migration prefix. Its [install dispatcher](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution_environment.rs#L4228)
selects full or reduced handling from the expected-compiled-Wasm set; the reduced
branch divides compilation cost by 100. The [hypervisor](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/hypervisor.rs#L290)
returns that adjusted cost. [Upgrade](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/upgrade.rs#L307)
passes it to [compilation charging](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/execution/install_code.rs#L202),
which reduces the message instruction allowance used by the final refund.
A [checkpoint](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/scheduler.rs#L1114)
clears the expected set. Thus previously installing a module does not prove its
next charged installation follows the reduced branch.

This is a source-backed possible explanation for charged-cycle outliers when
bind-prefix samples repeat. The raw PocketIC receipts do not expose the relevant
cache/checkpoint state for each measured install, so individual outliers are not
attributed conclusively. No compilation cost is subtracted or converted into
measured instructions. All raw per-trial cycle charges remain in the Hash lane.
Its selected ordinary-target run has 120 lower bind prefixes, but complete
charges are 110 lower / 10 higher, including a +125.451% sample. Those facts
must not become a claim that every complete upgrade costs fewer cycles.

[Source hashes and reviewed lines](evidence/ic-compilation-charge-review.json)
pin this review to release fc21803c and the measured PocketIC16 binary. The
[IC constraints](ic-constraints.md) separately identify the execution-rate flags
and per-execution hard-budget boundaries.


The separate [first-V2 control](../hash/evidence/cold-ordinary/ic.json.gz) uses twelve
fresh process/server instances, no earlier V2 install or pre-upgrade restore:
both variants, three trials, retained Set10k and fixed100k. The
[independent audit](evidence/hash-cold-independent-audit.json) checks every
individual receipt digest. All three samples repeat exactly: Set charges
6,908,495,471 → 6,855,837,676 (−0.7622%); fixed charges
9,484,248,071 → 8,430,803,446 (−11.1073%). Prefixes also decrease, sixty reads
are equal and 102 available memory states match. The Set candidate charge equals
the candidate in the earlier +125.451% pair, while its fresh baseline charge is
higher than that pair's baseline. This controlled observation strengthens the
cache-state interpretation. It does not remove or reclassify the original ten
higher charged-cycle samples.
