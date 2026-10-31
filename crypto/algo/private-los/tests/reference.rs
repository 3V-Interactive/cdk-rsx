//! Independent geometry oracle and circuit fixtures.
//!
//! The oracle deliberately does not use the compiler's reduced orientation,
//! straddle predicates, bit arithmetic, or circuit helpers. All points use
//! doubled coordinates and ordinary signed i64 segment intersection.

#[cfg(feature = "fixture-label-selection")]
use cdk_rsx_crypto_private_los::PackedBits;
use cdk_rsx_crypto_private_los::{
    Lit, MAP_0, MAP_4, MAP_16, MAP_64, Op, Program, SELECTOR_256, Wall,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Point {
    x: i64,
    y: i64,
}

fn centre(position: u8) -> Point {
    Point {
        x: 2 * i64::from(position & 15) + 1,
        y: 2 * i64::from(position >> 4) + 1,
    }
}

fn vertex(x: u8, y: u8) -> Point {
    Point {
        x: 2 * i64::from(x),
        y: 2 * i64::from(y),
    }
}

fn orientation(a: Point, b: Point, c: Point) -> i64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn on_segment(a: Point, b: Point, p: Point) -> bool {
    orientation(a, b, p) == 0
        && (a.x.min(b.x)..=a.x.max(b.x)).contains(&p.x)
        && (a.y.min(b.y)..=a.y.max(b.y)).contains(&p.y)
}

fn opposite(a: i64, b: i64) -> bool {
    (a < 0 && b > 0) || (a > 0 && b < 0)
}

fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    let abc = orientation(a, b, c);
    let abd = orientation(a, b, d);
    let cda = orientation(c, d, a);
    let cdb = orientation(c, d, b);
    (opposite(abc, abd) && opposite(cda, cdb))
        || (abc == 0 && on_segment(a, b, c))
        || (abd == 0 && on_segment(a, b, d))
        || (cda == 0 && on_segment(c, d, a))
        || (cdb == 0 && on_segment(c, d, b))
}

fn visible(walls: &[Wall], alice: u8, bob: u8) -> bool {
    let a = centre(alice);
    let b = centre(bob);
    !walls
        .iter()
        .any(|wall| intersects(a, b, vertex(wall.x1, wall.y1), vertex(wall.x2, wall.y2)))
}

fn maps() -> [&'static Program; 4] {
    [&MAP_0, &MAP_4, &MAP_16, &MAP_64]
}

fn xy(x: u8, y: u8) -> u8 {
    x | (y << 4)
}

#[test]
fn independent_closed_segment_predicate_boundaries() {
    let p = |x, y| Point { x, y };
    // Proper crossing, shared endpoint, collinear overlap, isolated point,
    // disjoint collinear segments, and a parallel non-collinear segment.
    for (a, b, c, d, expected) in [
        (p(1, 1), p(31, 31), p(16, 0), p(16, 32), true),
        (p(1, 1), p(31, 31), p(16, 16), p(16, 18), true),
        (p(0, 0), p(10, 0), p(5, 0), p(20, 0), true),
        (p(5, 0), p(5, 0), p(0, 0), p(10, 0), true),
        (p(0, 0), p(10, 0), p(11, 0), p(20, 0), false),
        (p(1, 1), p(1, 31), p(16, 0), p(16, 32), false),
    ] {
        assert_eq!(intersects(a, b, c, d), expected);
        assert_eq!(intersects(b, a, c, d), expected);
        assert_eq!(intersects(c, d, a, b), expected);
        assert_eq!(intersects(a, b, d, c), expected);
    }
}

