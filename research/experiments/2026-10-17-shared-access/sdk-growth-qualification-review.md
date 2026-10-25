# Independent SDK growth fixture review

Reviewed patch `sdk-growth-qualification.patch`, SHA-256
`06f941f8a3a478ee892ad7f588cf54c1df7fc18b3a55e7902f11eec21785025c`,
against baseline `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.
Source review accepts it for the cached-Store qualification run. This is not a
claim that compilation or PocketIC execution passed; the build owner must record
those results against the applied sources and fresh artifacts.

The fixture exercises the SDK-owned Store, not a separate raw platform adapter.
Normal growth uses generated root scopes and a child-owned opaque attachment.
Three distinct update messages each retain 1,280,000 new bytes in each backing.
The read probe checks every payload byte against its ID, offset and backing.

Two distinct failures cover a live root write frame and an already finalized
module update whose `HostedStore` remains checked out. The latter explicitly
observes allocator arena and backend-length growth before trapping. IC rollback
must restore the cached Store slot, its lease and backend bounds together with
persistent data. Successful retry and fresh growth after a keep upgrade exercise
subsequent reuse.

The deliberate low-level query bypasses only the generated query-write policy;
it still uses the installed root and the same SDK-owned Store. Two queries each
observe temporary growth, then host checks require unchanged actual memory
capacities, unchanged rooted payloads and an identical whole stable image.
This reaches mutated cache disposal, which a denied `root::with` query alone
would not test.

Independent checks performed:

- `git apply --check` succeeds on the current source tree.
- Existing Store, module, Blob and generated binding APIs support the proposed
  calls; no new runtime API is introduced.
- Installed management types expose both memory-capacity fields as `Nat`.
- A separate byte-level calculation for IDs 0 through 5 and both salts confirms
  163,200,000 per backing per batch and the harness total of 326,400,000.
- Root edits remain attachments and construction; workload and probes stay in
  the child module, fixture endpoints and test harness.

Coverage limits are explicit: retained rollback checks every rooted payload
byte and actual page capacities, not all raw retained bytes; whole-image
equality is checked for stable memory. This workload does not force the
descriptor cache across its 64-slot page boundary. Its failed keep upgrade is
the existing pre-upgrade quiescence rejection, before new-binary startup. The
broader Quickstart test separately rejects replacement-memory startup on a
missing retained anchor, then verifies the old executable and values remain
usable. The fixture documentation correctly distinguishes those cases.
