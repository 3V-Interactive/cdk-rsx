#[global_allocator]
static DEFAULT_ALLOCATOR: cdk_rsx_platform::RuntimeAllocator = cdk_rsx_platform::RuntimeAllocator;

pub fn argument_bytes() -> Vec<u8> {
    crate::api::msg_arg_data()
}
pub fn argument_bytes_with_limit(max: usize) -> Vec<u8> {
    if cdk_rsx_sys::msg_arg_data_size() > max {
        crate::trap("raw request exceeds endpoint byte allowance");
    }
    argument_bytes()
}
pub fn argument<T: serde::de::DeserializeOwned>() -> T {
    argument_with_limits(crate::wire::DEFAULT_LIMITS)
}
pub fn argument_with_limits<T: serde::de::DeserializeOwned>(limits: crate::wire::Limits) -> T {
    let len = cdk_rsx_sys::msg_arg_data_size();
    if len > limits.bytes {
        crate::trap("raw request exceeds endpoint byte allowance");
    }
    crate::memory::with_request_bytes(
        len,
        |out| cdk_rsx_sys::msg_arg_data_copy(out, 0),
        argument_bytes,
        |bytes| crate::decode_arguments_with_limits(bytes, limits),
    )
    .unwrap_or_else(|_| crate::trap("invalid or excessive Wire arguments"))
}

#[doc(hidden)]
pub fn __argument_evolving<T: for<'de> crate::wire::upstream::evolution::inline::Inline<'de>>(
    limits: crate::wire::Limits,
) -> T {
    let len = cdk_rsx_sys::msg_arg_data_size();
    if len > limits.bytes {
        crate::trap("raw request exceeds endpoint byte allowance");
    }
    cdk_rsx_page_profile::scope_block!(cdk_rsx_page_profile::labels::WIRE_DECODE, {
        crate::memory::with_request_bytes(
            len,
            |out| cdk_rsx_sys::msg_arg_data_copy(out, 0),
            argument_bytes,
            |bytes| crate::wire::evolve::decode_payload(bytes, limits),
        )
        .unwrap_or_else(|_| crate::trap("invalid or excessive evolving Wire arguments"))
    })
}

#[doc(hidden)]
pub fn __reply_evolving<T: crate::wire::upstream::evolution::inline::Inline<'static>>(
    value: T,
    limits: crate::wire::Limits,
    scratch: &mut [u8],
) -> Result<(), crate::wire::Error> {
    cdk_rsx_page_profile::scope_block!(cdk_rsx_page_profile::labels::WIRE_ENCODE, {
        crate::wire::evolve::with_encoded_payload(value, limits, scratch, |bytes| {
            crate::api::msg_reply(bytes)
        })
    })
}

pub fn reply<T: serde::Serialize>(value: T) {
    reply_with_limits(value, crate::wire::DEFAULT_LIMITS)
        .unwrap_or_else(|_| crate::trap("Wire reply rejected"));
}
pub fn reply_with_limits<T: serde::Serialize>(
    value: T,
    limits: crate::wire::Limits,
) -> Result<(), crate::wire::Error> {
    crate::wire::with_encoded(value, limits, |bytes| crate::api::msg_reply(bytes))
}
