//! Check sampled block payloads against the actual Fourcans action contract.
//! This host tool runs after the measured load and never calls the canister.
use rrt_fourcans_canister::wire::{Action, RelayMemo};
use std::io::{self, Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let relay_memos = arguments == ["--relay-memos"];
    if !arguments.is_empty() && !relay_memos {
        return Err("usage: fourcans-wire-verify [--relay-memos]".into());
    }
    let mut memos = Vec::new();
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let payloads: Vec<Vec<u8>> = serde_json::from_str(&input)?;
    for (index, payload) in payloads.iter().enumerate() {
        let action = cdk_rsx_rechain::block::decode::<Action>(payload)
            .map_err(|error| format!("sample {index} is not Fourcans IC Wire: {error}"))?;
        if relay_memos {
            let command = action
                .command
                .as_ref()
                .ok_or("relay block has no command")?;
            let bytes = command
                .metadata
                .memo
                .as_deref()
                .ok_or("relay command has no memo")?;
            let memo: RelayMemo<'static> = cdk_rsx_rechain::block::decode(bytes)
                .map_err(|error| format!("sample {index} has invalid relay memo: {error}"))?;
            memos.push(serde_json::json!({"workflow":memo.workflow,"run":memo.run,"job":memo.job,"hop":memo.hop}));
        }
        // Host-only output assertion; production decoding never reserializes.
        if cdk_rsx_rechain::block::encode(&action)? != *payload {
            return Err(
                format!("sample {index} differs from deterministic Fourcans output").into(),
            );
        }
    }
    if relay_memos {
        println!("{}", serde_json::to_string(&memos)?);
    } else {
        println!("{{\"checked\":{}}}", payloads.len());
    }
    Ok(())
}
