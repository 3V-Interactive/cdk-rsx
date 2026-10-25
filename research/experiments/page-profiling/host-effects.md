# Host buffer effects for page attribution

The instrumenter must count buffers actually read or written by a normally
returning host call. A requested output range is not automatically a write.
These findings use the benchmark's exact IC source `fc21803c`; they are source
review, not additional actual-IC calibration.

| API | Heap effect on normal return; arguments numbered from zero |
| --- | --- |
| `cost_sign_with_ecdsa`, `cost_sign_with_schnorr`, `cost_vetkd_derive_key` | Read key bytes at arguments 0/1. Write 16 bytes at argument 3 **only when the returned status is zero**. Unknown algorithm or key returns a nonzero status without writing the output. |
| `env_var_name_copy` | Write destination argument 1, length argument 3. |
| `env_var_value_copy` | Read name arguments 0/1; write destination argument 2, length argument 4. |
| `msg_caller_info_data_copy`, `msg_caller_info_signer_copy` | Write destination argument 0, length argument 2. An absent source with a nonzero requested length fails instead of returning a partial copy. |
| `msg_cycles_accept128`, `cycles_burn128`, `cost_call`, `cost_http_request` | Write 16 bytes at argument 2 on normal return; the preceding numbers are not heap pointers. |
| `cost_http_request_v2` | Read encoded parameters at arguments 0/1 and write 16 bytes at argument 2. |

The [linker signatures](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/linker.rs#L615)
and [status-returning implementations](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L4496)
support these positions and conditions. Invalid environment indexes, missing
variables and invalid copy bounds trap; post-return recording therefore excludes
those failed attempts, consistently with the profiler's committed-entry scope.

`debug_print` needs a separate policy. The
[log path](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs#L1894)
validates the requested range but copies only the prefix retained by the log;
the optional debug emitter reads at most 32 KiB. Invalid ranges can return
normally with an error message. Counting its entire requested range would invent
accesses. Either implement the pinned conditional behavior or mark coverage
incomplete when it is invoked. `trap` never returns successfully, so its attempted
reads cannot survive in these in-canister committed counters.

Reject unknown host imports and unsupported memory operators explicitly. Keep
zero-length ranges empty, preserve original call results, and test rejected
status paths as well as successful output writes. Host buffer coverage does not
turn logical stable touches into a stable tracking-fee oracle.
