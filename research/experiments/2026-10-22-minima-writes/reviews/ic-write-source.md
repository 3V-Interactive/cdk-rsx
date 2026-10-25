# IC stable writes: source review for this round

The pinned source identities are in `ic-source-pins.json`. This is a current
source check, separate from actual server lineage and measured ledgers.

`system_api_complexity.rs::overhead_native::STABLE64_WRITE` is 20 instructions.
The Stable64Write replacement (`system_api_replacements.rs`, lines 1067–1197)
charges length + fixed overhead, counts clean/accessed logical stable destination pages,
sets their read/write bytemap bits, and performs a heap-to-stable memory.copy.
Previously accessed/dirty bookkeeping is reused within an execution: a second
write is not automatically another full page-admission fee. Each call still
pays replacement/API work and byte-copy cost; source heap accesses also matter.
Actual native stable/heap fees require the pinned server trace, not a deduction
from software write-call counts alone. Every fresh execution starts fresh page
tracking; a sequence of 32 calls is not one warm page epoch.

Joining exactly adjacent dirty spans saves calls without copying gaps. Widening
a dirty span can cost more copy bytes or acquire another region. Reading whole
4 KiB nodes may preserve first-read eligibility better than separate header and
payload reads, but does not make writes free. Mutable grouped work must stage
the proposed result or otherwise prove safe preflight; no local rollback journal.

In particular, changing reused-block zeroing from sixteen 4 KiB writes to one
64 KiB write saves only 15 fixed overheads plus wrapper work at equal byte count.
A wider zero buffer can add a heap source region; actual IC selection is required.
Fresh/reused bytes and canonical padding remain initialized according to contract.

Follow-through of configuration is essential: while standalone embedder Config
defaults page_overhead to0, Hypervisor::new overwrites it from SchedulerConfig,
whose local defaults are5000. The qualified saved trace runtime configurations
also record5000 with4096-byte OS pages and65536-byte Wasm pages, explaining
observed80000 access/dirty-region charges. The standalone zero default must not
be mistaken for the effective replica configuration. Peer-review source pins
record the scheduler/hypervisor chain separately from server-build lineage.
