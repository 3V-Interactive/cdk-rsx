# Bulk-memory metering for writer experiments

Pinned `fc218` charges `memory.fill` and `memory.copy` **100 plus runtime byte
length**. Wasm64 scalar and SIMD loads/stores cost **2 each**, with operand,
address and control instructions charged separately. First-access and dirty
tracking charges are additional. These are instruction costs, not cycles or
native time. The [exact source](https://raw.githubusercontent.com/dfinity/ic/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs)
and [hashed receipt](qualification/ic-bulk-memory-metering-2026-10-19/receipt.json)
are pinned to the measured runtime.

Consequently, fewer initialized bytes do not specify the saving. LLVM can emit
bulk fills/copies, scalar stores or vector stores with different costs; touched
tracking regions can also change. Inspect optimized Wasm and measure complete
calls. Every published value and padding byte must remain initialized.
