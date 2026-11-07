# Hylix coalescing through the real descriptor cache

Lane E begins from factory `c649e2843` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This note describes an
authored qualification target until results are recorded below.

The earlier coalescing proof checks complete release/list/retirement methods
over seven direct descriptor rows. This caller instead compiles those actual
methods together with the actual 16-slot `Arena::slab`, `save_slab`,
`flush_slab` and `publish_slabs`. It reuses the existing histories proof's
owning 8KiB initialized image and supplied writable I/O seam unchanged.
The complete production Arena/Slab/Allocator/Block declarations, descriptor
codec and ordinary native64 pointer, memory, overflow and unwind checks remain.

The admitted graph has a live 512-byte guard at 6144, a free left extent at
6656 and the final released extent at 7168. Protected descriptor keys 4096
and 5120 collide in the actual slot function; the live guard's key 4160
occupies another slot. The current descriptor island is 5120..5632, its
next unused cursor is 5184, and the first island starts at 4096. Unobserved
earlier islands/descriptors and allocation histories are not reconstructed.
The caller starts from this supplied coherent graph and dirty overlay:
the canonical left descriptor is dirty while its backing bytes retain an
older counter. Counts and IDs grant no new physical allocation authority.

The complete release must write back that dirty victim, read the colliding
left descriptor without displacing the pending canonical descriptor, retire
the free extent, retreat the tail, repair the live predecessor and retire the
released descriptor. Actual publication must leave the exact canonical
retired graph and empty dirty bitmap. The checks cover the exact five-write
trace, descriptor-free suffix, tail/free-head/mask/cursor, stale released
token refusal and live exterior token admission. Counters range over the
four cases `(7 or COUNTER_MAX, 11 or COUNTER_MAX)`; the earlier direct-row
proof supplies broader 24-bit arithmetic coverage, not an implicit lifting
of this physical cache caller.

One arbitrary initialized byte at any of the image's 8192 positions checks
the exact final descriptor bytes or exterior frame, including the live
payload. A separate owning allocation checks foreign identity and bytes.
These are actual safe Rust owners in the native64 verifier model. Initial
provider ownership, valid image layout and coherent supplied metadata remain
premises; this is not a proof of production WorkingSet, arbitrary graphs or
allocation histories, raw-pointer provenance, Wasm/IC execution, full
deallocate/header-cache invalidation or rollback. The SDK is unchanged.

The runner inventories every authored assertion/cover before execution and
pins complete selected implementation and lower-image fragments. A semantic
negative claims the older backing counter survives collision. A resealed
canonical-source control removes actual collision writeback and must be
refused. A native complement executes the same selected full methods at all
8192 byte positions and four counter cases (32768 scenarios); the existing
six complete-SDK histories/coalescing/reopen/failure cases run separately.
No capped caller contributes a theorem and no budget is increased.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/hylix_cache_coalescing.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_hylix_cache_coalescing
python3 -B verification/tools/hylix_cache_coalescing.py audit --output /original/run --seal-sha256 ORIGINAL_SHA256
```

Generated output stays under ignored `verification/tmp/`. Original producer
artifacts and seals remain available for independent integration review.
