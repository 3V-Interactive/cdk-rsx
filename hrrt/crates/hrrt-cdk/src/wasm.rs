pub fn argument_bytes() -> Vec<u8> {
    crate::codec_allocations(crate::api::msg_arg_data)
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
    crate::decode_arguments_with_limits(&argument_bytes_with_limit(limits.bytes), limits)
        .unwrap_or_else(|_| crate::trap("invalid or excessive Wire arguments"))
}
pub fn reply<T: serde::Serialize>(value: T) {
    let bytes = crate::encode_reply(value).unwrap_or_else(|_| crate::trap("Wire reply rejected"));
    crate::api::msg_reply(bytes);
}
