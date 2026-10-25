# Engine persistence representations

Store's module tree composes the Nyxus persistent heap engine and Hylix stable
engine. Its native module cells and identity directory use Nyxus allocations;
Hylix module descriptors point to positional records and collections in IC stable
memory. Both participate in the same checked root lifecycle.

Nyxus collection nodes and buffers are not
serialized object records. There is no stable general-purpose on-disk codec ABI
for them; the qualified compiler/private layouts and interpretation recipes form
the admitted representation contract.

A fixed platform bootstrap/provider guard executes before new Rust startup. A
clean-shutdown marker is verified and consumed, statics are replayed, then the
compiled source catalog is admitted before any saved pointer is opened. The
root lifecycle publishes the target certificate after successful conversion.

The old encoded-object engine's format versions and resource descriptors are
removed. This unreleased prototype has no backward-compatibility reader. Native
representation changes need new qualified certificates and explicit owner-local
conversion where supported. See [the whitepaper](../design/kernel.md).
