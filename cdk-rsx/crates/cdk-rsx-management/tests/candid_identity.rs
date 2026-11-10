use candid::Principal;
use cdk_rsx_management::CanisterIdRecord;

#[test]
fn management_dtos_preserve_fixed_ic_protocol_bytes() {
    fn sdk_type<T: candid::CandidType>() {}
    sdk_type::<CanisterIdRecord>();
    sdk_type::<cdk_rsx_management::CanisterSettings>();
    let id = Principal::from_slice(&[1, 2, 3, 4]);
    let expected = upstream_candid::encode_one(upstream_management_types::CanisterIdRecord {
        canister_id: id,
    })
    .unwrap();
    let actual = candid::encode_one(CanisterIdRecord { canister_id: id }).unwrap();
    assert_eq!(actual, expected);
    let (decoded,): (CanisterIdRecord,) = candid::decode_args(&expected).unwrap();
    assert_eq!(decoded.canister_id, id);
}
