Tripwire declarations generate a fixed area, named getters and a borrowed
client builder. Integers and inline byte arrays read directly from the admitted
fixed area. Generated opening validates the complete cumulative-end directory
without fetching payloads. Boolean getters validate their representation; variable
fields validate their byte limits when selected and read payload bytes only on
request.

```rust
use cdk_rsx_tripwire::{message, Error, SliceSource};
#[message]
pub struct Submit { user_id: u64, body: Bytes<1024> }
let bytes = SubmitArgs { user_id: 7, body: b"payload" }.encode()?;
let source = SliceSource::new(&bytes);
let id = Submit::with_source(&source, 2048, |request| request.user_id())?;
assert_eq!(id, 7);
# Ok::<(), Error>(())
```

Results independent of the request lifetime may leave the callback. A request cannot escape:

```compile_fail
use cdk_rsx_tripwire::{message, SliceSource};
#[message]
struct Submit { user_id: u64, body: Bytes<1024> }
let bytes = SubmitArgs { user_id: 7, body: b"payload" }.encode().unwrap();
let source = SliceSource::new(&bytes);
let escaped = Submit::with_source(&source, 2048, |request| request).unwrap();
assert_eq!(escaped.user_id(), 7);
```

Neither can a field handle, even though it has not copied its payload:

```compile_fail
use cdk_rsx_tripwire::{message, SliceSource};
#[message]
struct Submit { body: Bytes<1024> }
let bytes = SubmitArgs { body: b"payload" }.encode().unwrap();
let source = SliceSource::new(&bytes);
let escaped = Submit::with_source(&source, 2048, |request| request.body().unwrap()).unwrap();
assert_eq!(escaped.len(), 7);
```

A future cannot carry a request beyond the callback or across an await:

```compile_fail
use cdk_rsx_tripwire::{message, SliceSource};
#[message]
struct Submit { user_id: u64 }
let bytes = SubmitArgs { user_id: 7 }.encode().unwrap();
let source = SliceSource::new(&bytes);
let future = Submit::with_source(&source, 2048, |request| async move {
    std::future::ready(()).await;
    request.user_id()
}).unwrap();
drop(future);
```

The same rule applies to a future capturing only a field handle:

```compile_fail
use cdk_rsx_tripwire::{message, SliceSource};
#[message]
struct Submit { body: Bytes<1024> }
let bytes = SubmitArgs { body: b"payload" }.encode().unwrap();
let source = SliceSource::new(&bytes);
let future = Submit::with_source(&source, 2048, |request| {
    let body = request.body().unwrap();
    async move {
        std::future::ready(()).await;
        body.len()
    }
}).unwrap();
drop(future);
```

Use caller-owned buffers for selected payload copies that must survive this
scope. Generated `NameArgs` borrows text and bytes, checks declared bounds before
writing, and provides `encoded_len`, `encode_into`, and fallible `encode`.

`BytesView::read_in` selects the allocator of an owned field buffer. This copies
the selected bytes into their final allocation and lets that allocation leave
the request scope. IC and slice sources initialize the destination directly,
without a preceding zeroing pass. The returned initialized slice must match the
exact destination pointer and length before the Vec is published. Custom sources
can use the zero-initializing default. No intermediate payload buffer is created.

```rust
# #![feature(allocator_ext)]
use cdk_rsx_tripwire::{message, Error, SliceSource};
use std::alloc::Global;
#[message]
struct Submit { body: Bytes<1024> }
let bytes = SubmitArgs { body: b"owned bytes" }.encode()?;
let owned = Submit::with_source(&SliceSource::new(&bytes), 2048, |request| {
    request.body()?.read_in(Global)
})??;
drop(bytes);
assert_eq!(owned, b"owned bytes");
# Ok::<(), Error>(())
```

Applications may instead select their retained allocator and move the resulting
buffer into its storage carrier. Tripwire does not depend on storage engines.
Text owners validate UTF-8 separately when adopting bytes; `read_in` itself is
only a byte-field operation.

`Name::SCHEMA` is the first 128 bits of SHA-256 over the domain
`cdk-rsx-tripwire-compact-message-v1\0` followed by `Name::DESCRIPTOR`'s exact UTF-8 JSON.
The proc macro computes that identity at build time. The native-only identity,
descriptor and named-field table serve build/client tools; none is transmitted or available
in Wasm. Producers and consumers must share the same compiled positional
contract. Root persistence admission is independent of that message contract.

Borrowed payload bytes from the explicit slice path also stay inside the scope:

```compile_fail
use cdk_rsx_tripwire::message;
#[message]
struct Submit { body: Bytes<1024> }
let bytes = SubmitArgs { body: b"payload" }.encode().unwrap();
let escaped = Submit::with_slice(&bytes, 2048, |request| {
    request.body().unwrap().as_slice().unwrap()
}).unwrap();
println!("{escaped:?}");
```

Compiled fixed getters reject invalid layouts during compilation, including when
used through the low-level request API:

```compile_fail
use cdk_rsx_tripwire::{Request, SliceSource};
let source = SliceSource::new(&[]);
let request = Request::<0>::open(&source, 0).unwrap();
let _ = request.fixed::<u64, 0>();
```

A child opened from a selected window keeps the original source lifetime, so it
can outlive the temporary byte-field handle inside the call. It still cannot
escape the enclosing higher-ranked entry callback:

```compile_fail
use cdk_rsx_tripwire::{message, Message};
#[message]
struct Child { value: u64 }
#[message]
struct Parent { child: Bytes<8> }
let child = ChildArgs { value: 7 }.encode().unwrap();
let bytes = ParentArgs { child: &child }.encode().unwrap();
let escaped = Parent::with_slice(&bytes, 64, |parent| {
    <Child<'static> as Message>::open_window(parent.child().unwrap().window(), 8).unwrap()
}).unwrap();
assert_eq!(escaped.value(), 7);
```

Nor can a returned future carry that source-backed child across an await:

```compile_fail
use cdk_rsx_tripwire::{message, Message};
#[message]
struct Child { value: u64 }
#[message]
struct Parent { child: Bytes<8> }
let child = ChildArgs { value: 7 }.encode().unwrap();
let bytes = ParentArgs { child: &child }.encode().unwrap();
let future = Parent::with_slice(&bytes, 64, |parent| {
    let child = <Child<'static> as Message>::open_window(parent.child().unwrap().window(), 8).unwrap();
    async move {
        std::future::ready(()).await;
        child.value()
    }
}).unwrap();
drop(future);
```
