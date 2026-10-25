# Transient control placement source review

Read-only review of Store commit
`481735d39b9186dca9b94f319c40d140202912a3` passes. The Wasm handle remains one
shared `Rc<RefCell<Option<Box<dyn Storage>>>>`; its Rc backing now uses the
explicit Nyxus allocator. Construction still starts with `None`. Store clones
continue to share the exact Option and borrow state, so attachment through one
alias remains visible through earlier aliases. Read/write paths, exclusive
attachment, quiescence and RefCell rejection behavior are unchanged. Ordinary
Rc drop destroys the provider once at the last alias and deallocates the Rc
backing with the allocator that created it. The provider's inner Box still uses
its existing allocator.

Wasm initialize/reopen construct this handle only after Nyxus initialization or
guarded reopen and directory admission. Nyxus is a copied zero-sized authority;
moving, cloning or dropping that allocator value cannot invalidate live backing.
No new unsafe code, durable pointer, ownership authority, stored schema, runtime
configuration, compatibility adapter or hot-path allocation is introduced.

The native `Core` type, `Core::drop`, disposal context, destructor traversal and
poisoned-conversion behavior are unchanged. The new focused constructor test
uses the same allocator-specific helper as Wasm and checks native Nyxus-domain
membership, shared Option visibility, RefCell exclusions and exact final-alias
provider drop. Its companion test exercises native Store aliases, attached
provider context and nested-write rejection without changing native Core
ownership. These are source-reviewed test obligations; this review did not run
them or claim actual Wasm/KEEP qualification.

Nyxus placement does not make this pointer-bearing transient provider durable.
All aliases must still drop with their registered transient service roots before
KEEP. Runtime-run recovery does not reclaim Nyxus runs, so placement is not a
substitute for explicit service teardown. Generated root shutdown still releases
registered roots through the existing transient mechanism. The actual lifecycle
gate must include the final source selection.

Commit `d47b0ed6ec77aaeb04417a779d9860a6d5cd290a` also passes source review.
Its only change is `#[inline(always)]` on `argument_with_limits`; byte limits,
local/spill buffers, copy ordering, `DeserializeOwned` lifetime boundary and
decoding are unchanged. Any resulting stack/page placement remains an empirical
question for the actual artifact.

The upcoming placement artifact must compare complete instruction and page
charges against frozen cached-global-inline. In particular, moving control Rc
backing can leave ordinary Global scratch as the sole user of a charged runtime
region; the Nyxus-scratch variant must be tested with the same final codec and
control placement if that interaction occurs. No no-op subtraction is valid.

The separate Minima/fixture commit
`34d501a2ef50fc252f53a71bdbde2768418858c9` passes the same read-only review.
Arena and HylixMemory retain their shared ownership of one `Shared<M>`;
`Rc::try_unwrap` still rejects a live Hylix alias and consumes only the attempted
Arena alias. The final Shared drop retains the existing field order and
ProviderLease drop, clearing provider_live only after the physical provider's
last strong owner disappears. Both Root clones remain owned until that drop.
HylixMemory's drop still clears the single virtual-memory lease before its Rc
field releases ownership. No synchronous memory borrow or authority validation
changes. The outer fixture Provider likewise keeps the same RefCell/Arena
identity and last-alias exclusion, with matching Nyxus construction on install
and reopen. The added allocator_ext feature enables this explicit Rc API; it
does not change wire data or retained schemas.

The new tests check native allocator-domain placement, failed unwrap with a
Hylix alias, rejection of duplicate provider reopen, both Root-clone releases,
and Lab teardown while an external alias continues to exclude a second provider.
Only the workspace agent executed their reported native gates; this review
checked their source and obligations. The candidate is based on the baseline
fixture, so integration into the cached fixture must preserve its additional
scratch constructor argument and corresponding test setup. Transient Nyxus
aliases, including any weak control aliases, still need explicit lifetime
ownership and teardown; allocator placement adds no registration or recovery.
