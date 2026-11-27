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
    assert_eq!(CommandMessage::FIXED_LEN, 36);
    assert_eq!(bytes[0], 4);
    assert_eq!(
        bytes.len(),
        CommandMessage::FIXED_LEN
            + original.run.as_le_bytes().len()
            + original.job.as_le_bytes().len()
            + original.units.as_le_bytes().len()
            + original.topic.len()
            + original.metadata.memo.as_ref().unwrap().len()
    );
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
fn dispatch_errors() -> [DispatchError; 17] {
    use BusinessError as B;
    use LibraryError as L;
    use TransactionError as T;
    [
        DispatchError::App(B::Unauthorized),
        DispatchError::App(B::InvalidUnits),
        DispatchError::App(B::Unavailable),
        DispatchError::App(B::Transaction(T::DuplicateOf(5u64.into()))),
        DispatchError::App(B::Transaction(T::TooOld)),
        DispatchError::App(B::Transaction(T::CreatedInFuture(LedgerTime {
            ledger_time: (-7i64).into(),
        }))),
        DispatchError::App(B::Transaction(T::TransactionExpired(LedgerTime {
            ledger_time: 8u64.into(),
        }))),
        DispatchError::App(B::Transaction(T::CreatedAtTimeRequired)),
        DispatchError::App(B::Transaction(T::InvalidIdentity("hé".into()))),
        DispatchError::App(B::Transaction(T::IdempotencyCapacityExceeded(ReplayCapacity {
            max_records: 99u64.into(),
        }))),
        DispatchError::Rechain(L::StorageFull),
        DispatchError::Rechain(L::StorageUnavailable),
        DispatchError::Rechain(L::TransactionTooLarge(TransactionSize {
            actual_bytes: 3u64.into(),
            max_bytes: 2u64.into(),
        })),
        DispatchError::Rechain(L::PayloadEncodingFailed("payload".into())),
        DispatchError::Rechain(L::RecordTransformFailed("record".into())),
        DispatchError::Rechain(L::ReadTransformFailed("read".into())),
        DispatchError::Rechain(L::BlindingKeyUnavailable),
    ]
}
#[test]
fn every_dispatch_outcome_survives_its_tag_and_payload() {
    for result in
        std::iter::once(Ok(Nat::from(u64::MAX))).chain(dispatch_errors().into_iter().map(Err))
    {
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
        assert_eq!(
            dispatch_reply_numbers(&encode(&value).unwrap()).unwrap(),
            (
                value
                    .result
                    .clone()
                    .map(|block| block.try_to_u64().unwrap()),
                value.caller
            )
        );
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
    assert_eq!(bytes.len(), 219);
    assert_eq!(&bytes[..2], &block::RECORD_FORMAT.to_le_bytes());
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
            for length in 0..ObserveInputMessage::FIXED_LEN {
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
        ObserveInputMessage::FIXED_LEN + 2
    );
    assert_eq!(
        &source.reads.borrow()[1..],
        &[
            (ObserveInputMessage::FIXED_LEN + first.len() - 1, 1),
            (source.data.len() - 1, 1)
        ]
    );
    let source = Spy {
        data: source.data,
        reads: RefCell::new(vec![]),
        fail_at: Some(ObserveInputMessage::FIXED_LEN + first.len() - 1),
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
        .2
        .expect("scalar offset") as usize;
    bytes[offset] = 2;
    assert!(decode::<ObserveOutput>(&bytes).is_err());
    assert!(observe_reply_numbers(&bytes).is_err());
    let oversized = [1; 9];
    let mut bytes = encode_output::<codec::NaturalValue>(
        &codec::NaturalValueArgs {
            magnitude: &oversized,
        },
        Principal::anonymous(),
        None,
    )
    .unwrap();
    bytes[1] = 30;
    // Validation errors still win over the consumer's u64-domain panic.
    assert!(decode::<ObserveOutput>(&bytes).is_err());
    assert!(observe_reply_numbers(&bytes).is_err());
    let bytes = encode_output::<codec::NaturalValue>(
        &codec::NaturalValueArgs {
            magnitude: &oversized,
        },
        Principal::anonymous(),
        None,
    )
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
            let identity = encode_command_option(&action.as_ref().command).unwrap();
            let expected = encode(&action).unwrap();
            assert_eq!(
                encode_prepared_action(&action.as_ref(), &identity).unwrap(),
                expected
            );
            assert!(encode_prepared_action(&action.as_ref(), &[]).is_err());
        }
    }
}

