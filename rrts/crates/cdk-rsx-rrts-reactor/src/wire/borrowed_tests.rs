
    use super::*;
    use crate::wire::{Origin, Outcome, PAYLOAD_LIMITS, RECEIVE_METHOD_ID, Segment, WIRE_VERSION};
    fn batch() -> Batch {
        let origin = Origin {
            caller: Principal::from_slice(&[1]),
            issuer: Principal::from_slice(&[2]),
            operation: vec![3, 4],
        };
        let payloads = [
            Payload::Request {
                id: 7,
                route: "é.route".into(),
                body: vec![0, 255, 1],
                expires_at: Some(u64::MAX),
            },
            Payload::Request {
                id: 8,
                route: String::new(),
                body: vec![],
                expires_at: None,
            },
            Payload::Response {
                id: 7,
                route: "é.route".into(),
                outcome: Outcome::Reply(vec![5; 32769]),
            },
            Payload::Response {
                id: 8,
                route: String::new(),
                outcome: Outcome::Expired,
            },
            Payload::Notify {
                route: "notify".into(),
                body: vec![6, 7],
            },
            Payload::Event {
                id: u64::MAX,
                body: vec![8, 9],
            },
        ];
        Batch {
            version: WIRE_VERSION,
            segments: vec![Segment {
                priority: Priority::Maintenance,
                frames: payloads
                    .into_iter()
                    .enumerate()
                    .map(|(n, payload)| Frame {
                        sequence: n as u64 + 1,
                        origin: origin.clone(),
                        required_reader: 2,
                        payload,
                    })
                    .collect(),
            }],
        }
    }
    fn within(raw: &[u8], field: &[u8]) {
        if field.is_empty() {
            return;
        }
        assert!(
            (raw.as_ptr() as usize..raw.as_ptr() as usize + raw.len())
                .contains(&(field.as_ptr() as usize))
        );
        assert!((field.as_ptr() as usize + field.len()) <= raw.as_ptr() as usize + raw.len());
    }
    #[test]
    fn every_payload_matches_producer_bytes_and_borrows_only_the_argument() {
        let owned = batch();
        let raw = cdk_rsx::wire::encode_request(RECEIVE_METHOD_ID, &owned, PAYLOAD_LIMITS).unwrap();
        let borrowed: BatchRef<'_> =
            cdk_rsx::wire::decode_request(RECEIVE_METHOD_ID, &raw, PAYLOAD_LIMITS).unwrap();
        assert_eq!(
            cdk_rsx::wire::encode_request(RECEIVE_METHOD_ID, &borrowed, PAYLOAD_LIMITS).unwrap(),
            raw
        );
        for (reference, owned) in borrowed.segments[0]
            .frames
            .iter()
            .zip(&owned.segments[0].frames)
        {
            assert_eq!(reference.wire_bound(), owned.wire_bound());
            within(&raw, reference.origin.operation);
            match reference.payload {
                PayloadRef::Request { route, body, .. } | PayloadRef::Notify { route, body } => {
                    within(&raw, route.as_bytes());
                    within(&raw, body);
                }
                PayloadRef::Response { route, outcome, .. } => {
                    within(&raw, route.as_bytes());
                    if let OutcomeRef::Reply(body) = outcome {
                        within(&raw, body);
                    }
                }
                PayloadRef::Event { body, .. } => within(&raw, body),
            }
        }
        assert_eq!(
            cdk_rsx::wire::encode_request(
                RECEIVE_METHOD_ID,
                &BatchRef::from(&owned),
                PAYLOAD_LIMITS
            )
            .unwrap(),
            raw
        );
    }
    #[test]
    fn borrowed_batch_still_rejects_framing_truncation_trailing_and_zero_budgets() {
        let raw =
            cdk_rsx::wire::encode_request(RECEIVE_METHOD_ID, &batch(), PAYLOAD_LIMITS).unwrap();
        assert!(
            cdk_rsx::wire::decode_response::<BatchRef<'_>>(RECEIVE_METHOD_ID, &raw, PAYLOAD_LIMITS)
                .is_err()
        );
        assert!(
            cdk_rsx::wire::decode_request::<BatchRef<'_>>(
                RECEIVE_METHOD_ID + 1,
                &raw,
                PAYLOAD_LIMITS
            )
            .is_err()
        );
        for end in [0, 10, 11, raw.len() - 1] {
            assert!(
                cdk_rsx::wire::decode_request::<BatchRef<'_>>(
                    RECEIVE_METHOD_ID,
                    &raw[..end],
                    PAYLOAD_LIMITS
                )
                .is_err()
            );
        }
        let mut trailing = raw.clone();
        trailing.push(0);
        assert!(
            cdk_rsx::wire::decode_request::<BatchRef<'_>>(
                RECEIVE_METHOD_ID,
                &trailing,
                PAYLOAD_LIMITS
            )
            .is_err()
        );
        for refused in [
            cdk_rsx::wire::Limits {
                allocation: 0,
                ..PAYLOAD_LIMITS
            },
            cdk_rsx::wire::Limits {
                nodes: 0,
                ..PAYLOAD_LIMITS
            },
            cdk_rsx::wire::Limits {
                depth: 0,
                ..PAYLOAD_LIMITS
            },
        ] {
            assert!(
                cdk_rsx::wire::decode_request::<BatchRef<'_>>(RECEIVE_METHOD_ID, &raw, refused)
                    .is_err()
            );
        }
    }
