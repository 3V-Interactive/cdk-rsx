Tripwire declarations generate a fixed header, named getters and a borrowed
client builder. Integers and inline byte arrays read directly from the admitted
header. Boolean getters validate their representation; variable fields validate
their bounds when selected and read payload bytes only on request.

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
`Name::SCHEMA` is the first 128 bits of SHA-256 over the domain
`cdk-rsx-tripwire-message-v1\0` followed by `Name::DESCRIPTOR`'s exact UTF-8 JSON.
The proc macro computes that identity at build time. The native-only descriptor
and named-field table serve client tools; neither is a runtime schema registry.
