//! Independent ordinary-integer proximity oracle and staged GC fixtures.
//!
//! This oracle uses signed coordinate subtraction and absolute value, not the
//! compiler's five-bit subtraction, power-of-two bounds or circuit helpers.

use cdk_rsx_crypto_private_los::{Lit, Op, PROXIMITY_1, PROXIMITY_2, PROXIMITY_4, Program};

fn programs() -> [(&'static Program, u8); 3] {
    [(&PROXIMITY_1, 1), (&PROXIMITY_2, 2), (&PROXIMITY_4, 4)]
}

fn xy(x: u8, y: u8) -> u8 {
    assert!(x < 16 && y < 16);
    x | (y << 4)
}

fn close(alice: u8, bob: u8, radius: u8) -> bool {
    let ax = i16::from(alice % 16);
    let ay = i16::from(alice / 16);
    let bx = i16::from(bob % 16);
    let by = i16::from(bob / 16);
    (ax - bx).abs() <= i16::from(radius) && (ay - by).abs() <= i16::from(radius)
}

fn lit_value(lit: Lit, wires: &[bool]) -> bool {
    wires[lit.wire()] ^ lit.inverted()
}

// Test-only public circuit evaluation also runs without fixture label selection.
fn evaluate_plain(program: &Program, alice: u8, bob: u8, wires: &mut [bool]) -> bool {
    wires.fill(false);
    for bit in 0..8 {
        wires[1 + bit] = (alice >> bit) & 1 != 0;
        wires[9 + bit] = (bob >> bit) & 1 != 0;
    }
    for (index, gate) in program.gates.iter().enumerate() {
        let a = lit_value(gate.a, wires);
        let b = lit_value(gate.b, wires);
        wires[program.first_gate_wire() + index] = match gate.op {
            Op::Xor => a ^ b,
            Op::And => a & b,
        };
    }
    lit_value(program.output, wires)
}

#[test]
fn proximity_contracts_have_exact_names_inputs_costs_and_no_walls() {
    for ((program, radius), xor_count) in programs().into_iter().zip([32, 32, 28]) {
        assert_eq!(
            program.name,
            format!("private_proximity_2d/radius-{radius}")
        );
        assert!(program.walls.is_empty());
        assert_eq!(program.declared_alice_inputs, 8);
        assert_eq!(program.declared_bob_inputs, 8);
        assert_eq!(program.used_alice_inputs, &[0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(program.used_bob_inputs, &[0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(program.and_count, 17);
        assert_eq!(program.xor_count, xor_count);
        assert_eq!(program.and_depth, 8);
        assert!(!program.needs_constant);
        assert_eq!(program.logical_ot_count(), 8);
        assert_eq!(program.random_material_bytes(), 272);
        assert_eq!(program.request_payload_bytes(), 672);
        assert_eq!(program.request_frame_bytes(), 756);
        // One request frame plus the existing 100-byte output frame.
        assert_eq!(program.request_frame_bytes() + 100, 856);

        let first_gate = program.first_gate_wire();
        assert_eq!(
            program.wire_count as usize,
            first_gate + program.gates.len()
        );
        let mut depths = vec![0; program.wire_count as usize];
        let mut counts = (0, 0);
        let mut last_schedule = (0, false);
        for (index, gate) in program.gates.iter().enumerate() {
            let output = first_gate + index;
            assert!(gate.a.wire() < output && gate.b.wire() < output);
            let and = matches!(gate.op, Op::And);
            let depth = depths[gate.a.wire()].max(depths[gate.b.wire()]) + u32::from(and);
            let schedule = (depth, !and);
            assert!(schedule >= last_schedule);
            depths[output] = depth;
            last_schedule = schedule;
            if and {
                counts.0 += 1;
            } else {
                counts.1 += 1;
            }
        }
        assert_eq!(counts, (program.and_count, program.xor_count));
        assert_eq!(depths[program.output.wire()], program.and_depth);
        let mut live = vec![false; program.wire_count as usize];
        let mut pending = vec![program.output.wire()];
        while let Some(wire) = pending.pop() {
            if live[wire] {
                continue;
            }
            live[wire] = true;
            if wire >= first_gate {
                let gate = &program.gates[wire - first_gate];
                pending.extend([gate.a.wire(), gate.b.wire()]);
            }
        }
        assert!(!live[0], "no constant label");
        assert!(live[1..].iter().all(|&bit| bit), "no dead inputs or gates");
    }
}

#[test]
fn exhaustive_position_pairs_match_independent_integer_arithmetic() {
    for ((program, radius), expected_count) in programs().into_iter().zip([2116, 5476, 15376]) {
        let mut wires = vec![false; program.wire_count as usize];
        let mut positive_count = 0;
        for alice in 0..=255u8 {
            for bob in 0..=255u8 {
                let expected = close(alice, bob, radius);
                let actual = evaluate_plain(program, alice, bob, &mut wires);
                assert_eq!(
                    actual, expected,
                    "{} Alice={alice:#04x} Bob={bob:#04x}",
                    program.name
                );
                positive_count += usize::from(actual);
                if alice == bob {
                    assert!(actual);
                }
            }
        }
        assert_eq!(positive_count, expected_count);
    }
}

#[test]
fn square_boundary_is_inclusive_and_grid_distance_does_not_wrap() {
    for (program, radius) in programs() {
        let mut wires = vec![false; program.wire_count as usize];
        for (alice, bob, expected) in [
            (xy(0, 0), xy(radius, radius), true),
            (xy(15, 15), xy(15 - radius, 15 - radius), true),
            (xy(0, 0), xy(radius + 1, 0), false),
            (xy(0, 0), xy(0, radius + 1), false),
            (xy(7, 7), xy(7 + radius, 7 - radius), true),
            (xy(0, 0), xy(15, 0), false),
            (xy(0, 0), xy(0, 15), false),
            (xy(15, 0), xy(0, 15), false),
        ] {
            assert_eq!(evaluate_plain(program, alice, bob, &mut wires), expected);
            assert_eq!(evaluate_plain(program, bob, alice, &mut wires), expected);
        }
    }
}

#[cfg(feature = "fixture-label-selection")]
mod actual_garbling {
    use super::*;
    use cdk_rsx_crypto_private_los::{
        AliceQuery, AliceWorkspace, BobLabels, BobWorkspace, Error, GarbledRequest, GateHasher,
        OutputLabel, PackedBits, PrgSession, RandomMaterial, encode_output_frame_into,
        encode_request_frame_into, evaluate_into, frame, garble_into, parse_output_frame,
        parse_request_frame,
    };

    fn boundary_pairs(radius: u8) -> Vec<(u8, u8)> {
        let mut pairs = std::collections::BTreeSet::new();
        for alice in [0, 0x0f, 0xf0, 0xff] {
            for bob in [0, 0x0f, 0xf0, 0xff] {
                pairs.insert((alice, bob));
            }
        }
        for (ax, ay) in [
            (0, 0),
            (0, 15),
            (15, 0),
            (15, 15),
            (7, 7),
            (8, 8),
            (1, 14),
            (14, 1),
        ] {
            let alice = xy(ax, ay);
            pairs.insert((alice, alice));
            for distance in [radius - 1, radius, radius + 1] {
                let d = i16::from(distance);
                for (dx, dy) in [(d, 0), (0, d), (d, d), (d, -d), (-d, 0), (0, -d), (-d, -d)] {
                    let bx = i16::from(ax) + dx;
                    let by = i16::from(ay) + dy;
                    if (0..16).contains(&bx) && (0..16).contains(&by) {
                        let bob = xy(bx as u8, by as u8);
                        pairs.insert((alice, bob));
                        pairs.insert((bob, alice));
                    }
                }
            }
        }
        // Reproducible input samples only; this is not private PRG material.
        let mut state = 0x9e37_79b9u32;
        for _ in 0..16 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            pairs.insert((state as u8, (state >> 8) as u8));
        }
        pairs.into_iter().collect()
    }

    #[test]
    fn staged_alice_bob_alice_frames_match_integer_boundaries_and_freshness() {
        // Public deterministic test seed; these fixtures protect no secrets.
        let session_id = [0x6b; 32];
        let session = PrgSession::new([0x49; 32], &session_id);
        let alice_hasher = GateHasher::new();
        let bob_hasher = GateHasher::new();
        let mut query_id = 1u64;
        for (program, radius) in programs() {
            let mut material = RandomMaterial::new(program);
            let mut alice_workspace = AliceWorkspace::new(program);
            let mut bob_workspace = BobWorkspace::new(program);
            let mut query = AliceQuery::new(program);
            let mut request = GarbledRequest::new(program);
            let mut bob_labels = BobLabels::new(program);
            let mut output = OutputLabel::new();
            let mut request_bytes = vec![0; program.request_frame_bytes()];
            let mut reply_bytes = [0; 100];
            let mut previous_payload = None;
            let mut previous_reply = None;
            let mut saw_close = false;
            let mut saw_far = false;
            let repeated = (xy(7, 7), xy(7 + radius, 7 + radius));
            for (alice, bob) in [repeated, repeated]
                .into_iter()
                .chain(boundary_pairs(radius))
            {
                #[cfg(feature = "instrumentation")]
                {
                    alice_hasher.reset_counts();
                    bob_hasher.reset_counts();
                }
                material.fill(&session, query_id).unwrap();
                assert_eq!(
                    material.fill(&session, query_id + 1),
                    Err(Error::MaterialUnavailable)
                );
                garble_into(
                    program,
                    &alice_hasher,
                    &mut material,
                    PackedBits::from_byte(&alice),
                    &mut alice_workspace,
                    &mut query,
                    &mut request,
                )
                .unwrap();
                assert!(!material.is_ready());
                assert!(query.is_pending());
                let sender = query.ot_sender_inputs().unwrap();
                assert_eq!(sender.input_indices(), &[0, 1, 2, 3, 4, 5, 6, 7]);
                assert_eq!(sender.len(), 8);
                // This is local fixture selection, not an OT implementation.
                query
                    .fixture_select_bob(PackedBits::from_byte(&bob), &mut bob_labels)
                    .unwrap();
                assert_eq!(request.alice_labels().len(), 8);
                assert_eq!(request.tables().len(), 17);
                assert!(request.constant_label().is_none());
                let request_header = frame::Header {
                    // Fixture-only distinct program bindings. A real peer must
                    // authenticate its exact application/program descriptor.
                    suite_id: [radius; 32],
                    session_id,
                    query_id,
                    phase: frame::Phase::GarbledInputs,
                    direction: frame::Direction::AliceToBob,
                    sequence: 0,
                    payload_length: program.request_payload_bytes() as u32,
                };
                encode_request_frame_into(program, &request, &request_header, &mut request_bytes)
                    .unwrap();
                let parsed = parse_request_frame(program, &request_bytes, &request_header).unwrap();
                evaluate_into(
                    program,
                    &bob_hasher,
                    &parsed,
                    &bob_labels,
                    &mut bob_workspace,
                    &mut output,
                )
                .unwrap();
                #[cfg(feature = "instrumentation")]
                {
                    let alice_counts = alice_hasher.counts();
                    let bob_counts = bob_hasher.counts();
                    assert_eq!(alice_counts.hashes, 4 * u64::from(program.and_count));
                    assert_eq!(bob_counts.hashes, 2 * u64::from(program.and_count));
                    assert_eq!(alice_counts.ands, u64::from(program.and_count));
                    assert_eq!(bob_counts.ands, u64::from(program.and_count));
                    assert_eq!(alice_counts.xors, u64::from(program.xor_count));
                    assert_eq!(bob_counts.xors, u64::from(program.xor_count));
                }
                let reply_header = frame::Header {
                    phase: frame::Phase::Output,
                    direction: frame::Direction::BobToAlice,
                    sequence: 1,
                    payload_length: 16,
                    ..request_header
                };
                encode_output_frame_into(&output, &reply_header, &mut reply_bytes).unwrap();
                let returned = parse_output_frame(&reply_bytes, &reply_header).unwrap();
                let actual = query.decode(returned).unwrap();
                assert_eq!(
                    actual,
                    close(alice, bob, radius),
                    "{} Alice={alice:#04x} Bob={bob:#04x}",
                    program.name
                );
                saw_close |= actual;
                saw_far |= !actual;
                assert!(!query.is_pending());
                assert_eq!(query.ot_sender_inputs().err(), Some(Error::QueryConsumed));
                assert_eq!(query.decode(returned), Err(Error::QueryConsumed));
                assert_eq!(
                    garble_into(
                        program,
                        &alice_hasher,
                        &mut material,
                        PackedBits::from_byte(&alice),
                        &mut alice_workspace,
                        &mut query,
                        &mut request
                    ),
                    Err(Error::MaterialUnavailable)
                );
                // Compare payloads, not query IDs in the frame headers. The
                // first two queries even have identical private inputs.
                if let Some(previous) = &previous_payload {
                    assert_ne!(&request_bytes[84..], previous);
                }
                if let Some(previous) = &previous_reply {
                    assert_ne!(&reply_bytes[84..], previous);
                }
                previous_payload = Some(request_bytes[84..].to_vec());
                previous_reply = Some(reply_bytes[84..].to_vec());
                query_id += 1;
            }
            assert!(saw_close && saw_far);
        }
    }

    #[test]
    fn rejecting_a_changed_proximity_output_consumes_the_private_map() {
        let session = PrgSession::new([0x81; 32], &[0x13; 32]);
        let hasher = GateHasher::new();
        for (program, radius) in programs() {
            let mut material = RandomMaterial::new(program);
            let mut alice_workspace = AliceWorkspace::new(program);
            let mut bob_workspace = BobWorkspace::new(program);
            let mut query = AliceQuery::new(program);
            let mut request = GarbledRequest::new(program);
            let mut bob_labels = BobLabels::new(program);
            let mut output = OutputLabel::new();
            material.fill(&session, u64::from(radius)).unwrap();
            garble_into(
                program,
                &hasher,
                &mut material,
                PackedBits::from_byte(&0),
                &mut alice_workspace,
                &mut query,
                &mut request,
            )
            .unwrap();
            query
                .fixture_select_bob(PackedBits::from_byte(&0), &mut bob_labels)
                .unwrap();
            evaluate_into(
                program,
                &hasher,
                &request,
                &bob_labels,
                &mut bob_workspace,
                &mut output,
            )
            .unwrap();
            let mut changed = *output.as_label();
            changed[7] ^= 0x80;
            assert_eq!(query.decode(&changed), Err(Error::InvalidOutput));
            assert_eq!(query.decode(output.as_label()), Err(Error::QueryConsumed));
            assert!(!query.is_pending());
        }
    }
}
