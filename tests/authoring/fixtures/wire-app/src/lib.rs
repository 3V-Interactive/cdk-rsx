//! Standalone consumer with no Candid dependency or patch.
use cdk_rsx::{Principal, WireType};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize,WireType)]
pub struct Request { pub caller:Principal, pub values:Vec<u64> }
#[cdk_rsx::query]
fn echo(request:Request)->Request {request}
#[cfg(test)] mod tests {use super::*;
#[test] fn bounded_wire_roundtrip() {let value=Request{caller:Principal::anonymous(),values:vec![0,7,u64::MAX]};
let bytes=cdk_rsx::encode_reply(&value).unwrap();let decoded:Request=cdk_rsx::wire::decode(&bytes,cdk_rsx::wire::DEFAULT_LIMITS).unwrap();assert_eq!(decoded,value);
assert!(cdk_rsx::wire::decode::<Request>(&[bytes.as_slice(),&[0]].concat(),cdk_rsx::wire::DEFAULT_LIMITS).is_err());}
}
