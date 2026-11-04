# Initialization proof workstream

Source: factory `9d6587bf886e6223ada0abcfae68b2a9546f9336`, SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. Production source stays unchanged.

The provider interface in `proofs/page-pool/creusot/provider.rs` gives the
initializer and validator one shared physical-observation boundary. A private,
non-Copy `PhysicalState` holds a unique mutable borrow of the existing actual
`Perm<*const [u64]>` plus a private page count. Its read-only logical views do not
provide a constructor or a page-count setter. The two permission accessors are
checked ghost code. The trusted, erasure-mapped page observer states only that
`Backing::pages()` returns this resource's count; it assumes no header agreement,
format, ownership map, partition or summaries. The pool key is now defined from
the opaque backing identity, so constructing a pool preserves physical binding
without a whole-constructor axiom.

Resource provisioning and the physical observer implementation remain a provider
proof obligation. The interface is conditional on a correct initial resource;
it is not a proof that every unsafe `Backing` implementation supplies one. The
planned growth/zeroing extension assumes a pinned control page, which excludes
relocating native byte-image backings unless they receive a separate permission
transport proof. Physical page counts are separate mutable ghost state, rather
than a pure function of the backing's Rust value: zero-sized backing handles can
grow while retaining their structural identity.

Validation so far: strict source-erasure translation passed. A full solver run
closed 54 files / 175 goals / 560 prover leaves, including all 52 existing files
and both new accessors. The initial report guard rejected the two newly added
files until their exact names were registered; it found no open proof goal.
The page observer is explicitly trusted; it contributes no proved goal. Both
negative controls passed: changed production erasure was rejected, and the false
owner-update postcondition left exactly its designated subgoal open. All 67
verification-tool tests passed; documentation links and research indexes passed.

The complete production initializer is not yet proved. In particular, this note
does not establish successful formatting, growth correctness or error framing.
An initializer error may follow provider growth; no unconditional unchanged-state
claim is intended.
