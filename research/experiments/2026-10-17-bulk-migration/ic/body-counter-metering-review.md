# Page costs inside the measured body counter

For the measured PocketIC16 release, deterministic memory-tracker page charges
can occur inside the before/after `performance_counter(0)` interval. They are
not merely a cycle adjustment after the Wasm method returns.

The pinned [tracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L331)
charges the first access and, when tracked, first dirtying of a whole 64 KiB
region, multiplying its sixteen OS pages by the configured page cost. Its fault
handler immediately invokes a subtraction callback. The
[embedder callback](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L615)
updates the live instruction-counter global. The
[performance-counter linker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L202)
reads that global, and the
[System API](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L2079)
computes consumed message/slice instructions from it. Thus faults between the
two counter reads affect their delta. The embedder's return path has no second
end-of-run dirty-page charge because this tracker already charged directly.

At the pinned application-subnet configuration's 5,000 instructions per OS page,
a new 64 KiB accessed region costs 80,000, with another 80,000 when first dirtied
in a tracking execution. Queries using dirty-ignore tracking charge access but
not a dirty transition. This is the measured release's model; the neighboring
newer IC checkout has different code and must not be substituted.

The same tracker/callback also covers native stable memory. The
[memory configuration](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder.rs#L393)
registers heap and stable memories, explicitly separating stable limit bytemaps
from page-fault charging. Consequently an 80k-shaped cost can arise from stable
regions too, as well as retained metadata, canister Rust heap and stack. Stable
placement alone does not identify which memory supplied the charge.

The stable API replacement additionally subtracts copy-size/fixed API costs
while executing the call. Its distinct accessed/dirty bytemap and globals enforce
4 KiB stable hard limits. A stable write also consumes accessed allowance.
Those limit counters are separate from the 64 KiB fault-cost regions and from
64 KiB Wasm growth units. None is a measurement of peak memory capacity.

[Exact source hashes and reviewed lines](evidence/ic-body-counter-metering-review.json)
pin the complete chain. The rule establishes that this cost mechanism is
visible to our metric. It does not prove that every observed 80k/160k residual
comes from the persistent ranges in a native trace, which omits canister
heap/stack and complete IC fault telemetry. No charge is normalized away.
