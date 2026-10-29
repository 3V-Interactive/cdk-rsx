use super::*;

fn command() -> Command {
    Command {
        kind: Kind::Audit,
        run: Nat::from_le_bytes(vec![255; 80]).unwrap(),
        job: 73u64.into(),
        units: 1u64.into(),
        topic: vec![7; 256],
        metadata: Metadata {
            memo: Some(vec![0, 255, 3]),
            created_at_time: Some(0),
            expire_at: Some(u64::MAX),
        },
    }
}
#[test]
fn command_action_and_memos_preserve_concrete_values() {
    let original = command();
    let bytes = encode(&original).unwrap();
    assert_eq!(&bytes[..4], b"TPW1");
    let decoded: Command = decode(&bytes).unwrap();
    assert_eq!(decoded.run, original.run);
    assert_eq!(decoded.metadata, original.metadata);
    assert_eq!(decoded.topic, original.topic);
    assert_eq!(decoded.kind, original.kind);
    let action = Action {
        caller: Principal::from_slice(&[5; 29]),
        timestamp: Int::new(true, original.run.clone()).unwrap(),
        command: Some(original),
    };
    let bytes = encode(&action).unwrap();
    let decoded: Action = decode(&bytes).unwrap();
    assert_eq!(decoded.caller, action.caller);
    assert_eq!(decoded.timestamp, action.timestamp);
    assert_eq!(encode(&decoded).unwrap(), bytes);
    let memo = RelayMemo {
        workflow: "relay".into(),
        run: 1,
        job: u64::MAX,
        hop: 3,
    };
    let bytes = encode(&memo).unwrap();
    let decoded: RelayMemo<'static> = decode(&bytes).unwrap();
    assert_eq!(decoded.workflow, memo.workflow);
    assert_eq!(decoded.job, memo.job);
    assert_eq!(decoded.hop, memo.hop);
}
#[test]
fn every_dispatch_outcome_survives_its_tag_and_payload() {
    use BusinessError as B;
    use LibraryError as L;
    use TransactionError as T;
    let errors = [
        DispatchError::App(B::Unauthorized),
        DispatchError::App(B::InvalidUnits),
        DispatchError::App(B::Unavailable),
        DispatchError::App(B::Transaction(T::DuplicateOf(5u64.into()))),
        DispatchError::App(B::Transaction(T::TooOld)),
        DispatchError::App(B::Transaction(T::CreatedInFuture {
            ledger_time: (-7i64).into(),
        })),
        DispatchError::App(B::Transaction(T::TransactionExpired {
            ledger_time: 8u64.into(),
        })),
        DispatchError::App(B::Transaction(T::CreatedAtTimeRequired)),
        DispatchError::App(B::Transaction(T::InvalidIdentity("hé".into()))),
        DispatchError::App(B::Transaction(T::IdempotencyCapacityExceeded {
            max_records: 99u64.into(),
        })),
        DispatchError::Rechain(L::StorageFull),
        DispatchError::Rechain(L::StorageUnavailable),
        DispatchError::Rechain(L::TransactionTooLarge {
            actual_bytes: 3u64.into(),
            max_bytes: 2u64.into(),
        }),
        DispatchError::Rechain(L::PayloadEncodingFailed("payload".into())),
        DispatchError::Rechain(L::RecordTransformFailed("record".into())),
        DispatchError::Rechain(L::ReadTransformFailed("read".into())),
        DispatchError::Rechain(L::BlindingKeyUnavailable),
    ];
    for result in std::iter::once(Ok(Nat::from(u64::MAX))).chain(errors.into_iter().map(Err)) {
        let value = DispatchOutput {
            result,
            caller: Principal::anonymous(),
            metrics: Some(Metrics {
                instructions: 123,
                elapsed_nanos: 456,
            }),
        };
        let decoded: DispatchOutput = decode(&encode(&value).unwrap()).unwrap();
        assert_eq!(decoded.result, value.result);
        assert_eq!(decoded.caller, value.caller);
        assert_eq!(decoded.metrics.unwrap().elapsed_nanos, 456);
    }
}
#[test]
fn child_event_nested_payload_is_tripwire_and_preserves_route() {
    use cdk_rsx_takt::coordination::{Event, EventAddress};
    let value = Event {
        target: EventAddress {
            namespace: 1,
            execution: 2,
            node: 3,
            visit: 4,
            version: 5,
        },
        chain: 0,
        block: u64::MAX,
        topic: vec![0, 255],
        payload: encode(&Nat::from(81u64)).unwrap(),
    };
    let decoded: Event = decode(&encode(&value).unwrap()).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decode::<Nat>(&decoded.payload).unwrap(), Nat::from(81u64));
}
#[test]
fn record_header_matches_storage_hash_bytes() {
    use cdk_rsx_rechain::{RecordContext, RecordContract, RecordHeader, block};
    let value = RecordHeader {
        format: block::RECORD_FORMAT,
        context: RecordContext {
            source: Principal::anonymous(),
            genesis: [8; 32],
            chain: 0,
            index: 1,
            phash: Some([3; 32]),
            committed_at_ns: 19,
            contract: RecordContract::IDENTITY,
            blinding_epoch: 0,
        },
        read_policy: vec![],
    };
    let bytes = block::encode_header(&value).unwrap();
    assert_eq!(&bytes[..4], b"TPW1");
    assert_eq!(block::decode_header(&bytes).unwrap(), value);
    let commitment = [9; 32];
    let mut hash = blake3::Hasher::new();
    hash.update(b"rechain/header-chain/v3\0");
    hash.update(&bytes);
    hash.update(&commitment);
    assert_eq!(
        block::header_hash(&value, &commitment),
        *hash.finalize().as_bytes()
    );
}

