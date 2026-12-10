#![cfg(not(target_family = "wasm"))]

use cdk_rsx::wire::{DEFAULT_LIMITS, Limits};

// The builder must be able to link the descriptor without naming this private
// application module. No module named `root` exists in this fixture.
#[allow(dead_code)]
mod application {
    const INIT_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
        bytes: 5,
        allocation: 1024,
        nodes: 16,
        depth: 4,
    };

    #[cdk_rsx::root(
        init = install,
        restore = ready,
        check = ready,
        shutdown = ready,
        arguments = (u64,),
        request_limits = INIT_LIMITS
    )]
    pub mod memory {}

    fn install(_: (u64,)) -> Result<(), ()> {
        Ok(())
    }
    fn ready() -> Result<(), ()> {
        Ok(())
    }
}

unsafe extern "Rust" {
    fn __cdk_rsx_wire_interface() -> Result<String, String>;
}

#[test]
fn private_application_module_exports_one_callable_native_descriptor() {
    // SAFETY: the generated descriptor has this exact Rust ABI and signature.
    let linked = unsafe { __cdk_rsx_wire_interface() }.unwrap();
    assert_eq!(linked, application::wire_interface().unwrap());
}

#[test]
fn every_root_adds_the_bounded_dispatch_control_update() {
    let interface: serde_json::Value =
        serde_json::from_str(&application::wire_interface().unwrap()).unwrap();
    let methods = interface["methods"].as_array().unwrap();
    let [method] = methods.as_slice() else {
        panic!("expected one SDK method, found {methods:?}");
    };
    assert_eq!(method["name"], "set_dispatch_paused");
    assert_eq!(method["mode"], "update");
    assert_eq!(method["request"]["items"][0]["k"], "bool");
    assert_eq!(method["requestBytes"], cdk_rsx::dispatch::__LIMITS.bytes);
    assert_eq!(method["responseBytes"], cdk_rsx::dispatch::__LIMITS.bytes);
    let response = &method["response"]["items"][0];
    let fields = interface["types"][response["name"].as_str().unwrap()]["fields"]
        .as_array()
        .unwrap();
    assert_eq!(fields[0]["name"], "paused");
    assert_eq!(fields[1]["name"], "pending_call_callbacks");
    assert_eq!(fields[2]["name"], "pending_timer_callbacks");
}

#[test]
fn constructor_metadata_carries_the_declared_decode_budget() {
    let interface: serde_json::Value =
        serde_json::from_str(&application::wire_interface().unwrap()).unwrap();
    let constructor = &interface["constructor"];
    let limits = Limits {
        bytes: constructor["requestBytes"].as_u64().unwrap() as usize,
        allocation: constructor["requestAllocation"].as_u64().unwrap() as usize,
        nodes: constructor["requestNodes"].as_u64().unwrap() as usize,
        depth: constructor["requestDepth"].as_u64().unwrap() as usize,
    };
    assert_eq!(
        (limits.bytes, limits.allocation, limits.nodes, limits.depth),
        (5, 1024, 16, 4)
    );

    let value = (0x0fff_ffff_u64,);
    let admitted = cdk_rsx::wire::encode(&value, DEFAULT_LIMITS).unwrap();
    assert_eq!(admitted.len(), limits.bytes);
    assert_eq!(
        cdk_rsx::decode_arguments_with_limits::<(u64,)>(&admitted, limits).unwrap(),
        value
    );
    let excessive = cdk_rsx::wire::encode(&(1_u64 << 28,), DEFAULT_LIMITS).unwrap();
    assert_eq!(excessive.len(), limits.bytes + 1);
    assert_eq!(
        cdk_rsx::decode_arguments_with_limits::<(u64,)>(&excessive, limits),
        Err(cdk_rsx::wire::Error::Limit(cdk_rsx::wire::LimitKind::Bytes))
    );
}
