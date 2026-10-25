# Packed admission pages

Source base: `049a377a18d3d9b191eb10a43a16fa83e68425da`. This replaces the
thin-ingress native Vec with reusable `retained::PageLog<T>`; there is no selector
or second admission implementation. The public single-request receipt API,
16,384 lifetime receipts, 4,096 pending bound, FIFO processing, original arrival,
wake/expiry identity and later workflow admission behavior are unchanged.

Each ordinary Store allocation requests 65,472 payload bytes. Its 64-byte Store
prefix makes the complete allocation exactly 65,536 bytes, checked for absolute
64-KiB alignment at construction. A 16-byte collection header holds the local
count and immutable first ordinal. Each page contains 371 complete 176-byte
reference-free records; the 45th page admits only the final 60 slots. Payloads
never straddle a tracking region. Forty-five allocations reserve 2.8125 MiB,
plus a small immutable directory, versus the earlier Vec's roughly 4 MiB backing.
`BlockId::PAYLOAD_OFFSET` exposes the existing Store prefix as a compile-time
collection-author constant; Store contains no PageLog-specific branch.

Startup checks directory shape, bounds, page ordinals and the full-page /
partial-tail / empty-page prefix. It builds one transient appender with private
byte offsets and an exact `Some(NativeOriginSession)` identity. No pointer is
cached. Each operation re-admits the live owning resource, borrows a fresh sparse
region and checks the selected complete payload before `T::read` or `T::write`.
The collection has no operation that relocates, replaces or frees individual
pages. Resource retirement invalidates cached bindings; reopening invalidates
sessions and rebuilds them. Native validation rejects owning or oversized element
types even if no constructor is instantiated. Concurrent scoped bindings read
authoritative page counts, rather than trusting an independently cached length.

A normal append reads its selected count, writes one complete native record and
updates that same count. It does not read the module payload/directory, rewrite
resource metadata, publish a revision, grow capacity or create a resource. A
last-slot append also advances the transient tail so the next append starts on
the next prepared page. Ingress uses this cached binding inside ordinary scoped
root authority. The Reactor driver still publishes receipt results and its
separate durable FIFO cursor together with workflow construction.

Native checks cover absolute changed-byte page counts at page boundaries and the
last partial page, exact fixed capacity, multiple bindings, retirement/reuse,
whole-host rollback/reopen and retained values after reopen. Two compile-fail
contracts reject owning and oversized elements. These checks establish layout
and access invariants; changed-byte comparisons do not identify all pages the
IC meters, including stores of unchanged bytes. Actual IC lifecycle and matched
Heavy16 page/instruction qualification remain pending at implementation handoff.
A one-region queue mutation is not a claim of one-region whole ingress: root
checks, resource authority, codecs, scheduler and runtime have their own costs.
