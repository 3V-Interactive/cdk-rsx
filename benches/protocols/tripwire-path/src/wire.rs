//! IC argument copy, ordinary typed Wire decode, then the common minimal consumer.
#[cfg(any(target_family = "wasm", test))]
use crate::model;
use crate::model::{Input, LIMITS, Report};

#[cdk_rsx::update(request_limits = LIMITS, response_limits = LIMITS)]
pub fn compute(request: Input) -> Report {
    model::sample(request.nonce, &request.body)
}

#[cdk_rsx::update(request_limits = LIMITS, response_limits = LIMITS)]
pub fn reject(request: Input) -> Report {
    assert_eq!(request.user_id, 0, "reject profile requires user zero");
    model::rejected(request.nonce)
}

#[cdk_rsx::update(request_limits = LIMITS, response_limits = LIMITS)]
pub fn prefix16(request: Input) -> Report {
    model::sample(request.nonce, &request.body[..request.body.len().min(16)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_wire_decodes_every_byte_and_rejects_truncated_input() {
        for (index, length) in model::LENGTHS.into_iter().enumerate() {
            let request = Input {
                user_id: 42,
                nonce: u64::MAX,
                body: model::pattern(length, index as u8),
            };
            let bytes = cdk_rsx::wire::encode(&(request.clone(),), LIMITS).unwrap();
            let (decoded,): (Input,) = cdk_rsx::wire::decode(&bytes, LIMITS).unwrap();
            assert_eq!(decoded, request);
            assert!(cdk_rsx::wire::decode::<(Input,)>(&bytes[..bytes.len() - 1], LIMITS).is_err());
        }
    }
}
