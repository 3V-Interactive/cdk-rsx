fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = std::env::args()
        .nth(1)
        .ok_or("usage: cdk-rsx-candid <app>")?;
    let did = match app.as_str() {
        "quickstart" => quickstart_canister::root::candid(),
        "shop" => shop_canister::root::candid(),
        "workflow" => workflow_canister::root::candid(),
        "world" => world_canister::root::candid(),
        "async-probe" => async_probe_canister::root::candid(),
        _ => return Err(format!("unknown canister: {app}").into()),
    }?;
    println!("{did}");
    Ok(())
}