#[test]
fn observe_stack_producer_keeps_exact_owned_contract_bytes() {
    for (run, job, slot) in [
        (0, 0, 0),
        (1, 127, 11),
        (128, 255, 256),
        (u32::MAX as u64, 1, 0),
        (u64::MAX, u64::MAX, u64::MAX),
    ] {
        let owned = ObserveInput {
            run: run.into(),
            job: job.into(),
            slot: slot.into(),
        };
        let stack = ObserveNumbers { run, job, slot };
        let expected = encode(&owned).unwrap();
        assert_eq!(encode(&stack).unwrap(), expected);
        assert!(decode::<ObserveAdmission>(&expected).is_ok());
    }
}
#[test]
fn observe_admission_preserves_nat_validation_without_narrowing_values() {
    for field in 0..3 {
        for magnitude in [vec![], vec![1], vec![255; 33], vec![1, 0], vec![0]] {
            let mut fields: [&[u8]; 3] = [&[], &[], &[]];
            fields[field] = &magnitude;
            let raw = ObserveInputMessageArgs {
                run: fields[0],
                job: fields[1],
                slot: fields[2],
            }
            .encode()
            .unwrap();
            assert_eq!(
                decode::<ObserveAdmission>(&raw).is_ok(),
                decode::<ObserveInput>(&raw).is_ok()
            );
            for length in 0..ObserveInputMessage::HEADER_LEN {
                assert!(decode::<ObserveAdmission>(&raw[..length]).is_err());
            }
        }
    }
}
#[test]
fn observe_admission_reads_only_header_and_magnitude_end_bytes() {
    use cdk_rsx::tripwire::{Error as SourceError, Source};
    use std::cell::RefCell;
    struct Spy {
        data: Vec<u8>,
        reads: RefCell<Vec<(usize, usize)>>,
        fail_at: Option<usize>,
    }
    impl Source for Spy {
        fn len(&self) -> usize {
            self.data.len()
        }
        fn copy_range(
            &self,
            offset: usize,
            destination: &mut [u8],
        ) -> core::result::Result<(), SourceError> {
            let end = offset
                .checked_add(destination.len())
                .ok_or(SourceError::Bounds)?;
            if self.fail_at.is_some_and(|at| offset <= at && at < end) {
                return Err(SourceError::Source);
            }
            let range = self.data.get(offset..end).ok_or(SourceError::Bounds)?;
            self.reads.borrow_mut().push((offset, destination.len()));
            destination.copy_from_slice(range);
            Ok(())
        }
    }
    let first = vec![3; 4096];
    let second = vec![255; 33];
    let data = ObserveInputMessageArgs {
        run: &first,
        job: &second,
        slot: &[],
    }
    .encode()
    .unwrap();
    let source = Spy {
        data,
        reads: RefCell::new(vec![]),
        fail_at: None,
    };
    assert!(observe_admission(&source).is_ok());
    assert_eq!(
        source
            .reads
            .borrow()
            .iter()
            .map(|(_, len)| len)
            .sum::<usize>(),
        ObserveInputMessage::HEADER_LEN + 2
    );
    assert_eq!(
        &source.reads.borrow()[2..],
        &[
            (ObserveInputMessage::HEADER_LEN + first.len() - 1, 1),
            (source.data.len() - 1, 1)
        ]
    );
    let source = Spy {
        data: source.data,
        reads: RefCell::new(vec![]),
        fail_at: Some(ObserveInputMessage::HEADER_LEN + first.len() - 1),
    };
    assert!(observe_admission(&source).is_err());
}
#[test]
fn observe_reply_stack_conversion_preserves_validation_and_values() {
    for number in [0, 1, 127, 128, 255, 256, u32::MAX as u64, u64::MAX] {
        for metrics in [
            None,
            Some(Metrics {
                instructions: 5,
                elapsed_nanos: 9,
            }),
        ] {
            let value = ObserveOutput {
                total: number.into(),
                caller: Principal::from_slice(&[5; 29]),
                metrics,
            };
            let bytes = encode(&value).unwrap();
            assert_eq!(
                observe_reply_numbers(&bytes).unwrap(),
                (number, value.caller)
            );
        }
    }
    let value = ObserveOutput {
        total: 7u64.into(),
        caller: Principal::anonymous(),
        metrics: None,
    };
    let mut bytes = encode(&value).unwrap();
    let offset = ObserveOutputMessage::FIELDS
        .iter()
        .find(|field| field.0 == "has_metrics")
        .unwrap()
        .2 as usize;
    bytes[offset] = 2;
    assert!(decode::<ObserveOutput>(&bytes).is_err());
    assert!(observe_reply_numbers(&bytes).is_err());
    let oversized = [1; 9];
    let malformed_caller = [255; 30];
    let bytes = ObserveOutputMessageArgs {
        total: &oversized,
        caller: malformed_caller,
        has_metrics: false,
        instructions: 0,
        elapsed_nanos: 0,
    }
    .encode()
    .unwrap();
    // Validation errors still win over the original consumer's u64-domain panic.
    assert!(decode::<ObserveOutput>(&bytes).is_err());
    assert!(observe_reply_numbers(&bytes).is_err());
    let bytes = ObserveOutputMessageArgs {
        total: &oversized,
        caller: codec::principal(Principal::anonymous()),
        has_metrics: false,
        instructions: 0,
        elapsed_nanos: 0,
    }
    .encode()
    .unwrap();
    assert!(
        decode::<ObserveOutput>(&bytes)
            .unwrap()
            .total
            .try_to_u64()
            .is_none()
    );
    assert!(std::panic::catch_unwind(|| observe_reply_numbers(&bytes)).is_err());
}
#[test]
fn prepared_action_reuses_command_bytes_without_changing_permanent_payload() {
    for kind in [
        Kind::Open,
        Kind::Reserve,
        Kind::Deliver,
        Kind::Close,
        Kind::Audit,
    ] {
        for present in [false, true] {
            let mut command = command();
            command.kind = kind;
            let action = Action {
                caller: Principal::from_slice(&[7; 29]),
                timestamp: Int::new(true, Nat::from_le_bytes(vec![255; 80]).unwrap()).unwrap(),
                command: present.then_some(command),
            };
            let identity = encode_command_option(&action.command).unwrap();
            let expected = encode(&action).unwrap();
            assert_eq!(
                encode_prepared_action(&action, &identity).unwrap(),
                expected
            );
            assert!(encode_prepared_action(&action, &[]).is_err());
        }
    }
}
