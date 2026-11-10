#![deny(warnings)]
#![allow(non_camel_case_types)]

#[derive(cdk_rsx_takt_derive::Progress)]
enum r#type {
    r#match(u64),
}

fn main() {
    let value: <r#type as __takt_type::r#match>::Payload = 4;
    let r#type::r#match(value) = r#type::r#match(value);
    assert_eq!(value, 4);
}