#[test]
fn position_encoding_and_wall_endpoint_semantics() {
    assert_eq!(centre(0), Point { x: 1, y: 1 });
    assert_eq!(centre(0xff), Point { x: 31, y: 31 });
    assert_eq!(centre(0x0f), Point { x: 31, y: 1 });
    assert_eq!(centre(0xf0), Point { x: 1, y: 31 });
    let vertical = [Wall {
        x1: 8,
        y1: 8,
        x2: 8,
        y2: 10,
    }];
    assert!(!visible(&vertical, xy(7, 7), xy(8, 8)), "endpoint touch");
    assert!(!visible(&vertical, xy(7, 8), xy(8, 8)), "proper crossing");
    assert!(
        visible(&vertical, xy(7, 6), xy(8, 7)),
        "supporting-line crossing outside wall"
    );
    assert!(visible(&vertical, xy(7, 0), xy(7, 15)), "parallel");
    assert!(!visible(&vertical, 0, 255), "extreme diagonal endpoint");
    let horizontal = [Wall {
        x1: 8,
        y1: 8,
        x2: 10,
        y2: 8,
    }];
    assert!(
        !visible(&horizontal, xy(7, 7), xy(8, 8)),
        "horizontal endpoint touch"
    );
    for position in 0..=255 {
        assert!(visible(&vertical, position, position));
        assert!(visible(&horizontal, position, position));
    }
}

#[test]
fn public_maps_have_exact_nonduplicate_interior_geometry() {
    for (program, count) in maps().into_iter().zip([0, 4, 16, 64]) {
        assert_eq!(program.walls.len(), count, "{}", program.name);
        let mut normalized = std::collections::BTreeSet::new();
        for wall in program.walls {
            assert!(
                [wall.x1, wall.y1, wall.x2, wall.y2]
                    .into_iter()
                    .all(|v| v <= 16)
            );
            assert_ne!((wall.x1, wall.y1), (wall.x2, wall.y2));
            assert!(wall.x1 == wall.x2 || wall.y1 == wall.y2);
            // A wall wholly on the outer boundary can never block a pair of
            // tile centres and must not inflate the advertised workload.
            assert!(!(wall.x1 == wall.x2 && (wall.x1 == 0 || wall.x1 == 16)));
            assert!(!(wall.y1 == wall.y2 && (wall.y1 == 0 || wall.y1 == 16)));
            let a = (wall.x1, wall.y1);
            let b = (wall.x2, wall.y2);
            assert!(
                normalized.insert((a.min(b), a.max(b))),
                "duplicate in {}",
                program.name
            );
        }
    }
}

fn lit_wire(lit: Lit) -> usize {
    (lit.0 >> 1) as usize
}

#[test]
fn generated_programs_are_live_topological_and_depth_scheduled() {
    for program in maps().into_iter().chain([&SELECTOR_256]) {
        let first_gate = 1
            + usize::from(program.declared_alice_inputs)
            + usize::from(program.declared_bob_inputs);
        assert_eq!(
            program.wire_count as usize,
            first_gate + program.gates.len()
        );
        let mut depths = vec![0usize; program.wire_count as usize];
        let mut max_and_depth = 0;
        let mut and_count = 0;
        let mut xor_count = 0;
        let mut last_schedule = (0, false);
        for (index, gate) in program.gates.iter().enumerate() {
            let output = first_gate + index;
            let a = lit_wire(gate.a);
            let b = lit_wire(gate.b);
            assert!(
                a < output && b < output,
                "dependency order: {} gate {index}",
                program.name
            );
            let depth = depths[a].max(depths[b]) + usize::from(matches!(gate.op, Op::And));
            let schedule = (depth, matches!(gate.op, Op::Xor));
            assert!(
                schedule >= last_schedule,
                "depth schedule: {} gate {index}",
                program.name
            );
            last_schedule = schedule;
            depths[output] = depth;
            match gate.op {
                Op::And => {
                    and_count += 1;
                    max_and_depth = max_and_depth.max(depth);
                }
                Op::Xor => xor_count += 1,
            }
        }
        assert_eq!(program.and_count as usize, and_count);
        assert_eq!(program.xor_count as usize, xor_count);
        assert_eq!(program.and_depth as usize, max_and_depth);
        let mut live = vec![false; program.wire_count as usize];
        let mut pending = vec![lit_wire(program.output)];
        while let Some(wire) = pending.pop() {
            if live[wire] {
                continue;
            }
            live[wire] = true;
            if wire >= first_gate {
                let gate = &program.gates[wire - first_gate];
                pending.push(lit_wire(gate.a));
                pending.push(lit_wire(gate.b));
            }
        }
        assert!(
            live[first_gate..].iter().all(|&v| v),
            "dead gate in {}",
            program.name
        );
        assert_eq!(program.needs_constant, live[0]);
        let alice: Vec<u16> = (0..program.declared_alice_inputs)
            .filter(|&i| live[1 + usize::from(i)])
            .collect();
        let bob: Vec<u16> = (0..program.declared_bob_inputs)
            .filter(|&i| live[1 + usize::from(program.declared_alice_inputs + i)])
            .collect();
        assert_eq!(
            program.used_alice_inputs, alice,
            "Alice liveness: {}",
            program.name
        );
        assert_eq!(
            program.used_bob_inputs, bob,
            "Bob liveness: {}",
            program.name
        );
    }
    assert_eq!(SELECTOR_256.declared_alice_inputs, 256);
    assert_eq!(SELECTOR_256.declared_bob_inputs, 8);
    assert_eq!(SELECTOR_256.and_count, 255);
    assert_eq!(SELECTOR_256.xor_count, 510);
    assert_eq!(MAP_0.and_count, 0);
    assert_eq!(MAP_0.xor_count, 0);
    assert!(MAP_0.used_alice_inputs.is_empty());
    assert!(
        MAP_0.used_bob_inputs.is_empty(),
        "zero logical chosen OTs for constant true"
    );
    assert!(MAP_0.needs_constant);
    assert_eq!(MAP_0.output.0, 1, "complemented false wire");
    assert_eq!(MAP_0.logical_ot_count(), 0);
    assert_eq!(MAP_0.request_payload_bytes(), 16);
    assert_eq!(MAP_0.request_frame_bytes(), 100);
    assert_eq!(
        MAP_0.random_material_bytes(),
        32,
        "delta plus constant-false seed label"
    );
}