#[test]
fn borrowed_commands_keep_packet_ranges_and_exact_tripwire_bytes() {
    for magnitude in [vec![], vec![1], vec![255; 80], vec![255; 256]] {
        for memo in [None, Some(vec![]), Some(vec![0, 255, 17])] {
            let mut owned = command();
            owned.run = Nat::from_le_bytes(magnitude.clone()).unwrap();
            owned.job = owned.run.clone();
            owned.units = owned.run.clone();
            owned.metadata.memo = memo;
            let packet = encode(&owned).unwrap();
            with_command(&packet, |borrowed| {
                let start = packet.as_ptr() as usize;
                let end = start + packet.len();
                for bytes in [
                    borrowed.run.as_le_bytes(),
                    borrowed.job.as_le_bytes(),
                    borrowed.units.as_le_bytes(),
                    borrowed.topic,
                    borrowed.metadata.memo.unwrap_or(&packet[..0]),
                ] {
                    let at = bytes.as_ptr() as usize;
                    assert!(at >= start && at + bytes.len() <= end);
                }
                assert_eq!(borrowed.run.as_le_bytes(), owned.run.as_le_bytes());
                assert_eq!(borrowed.metadata, owned.metadata.as_ref());
                assert_eq!(encode(&borrowed).unwrap(), packet);
                Ok(())
            })
            .unwrap();
            let action = Action {
                caller: Principal::anonymous(),
                timestamp: Int::new(false, owned.job.clone()).unwrap(),
                command: Some(owned),
            };
            assert_eq!(encode(&action.as_ref()).unwrap(), encode(&action).unwrap());
        }
    }
}

#[test]
fn borrowed_command_admission_keeps_arbitrary_nat_widths_and_malformed_rejection() {
    for field in 0..3 {
        for magnitude in [vec![], vec![1], vec![255; 80], vec![0], vec![1, 0]] {
            let mut fields: [&[u8]; 3] = [&[], &[], &[]];
            fields[field] = &magnitude;
            let raw = CommandMessageArgs {
                kind: 4,
                run: fields[0],
                job: fields[1],
                units: fields[2],
                topic: &[7; 256],
                has_memo: true,
                memo: &[],
                has_created: true,
                created: 1,
                has_expiry: true,
                expiry: 2,
            }
            .encode()
            .unwrap();
            assert_eq!(
                with_command(&raw, |_| Ok(())).is_ok(),
                decode::<Command>(&raw).is_ok()
            );
            for length in 0..CommandMessage::FIXED_LEN {
                assert!(with_command(&raw[..length], |_| Ok(())).is_err());
            }
        }
    }
    let packet = encode(&command()).unwrap();
    for name in ["kind", "has_memo", "has_created", "has_expiry"] {
        let offset = CommandMessage::FIELDS
            .iter()
            .find(|field| field.0 == name)
            .unwrap()
            .2
            .expect("scalar offset") as usize;
        let mut malformed = packet.clone();
        malformed[offset] = 255;
        assert_eq!(
            with_command(&malformed, |_| Ok(())).is_ok(),
            decode::<Command>(&malformed).is_ok()
        );
        assert!(with_command(&malformed, |_| Ok(())).is_err());
    }
}

#[test]
fn borrowed_dispatch_reply_keeps_full_header_admission_and_outcomes() {
    for result in [
        Ok(0u64.into()),
        Ok(u64::MAX.into()),
        Err(DispatchError::App(BusinessError::Unavailable)),
        Err(DispatchError::App(BusinessError::Transaction(
            TransactionError::TooOld,
        ))),
        Err(DispatchError::Rechain(LibraryError::PayloadEncodingFailed(
            "reason".into(),
        ))),
    ] {
        for metrics in [
            None,
            Some(Metrics {
                instructions: u64::MAX,
                elapsed_nanos: u64::MAX,
            }),
        ] {
            let reply = DispatchOutput {
                result: result.clone(),
                caller: Principal::anonymous(),
                metrics,
            };
            let packet = encode(&reply).unwrap();
            assert_eq!(
                dispatch_reply_numbers(&packet).unwrap(),
                (
                    result.clone().map(|block| block.try_to_u64().unwrap()),
                    reply.caller
                )
            );
            for length in 0..DispatchOutputMessage::FIXED_LEN {
                assert!(dispatch_reply_numbers(&packet[..length]).is_err());
            }
            let offset = DispatchOutputMessage::FIELDS
                .iter()
                .find(|field| field.0 == "has_metrics")
                .unwrap()
                .2
                .expect("scalar offset") as usize;
            let mut malformed = packet;
            malformed[offset] = 2;
            assert!(dispatch_reply_numbers(&malformed).is_err());
            assert!(decode::<DispatchOutput>(&malformed).is_err());
        }
    }
    let huge = DispatchOutput {
        result: Ok(Nat::from_le_bytes(vec![255; 80]).unwrap()),
        caller: Principal::anonymous(),
        metrics: None,
    };
    let bytes = encode(&huge).unwrap();
    assert!(
        decode::<DispatchOutput>(&bytes)
            .unwrap()
            .result
            .unwrap()
            .try_to_u64()
            .is_none()
    );
    assert!(std::panic::catch_unwind(|| dispatch_reply_numbers(&bytes)).is_err());
}

