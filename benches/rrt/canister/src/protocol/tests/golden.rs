use super::*;

fn append<T: Encode + ?Sized>(
    cases: &mut Vec<(String, String)>,
    name: impl Into<String>,
    value: &T,
) {
    let encoded = encode(value).unwrap();
    cases.push((
        name.into(),
        encoded.iter().map(|byte| format!("{byte:02x}")).collect(),
    ));
}

fn producer_cases() -> Vec<(String, String)> {
    let mut cases = Vec::new();
    let command = super::command();
    append(&mut cases, "command/all-fields", &command);
    append(
        &mut cases,
        "identity/some",
        &EncodedIdentity(Some(command.as_ref())),
    );
    append(&mut cases, "identity/none", &EncodedIdentity(None));
    let action = Action {
        caller: Principal::from_slice(&[5; 29]),
        timestamp: Int::new(true, Nat::from_le_bytes(vec![255; 80]).unwrap()).unwrap(),
        command: Some(command),
    };
    append(&mut cases, "action/some", &action);
    append(
        &mut cases,
        "action/none",
        &Action {
            caller: Principal::management_canister(),
            timestamp: 0i64.into(),
            command: None,
        },
    );
    let mut minimal = super::command();
    minimal.run = 0u64.into();
    minimal.job = 0u64.into();
    minimal.units = 0u64.into();
    minimal.topic.clear();
    minimal.metadata = Metadata {
        memo: None,
        created_at_time: None,
        expire_at: None,
    };
    append(&mut cases, "command/minimal", &minimal);
    let principals = [
        Principal::management_canister(),
        Principal::from_slice(&[1, 2]),
        Principal::from_slice(&[7; 29]),
    ];
    let metrics = [
        None,
        Some(Metrics {
            instructions: 0,
            elapsed_nanos: 0,
        }),
        Some(Metrics {
            instructions: u64::MAX,
            elapsed_nanos: u64::MAX,
        }),
    ];
    let results = [
        Ok(Nat::from(0u64)),
        Ok(Nat::from(u64::MAX)),
        Ok(Nat::from_le_bytes(vec![255; 80]).unwrap()),
    ]
    .into_iter()
    .chain(dispatch_errors().into_iter().map(Err));
    for (index, result) in results.enumerate() {
        for (variant, metrics) in metrics.iter().enumerate() {
            append(
                &mut cases,
                format!("dispatch/{index:02}/metrics-{variant}"),
                &DispatchOutput {
                    result: result.clone(),
                    caller: principals[variant],
                    metrics: metrics.clone(),
                },
            );
        }
    }
    for (index, total) in [
        Nat::from(0u64),
        Nat::from(u64::MAX),
        Nat::from_le_bytes(vec![255; 80]).unwrap(),
    ]
    .into_iter()
    .enumerate()
    {
        for (variant, metrics) in metrics.iter().enumerate() {
            append(
                &mut cases,
                format!("observe/{index}/metrics-{variant}"),
                &ObserveOutput {
                    total: total.clone(),
                    caller: principals[variant],
                    metrics: metrics.clone(),
                },
            );
        }
    }
    cases
}

struct EncodedIdentity<'a>(Option<CommandRef<'a>>);
impl Encode for EncodedIdentity<'_> {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        encode_command_option(&self.0)
    }
}

#[test]
fn producer_bytes_match_the_frozen_protocol_corpus() {
    let expected: Vec<(String, String)> =
        serde_json::from_str(include_str!("producer-bytes.json")).unwrap();
    assert_eq!(producer_cases(), expected);
}

/// Regenerate only when intentionally replacing a producer byte contract.
#[test]
#[ignore = "prints the current producer corpus for explicit review"]
fn print_current_producer_corpus() {
    println!(
        "PRODUCER_CORPUS={}",
        serde_json::to_string(&producer_cases()).unwrap()
    );
}