#[test]
#[cfg(feature = "fixture-label-selection")]
fn exhaustive_plaintext_circuits_match_independent_geometry() {
    for program in maps() {
        assert_eq!(program.declared_alice_inputs, 8);
        assert_eq!(program.declared_bob_inputs, 8);
        let mut workspace = vec![false; program.wire_count as usize];
        let mut clear_count = 0usize;
        for alice in 0..=255u8 {
            for bob in 0..=255u8 {
                let expected = visible(program.walls, alice, bob);
                let actual = program
                    .evaluate_plain(
                        PackedBits::from_byte(&alice),
                        PackedBits::from_byte(&bob),
                        &mut workspace,
                    )
                    .unwrap();
                assert_eq!(
                    actual, expected,
                    "{} Alice={alice:#04x} Bob={bob:#04x}",
                    program.name
                );
                clear_count += usize::from(expected);
                if alice == bob {
                    assert!(actual, "identical positions must be visible");
                }
            }
        }
        if program.walls.is_empty() {
            assert_eq!(clear_count, 65_536);
        } else {
            assert!(
                clear_count > 256 && clear_count < 65_536,
                "nontrivial map {}",
                program.name
            );
        }
    }
}

#[test]
#[cfg(feature = "fixture-label-selection")]
fn synthetic_selector_is_only_an_arbitrary_boolean_lookup_kernel() {
    let mut workspace = vec![false; SELECTOR_256.wire_count as usize];
    // Deliberately arbitrary synthetic patterns, never a LOS visibility mask.
    for pattern in 0..4u8 {
        let mut bits = [0u8; 32];
        for index in 0..256usize {
            let value = match pattern {
                0 => false,
                1 => true,
                2 => index % 3 == 0,
                _ => index.count_ones() % 2 == 1,
            };
            bits[index / 8] |= u8::from(value) << (index % 8);
        }
        for index in 0..=255u8 {
            let actual = SELECTOR_256
                .evaluate_plain(
                    PackedBits::new(&bits, 256).unwrap(),
                    PackedBits::from_byte(&index),
                    &mut workspace,
                )
                .unwrap();
            assert_eq!(
                actual,
                (bits[usize::from(index) / 8] >> (index % 8)) & 1 == 1
            );
        }
    }
}