#[test]
fn observe_stack_reply_keeps_exact_owned_output_contract_bytes() {
    for total in [0, 1, 127, 128, 255, 256, u32::MAX as u64, u64::MAX] {
        for metrics in [
            None,
            Some(Metrics {
                instructions: u64::MAX,
                elapsed_nanos: 123,
            }),
        ] {
            let caller = Principal::from_slice(&[17; 29]);
            let owned = ObserveOutput {
                total: total.into(),
                caller,
                metrics: metrics.clone(),
            };
            let stack = ObserveOutputNumbers {
                total,
                caller,
                metrics,
            };
            let bytes = encode(&stack).unwrap();
            assert_eq!(bytes, encode(&owned).unwrap());
            assert_eq!(observe_reply_numbers(&bytes).unwrap(), (total, caller));
        }
    }
}

#[test]
fn output_variants_preserve_every_principal_width_and_metric_extreme() {
    for length in 0..=29 {
        let raw = (0..length).map(|n| (n * 17) as u8).collect::<Vec<_>>();
        let caller = Principal::from_slice(&raw);
        for (instructions, elapsed_nanos) in
            [(0, 0), (0, u64::MAX), (u64::MAX, 0), (u64::MAX, u64::MAX)]
        {
            for metrics in [
                None,
                Some(Metrics {
                    instructions,
                    elapsed_nanos,
                }),
            ] {
                for total in [
                    Nat::from(0u64),
                    Nat::from(u64::MAX),
                    Nat::from_le_bytes(vec![255; 80]).unwrap(),
                ] {
                    let value = ObserveOutput {
                        total,
                        caller,
                        metrics: metrics.clone(),
                    };
                    let encoded = encode(&value).unwrap();
                    let mut tail = raw.clone();
                    tail.extend_from_slice(value.total.as_le_bytes());
                    let body = if let Some(m) = &metrics {
                        OutputWithMetricsMessageArgs {
                            caller_len: length as u8,
                            instructions: m.instructions,
                            elapsed_nanos: m.elapsed_nanos,
                            tail: &tail,
                        }
                        .encode()
                        .unwrap()
                    } else {
                        OutputWithoutMetricsMessageArgs {
                            caller_len: length as u8,
                            tail: &tail,
                        }
                        .encode()
                        .unwrap()
                    };
                    let reference = ObserveOutputMessageArgs {
                        has_metrics: metrics.is_some(),
                        output: &body,
                    }
                    .encode()
                    .unwrap();
                    assert_eq!(encoded, reference);
                    assert_eq!(
                        encoded.len(),
                        2 + length
                            + value.total.as_le_bytes().len()
                            + usize::from(metrics.is_some()) * 16
                    );
                    let decoded: ObserveOutput = decode(&encoded).unwrap();
                    assert_eq!(decoded.total, value.total);
                    assert_eq!(decoded.caller, caller);
                    assert_eq!(
                        decoded
                            .metrics
                            .as_ref()
                            .map(|m| (m.instructions, m.elapsed_nanos)),
                        metrics.as_ref().map(|m| (m.instructions, m.elapsed_nanos))
                    );
                    ObserveOutputMessage::with_slice(&encoded, MAX_MESSAGE, |outer| {
                        with_output(
                            outer.has_metrics()?,
                            outer.output()?,
                            |parts, actual_caller| {
                                assert_eq!(
                                    parts.tail.as_slice().unwrap().as_ptr(),
                                    encoded[2 + usize::from(metrics.is_some()) * 16..].as_ptr()
                                );
                                assert_eq!(
                                    parts.value()?.as_slice().unwrap().as_ptr(),
                                    encoded[2 + length + usize::from(metrics.is_some()) * 16..]
                                        .as_ptr()
                                );
                                assert_eq!(actual_caller, caller);
                                Ok(())
                            },
                        )
                    })
                    .unwrap()
                    .unwrap();
                }
            }
        }
    }
    assert_eq!(
        encode(&ObserveOutput {
            total: 0u64.into(),
            caller: Principal::management_canister(),
            metrics: None
        })
        .unwrap(),
        [0, 0]
    );
    let none = encode(&ObserveOutput {
        total: 0u64.into(),
        caller: Principal::management_canister(),
        metrics: None,
    })
    .unwrap();
    let some = encode(&ObserveOutput {
        total: 0u64.into(),
        caller: Principal::management_canister(),
        metrics: Some(Metrics {
            instructions: 0,
            elapsed_nanos: 0,
        }),
    })
    .unwrap();
    assert_eq!(some, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_ne!(none, some);
}

#[test]
fn output_headers_copy_only_the_selected_variant_and_borrow_the_tail() {
    use cdk_rsx::tripwire::{Error as SourceError, Source};
    use std::cell::RefCell;
    struct Spy<'a> {
        bytes: &'a [u8],
        copies: RefCell<Vec<(usize, usize)>>,
    }
    impl Source for Spy<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(
            &self,
            at: usize,
            destination: &mut [u8],
        ) -> core::result::Result<(), SourceError> {
            let end = at
                .checked_add(destination.len())
                .ok_or(SourceError::Bounds)?;
            destination.copy_from_slice(self.bytes.get(at..end).ok_or(SourceError::Bounds)?);
            self.copies.borrow_mut().push((at, destination.len()));
            Ok(())
        }
        fn borrow_range(&self, at: usize, length: usize) -> Option<&[u8]> {
            self.bytes.get(at..at.checked_add(length)?)
        }
    }
    for metrics in [
        None,
        Some(Metrics {
            instructions: u64::MAX,
            elapsed_nanos: 0,
        }),
    ] {
        let data = encode(&ObserveOutput {
            total: u64::MAX.into(),
            caller: Principal::from_slice(&[1, 2]),
            metrics: metrics.clone(),
        })
        .unwrap();
        let spy = Spy {
            bytes: &data,
            copies: RefCell::new(vec![]),
        };
        ObserveOutputMessage::with_source(&spy, MAX_MESSAGE, |outer| {
            with_output(outer.has_metrics()?, outer.output()?, |parts, caller| {
                assert_eq!(caller, Principal::from_slice(&[1, 2]));
                assert_eq!(parts.value()?.as_slice().unwrap(), &u64::MAX.to_le_bytes());
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
        assert_eq!(
            *spy.copies.borrow(),
            [(0, 1), (1, if metrics.is_some() { 17 } else { 1 })]
        );
    }
}

#[test]
fn invalid_output_callers_reject_before_any_value_decoder_or_payload_read() {
    use cdk_rsx::tripwire::{Error as SourceError, Source};
    use std::cell::{Cell, RefCell};
    struct Spy<'a> {
        bytes: &'a [u8],
        prefix: usize,
        copies: RefCell<Vec<(usize, usize)>>,
    }
    impl Source for Spy<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(
            &self,
            at: usize,
            destination: &mut [u8],
        ) -> core::result::Result<(), SourceError> {
            let end = at
                .checked_add(destination.len())
                .ok_or(SourceError::Bounds)?;
            assert!(end <= self.prefix, "invalid caller fetched payload bytes");
            destination.copy_from_slice(self.bytes.get(at..end).ok_or(SourceError::Bounds)?);
            self.copies.borrow_mut().push((at, destination.len()));
            Ok(())
        }
    }
    for has_metrics in [false, true] {
        for (caller_len, tail_len) in [(30, 30), (29, 2), (255, 255)] {
            let poison = vec![0; tail_len];
            let body = if has_metrics {
                OutputWithMetricsMessageArgs {
                    caller_len,
                    instructions: u64::MAX,
                    elapsed_nanos: 0,
                    tail: &poison,
                }
                .encode()
                .unwrap()
            } else {
                OutputWithoutMetricsMessageArgs {
                    caller_len,
                    tail: &poison,
                }
                .encode()
                .unwrap()
            };
            let packet = ObserveOutputMessageArgs {
                has_metrics,
                output: &body,
            }
            .encode()
            .unwrap();
            let spy = Spy {
                bytes: &packet,
                prefix: 2 + usize::from(has_metrics) * 16,
                copies: RefCell::new(vec![]),
            };
            let decoder_called = Cell::new(false);
            let result = ObserveOutputMessage::with_source(&spy, MAX_MESSAGE, |outer| {
                with_output(outer.has_metrics()?, outer.output()?, |_, _| {
                    decoder_called.set(true);
                    Err::<(), _>(Error::Codec("poison value decoder"))
                })
            })
            .unwrap();
            assert!(matches!(result, Err(Error::Codec("Tripwire Principal"))));
            assert!(!decoder_called.get());
            assert_eq!(*spy.copies.borrow(), [(0, 1), (1, spy.prefix - 1)]);
        }
    }
}

#[test]
fn output_variants_reject_bad_tags_callers_lengths_and_nested_utf8() {
    for metrics in [
        None,
        Some(Metrics {
            instructions: 0,
            elapsed_nanos: u64::MAX,
        }),
    ] {
        let value = ObserveOutput {
            total: u64::MAX.into(),
            caller: Principal::from_slice(&[7; 29]),
            metrics,
        };
        let encoded = encode(&value).unwrap();
        let minimum = 2 + usize::from(value.metrics.is_some()) * 16 + 29;
        for length in 0..minimum {
            assert!(decode::<ObserveOutput>(&encoded[..length]).is_err());
            assert!(observe_reply_numbers(&encoded[..length]).is_err());
        }
        for at in [0, 1] {
            let mut malformed = encoded.clone();
            malformed[at] = 255;
            assert!(decode::<ObserveOutput>(&malformed).is_err());
            assert!(observe_reply_numbers(&malformed).is_err());
        }
    }
    let oversized = vec![255; 1_000_001];
    let body = OutputWithoutMetricsMessageArgs {
        caller_len: 0,
        tail: &oversized,
    }
    .encode()
    .unwrap();
    let packet = ObserveOutputMessageArgs {
        has_metrics: false,
        output: &body,
    }
    .encode()
    .unwrap();
    assert!(decode::<ObserveOutput>(&packet).is_err());
    assert!(observe_reply_numbers(&packet).is_err());
    let value = DispatchOutput {
        result: Err(DispatchError::Rechain(LibraryError::PayloadEncodingFailed(
            "reason".into(),
        ))),
        caller: Principal::anonymous(),
        metrics: None,
    };
    let mut packet = encode(&value).unwrap();
    let at = packet
        .windows(6)
        .position(|bytes| bytes == b"reason")
        .unwrap();
    packet[at] = 255;
    assert!(decode::<DispatchOutput>(&packet).is_err());
    assert!(dispatch_reply_numbers(&packet).is_err());
}

mod golden;

#[test]
fn typed_present_children_preserve_the_existing_parent_byte_caps() {
    for extra in [0, 1] {
        let mut command = command();
        command.run =
            Nat::from_le_bytes(vec![255; 1_000_000 - CommandMessage::FIXED_LEN + extra]).unwrap();
        command.job = 0u64.into();
        command.units = 0u64.into();
        command.topic.clear();
        command.metadata = Metadata {
            memo: None,
            created_at_time: None,
            expire_at: None,
        };
        assert_eq!(encode(&command).unwrap().len(), 1_000_000 + extra);
        assert_eq!(
            encode_command_option(&Some(command.as_ref())).is_ok(),
            extra == 0
        );
        let action = Action {
            caller: Principal::anonymous(),
            timestamp: 0i64.into(),
            command: Some(command),
        };
        assert_eq!(encode(&action).is_ok(), extra == 0);
        if extra != 0 {
            let args = ActionWithCommandMessageArgs {
                caller: codec::principal(action.caller),
                negative: false,
                timestamp: &[],
                has_command: true,
                command: command_args(action.command.as_ref().unwrap().as_ref()),
            };
            let mut output = [0xaa; 64];
            assert_eq!(
                args.encode_into(&mut output),
                Err(cdk_rsx::tripwire::Error::Limit)
            );
            assert_eq!(output, [0xaa; 64]);
        }
    }
    // A field-sized error still exceeds the existing whole reply-value cap.
    let error = DispatchError::Rechain(LibraryError::PayloadEncodingFailed(
        "x".repeat(1_000_000 - DispatchErrorMessage::FIXED_LEN),
    ));
    assert_eq!(error_args(&error).encoded_len().unwrap(), 1_000_000);
    let oversized = DispatchOutput {
        result: Err(error),
        caller: Principal::management_canister(),
        metrics: None,
    };
    assert!(encode(&oversized).is_err());
}
