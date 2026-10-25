# IC limits belong at the runtime boundary

Research on 2026-10-18 for the RRT port found two independent SDK restrictions:
the RSX default 128 KiB argument/reply cap and a 1M Candid decoding quota. Either
rejects ordinary valid larger messages; Reactor permits batches near 1.9 MB.
Replacing the byte cap with a universal 2 MiB limit would still be incorrect.

| Context | IC limit |
|---|---:|
| Ordinary application-subnet ingress | 2 MiB for the ingress message; Candid arguments share the envelope budget |
| Same-subnet inter-canister request | 10 MiB |
| Cross-subnet inter-canister request | 2 MiB |
| Replicated execution response | 2 MiB |
| Ordinary non-replicated query response | 3 MiB |

The [official resource limits](https://docs.internetcomputer.org/references/resource-limits/)
list these distinctions, including the separate 3.5 MiB NNS ingress limit. This
is not a promise that an argument blob of exactly the tabulated size fits:
inter-canister request accounting includes the method name, and public ingress
accounting includes its envelope. The public HTTP request body has a separate
5 MiB configured cap. Do not use the update-ingress limit as a query argument
limit. Composite-query callback reply contexts also have their own replica
checks; the SDK should not attempt to reconstruct these dynamic distinctions.

The audit checked both local IC revision
`60344996b38c27481445fb45b8f4372cb2673768` and the measured PocketIC 16 revision
`fc21803c3c3a8dd452b3b58b959751c41fecb89c`:

- `rs/types/types/src/messages.rs` defines the base 2 MiB inter-canister payload.
- [system_api.rs](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api.rs)
  defines `MULTIPLIER_MAX_SIZE_LOCAL_SUBNET = 5` and the 3 MiB query reply size.
  `ApiType` constructors select reply limits; `ic0_msg_reply_data_append` enforces
  the active context. The multiplier is passed when constructing outgoing calls.
- [request_in_prep.rs](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasmtime_embedder/system_api/request_in_prep.rs)
  accounts for method name plus argument bytes and distinguishes local capacity.
- `rs/limits/src/lib.rs` defines application and NNS ingress sizes. The public
  call handler checks `msg.count_bytes()` against registry ingress settings.
- [http_handler.rs](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/http_handler.rs)
  sets the default HTTP body limit to 5 MiB; this is a transport envelope bound.

The cached upstream `ic-cdk-0.20.3` source confirms the desired default boundary:
`src/api.rs::msg_arg_data` allocates the length returned by the IC, and
`msg_reply` directly appends/replies without an extra byte cap.
`ic-cdk-macros-0.20.3/src/export.rs` constructs `DecoderConfig::new()` and sets
only `skipping_quota(10000)` before decoding endpoint arguments. Candid 0.10.38's
`DecoderConfig::new` has no decoding-work, type-table or header-length quota by
default. Source copies are in the local Cargo registry; no upstream code was
modified during this audit.

The selected SDK change is to restore that upstream default behavior, keeping
RSX's codec allocator and ordinary Candid parsing. Remove the unshipped envelope
override attributes instead of retaining a second new API. An application can
still choose tighter admission, typed collection bounds or a custom decoder for
its own contract. Reactor's portable 1.9 MB batch setting remains a protocol
policy, not a global SDK restriction. Actual runtime tests should cover a large
ingress, a same-subnet request above 2 MiB, a query reply above 2 MiB, and the IC's
rejection of an oversized replicated reply.

## Replica qualification

The `tests/reactor-ic` fixture now exercises ordinary RSX wrappers on the pinned
PocketIC 16 server. `qualification/reactor-ic.json` records exact Wasm/runner/server
hashes and the replica's actual rejection messages:

| Case | Observed result |
|---|---|
| Cross-subnet request and reply, 1,900,000-byte blob | Passed |
| Same-subnet request, 3,000,000-byte blob, small reply | Passed |
| Ordinary query reply, 2,900,000-byte blob | Passed |
| Cross-subnet request of 2,100,023 encoded bytes | Replica rejected at 2,097,152 bytes |
| Replicated reply of 2,100,013 encoded bytes | Replica rejected at 2,097,152 bytes |
| Oversized ordinary query reply | Replica rejected at 3,145,728 bytes |
| Generated Reactor wrapper with a 1,899,000-byte body | Passed |
| Reactor batch of 1,024 small frames | Passed |

Large inter-canister requests are constructed inside a small public ingress;
this intentionally tests the outgoing/receiving context without accidentally
measuring the public ingress envelope limit. These checks establish removal of
the SDK's smaller restrictions and preservation of replica enforcement. They
do not assert that a payload exactly equal to a nominal IC limit fits after
Candid/method/envelope overhead.