#[cfg(feature = "fixture-label-selection")]
mod actual_garbling {
    use super::*;
    use cdk_rsx_crypto_private_los::{
        AliceQuery, AliceWorkspace, BobLabels, BobWorkspace, Error, GarbledRequest, GateHasher,
        OutputLabel, PrgSession, RandomMaterial, RequestView, encode_output_frame_into,
        encode_output_into, encode_request_frame_into, encode_request_into, evaluate_into, frame,
        garble_into, parse_output, parse_output_frame, parse_request_frame,
    };

    fn boundary_pairs(program: &Program) -> Vec<(u8, u8)> {
        let mut pairs = std::collections::BTreeSet::new();
        for a in [0, 0x0f, 0xf0, 0xff] {
            for b in [0, 0x0f, 0xf0, 0xff] {
                pairs.insert((a, b));
            }
        }
        pairs.extend([(0x77, 0x88), (0x78, 0x87), (0x17, 0xe7), (0x71, 0x7e)]);
        // Exercise the first and last wall and both orientations with actual
        // labels. The exhaustive plaintext test covers every wall and pair.
        let mut selected = Vec::new();
        if let Some(wall) = program.walls.first() {
            selected.push(wall);
        }
        if let Some(wall) = program.walls.last() {
            selected.push(wall);
        }
        for vertical in [false, true] {
            if let Some(wall) = program
                .walls
                .iter()
                .find(|wall| (wall.x1 == wall.x2) == vertical)
            {
                selected.push(wall);
            }
        }
        for wall in selected {
            for (x, y) in [(wall.x1, wall.y1), (wall.x2, wall.y2)] {
                if (1..=15).contains(&x) && (1..=15).contains(&y) {
                    // The odd diagonal passes exactly through this even wall
                    // endpoint, so an inclusive intersection must block.
                    let pair = (xy(x - 1, y - 1), xy(x, y));
                    assert!(!visible(program.walls, pair.0, pair.1));
                    pairs.insert(pair);
                    pairs.insert((pair.1, pair.0));
                }
            }
            if wall.x1 == wall.x2 {
                let x = wall.x1;
                let y = wall.y1.min(wall.y2);
                if (1..=15).contains(&x) && y < 16 {
                    pairs.insert((xy(x - 1, y), xy(x, y)));
                    pairs.insert((xy(x - 1, 0), xy(x - 1, 15)));
                }
            } else {
                let x = wall.x1.min(wall.x2);
                let y = wall.y1;
                if (1..=15).contains(&y) && x < 16 {
                    pairs.insert((xy(x, y - 1), xy(x, y)));
                    pairs.insert((xy(0, y - 1), xy(15, y - 1)));
                }
            }
        }
        // Additional reproducible samples are positions only, not private RNG.
        let mut state = 0x6d2b_79f5u32;
        for _ in 0..16 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            pairs.insert((state as u8, (state >> 8) as u8));
        }
        pairs.into_iter().collect()
    }

    #[test]
    fn sampled_actual_gc_and_serialization_match_independent_geometry() {
        // Public deterministic fixture seed. It protects no private inputs.
        let session = PrgSession::new([0x91; 32], &[0x37; 32]);
        let alice_hasher = GateHasher::new();
        let bob_hasher = GateHasher::new();
        let mut query_id = 1u64;
        for program in maps() {
            let mut material = RandomMaterial::new(program);
            let mut alice_workspace = AliceWorkspace::new(program);
            let mut bob_workspace = BobWorkspace::new(program);
            let mut query = AliceQuery::new(program);
            let mut request = GarbledRequest::new(program);
            let mut bob_labels = BobLabels::new(program);
            let mut output = OutputLabel::new();
            let mut payload = vec![0u8; program.request_payload_bytes()];
            let mut previous = None;
            let mut saw_clear = false;
            let mut saw_blocked = false;
            for (alice, bob) in boundary_pairs(program) {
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
                assert_eq!(
                    query.ot_sender_inputs().unwrap().len(),
                    program.logical_ot_count()
                );
                // The constant map needs no local label selection or OT call.
                if !program.used_bob_inputs.is_empty() {
                    query
                        .fixture_select_bob(PackedBits::from_byte(&bob), &mut bob_labels)
                        .unwrap();
                }
                encode_request_into(program, &request, &mut payload).unwrap();
                let parsed = RequestView::parse(program, &payload).unwrap();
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
                    let a = alice_hasher.counts();
                    let b = bob_hasher.counts();
                    assert_eq!(a.hashes, 4 * u64::from(program.and_count));
                    assert_eq!(b.hashes, 2 * u64::from(program.and_count));
                    assert_eq!(a.ands, u64::from(program.and_count));
                    assert_eq!(b.ands, u64::from(program.and_count));
                    assert_eq!(a.xors, u64::from(program.xor_count));
                    assert_eq!(b.xors, u64::from(program.xor_count));
                }
                let mut reply = [0u8; 16];
                encode_output_into(&output, &mut reply).unwrap();
                let expected = visible(program.walls, alice, bob);
                let actual = query.decode(parse_output(&reply).unwrap()).unwrap();
                assert_eq!(
                    actual, expected,
                    "{} Alice={alice:#04x} Bob={bob:#04x}",
                    program.name
                );
                saw_clear |= actual;
                saw_blocked |= !actual;
                assert_eq!(query.decode(&reply), Err(Error::QueryConsumed));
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
                // Fresh query domains must change even the constant circuit's
                // request bytes; a public all-zero label is not a constant.
                if let Some(previous) = previous.as_ref() {
                    assert_ne!(&payload, previous);
                }
                previous = Some(payload.clone());
                query_id += 1;
            }
            assert!(saw_clear);
            assert_eq!(saw_blocked, !program.walls.is_empty());
        }
    }

    #[test]
    fn constant_true_has_one_random_label_and_exact_public_frames() {
        let program = &MAP_0;
        let session = PrgSession::new([0xa3; 32], &[0x5c; 32]);
        let hasher = GateHasher::new();
        let mut material = RandomMaterial::new(program);
        let mut alice_workspace = AliceWorkspace::new(program);
        let mut bob_workspace = BobWorkspace::new(program);
        let mut query = AliceQuery::new(program);
        let mut request = GarbledRequest::new(program);
        let bob_labels = BobLabels::new(program);
        let mut output = OutputLabel::new();
        material.fill(&session, 0).unwrap();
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
        assert!(query.ot_sender_inputs().unwrap().is_empty());
        assert!(request.alice_labels().is_empty());
        assert!(request.tables().is_empty());
        assert!(bob_labels.is_empty());
        assert_ne!(request.constant_label().unwrap(), &[0u8; 16]);
        let header = frame::Header {
            suite_id: [0x24; 32],
            session_id: [0x5c; 32],
            query_id: 0,
            phase: frame::Phase::GarbledInputs,
            direction: frame::Direction::AliceToBob,
            sequence: 0,
            payload_length: 16,
        };
        let mut request_bytes = [0u8; 100];
        encode_request_frame_into(program, &request, &header, &mut request_bytes).unwrap();
        assert_eq!(&request_bytes[84..], request.constant_label().unwrap());
        let parsed = parse_request_frame(program, &request_bytes, &header).unwrap();
        evaluate_into(
            program,
            &hasher,
            &parsed,
            &bob_labels,
            &mut bob_workspace,
            &mut output,
        )
        .unwrap();
        assert_eq!(
            output.as_label(),
            request.constant_label().unwrap(),
            "inversion preserves active bytes"
        );
        let reply_header = frame::Header {
            phase: frame::Phase::Output,
            direction: frame::Direction::BobToAlice,
            sequence: 1,
            ..header
        };
        let mut reply = [0u8; 100];
        encode_output_frame_into(&output, &reply_header, &mut reply).unwrap();
        assert!(
            query
                .decode(parse_output_frame(&reply, &reply_header).unwrap())
                .unwrap()
        );
        assert_eq!(request_bytes.len() + reply.len(), 200);
        let (_, request_payload) = frame::Header::parse(&request_bytes).unwrap();
        let (_, reply_payload) = frame::Header::parse(&reply).unwrap();
        assert_eq!(request_payload.len() + reply_payload.len(), 32);
    }
}
