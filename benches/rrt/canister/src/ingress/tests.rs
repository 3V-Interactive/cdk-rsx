use super::*;
use crate::api;
use cdk_rsx::{
    Principal,
    tripwire::{Error as SourceError, Source},
    wire::Nat,
};
use std::cell::RefCell;

struct Spy<'a> {
    bytes: &'a [u8],
    reads: RefCell<Vec<(usize, usize)>>,
    fail_at: Option<usize>,
}
impl<'a> Spy<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            reads: RefCell::new(Vec::new()),
            fail_at: None,
        }
    }
}
impl Source for Spy<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(
        &self,
        offset: usize,
        destination: &mut [u8],
    ) -> std::result::Result<(), SourceError> {
        self.reads.borrow_mut().push((offset, destination.len()));
        if self.fail_at == Some(offset) {
            return Err(SourceError::Source);
        }
        let end = offset
            .checked_add(destination.len())
            .ok_or(SourceError::Bounds)?;
        destination.copy_from_slice(self.bytes.get(offset..end).ok_or(SourceError::Bounds)?);
        Ok(())
    }
}

#[cdk_rsx::tripwire::message]
struct NaturalPacket {
    magnitude: Bytes<2097152>,
}

// The frozen producer/consumer recipe is an oracle only. Production ingress
// never materializes these transient Nat owners.
fn reference_nat(view: BytesView<'_, 2097152>) -> Result<Nat> {
    codec::nat(view.read_in(std::alloc::Global)?)
}
fn reference_request(packet: StartPacket<'_>) -> Result<(Workflow, admissions::Input)> {
    let workflow = match packet.workflow() {
        0 => Workflow::Local,
        1 => Workflow::Parallel,
        2 => Workflow::Sequence,
        3 => Workflow::Scheduled,
        4 => Workflow::Child,
        5 => Workflow::Fanout,
        6 => Workflow::Relay,
        _ => return Err(Error::Codec("ingress workflow")),
    };
    Ok((
        workflow,
        api::Start {
            run: reference_nat(packet.run()?)?,
            job: reference_nat(packet.job()?)?,
            left: cdk_rsx::wire::evolve::Fixed(codec::read_principal(packet.left())?),
            right: cdk_rsx::wire::evolve::Fixed(codec::read_principal(packet.right())?),
            child: cdk_rsx::wire::evolve::Fixed(codec::read_principal(packet.child())?),
            units: reference_nat(packet.units()?)?,
            delay_millis: reference_nat(packet.delay_millis()?)?,
        }
        .into(),
    ))
}
fn packet(magnitudes: [&[u8]; 4]) -> StartPacketArgs<'_> {
    StartPacketArgs {
        workflow: 0,
        run: magnitudes[0],
        job: magnitudes[1],
        left: codec::principal(Principal::anonymous()),
        right: codec::principal(Principal::anonymous()),
        child: codec::principal(Principal::anonymous()),
        units: magnitudes[2],
        delay_millis: magnitudes[3],
    }
}
fn compare_request(bytes: &[u8]) -> Result<(Workflow, admissions::Input)> {
    let selected = StartPacket::with_slice(bytes, 2 * 1024 * 1024, request).unwrap();
    let reference = StartPacket::with_slice(bytes, 2 * 1024 * 1024, reference_request).unwrap();
    assert_eq!(selected, reference);
    selected
}

#[test]
fn natural_normalization_preserves_the_complete_canonical_domain() {
    let cases = [
        vec![],
        vec![1],
        vec![255],
        vec![0, 1],
        vec![255; 8],
        vec![0; 8],
        vec![0],
        vec![1, 0],
        vec![255; 9],
        vec![0; 9],
        vec![255; 256],
        vec![255; 4096],
    ];
    for magnitude in cases {
        let selected_source = Spy::new(&magnitude);
        let selected =
            NaturalPacket::with_source(
                &selected_source,
                2097152,
                |packet| nat(packet.magnitude()?),
            )
            .unwrap();
        let reference_source = Spy::new(&magnitude);
        let reference = NaturalPacket::with_source(&reference_source, 2097152, |packet| {
            reference_nat(packet.magnitude()?).map(|value| value.try_to_u64())
        })
        .unwrap();
        assert_eq!(selected, reference, "magnitude length {}", magnitude.len());
        let expected_reads = match magnitude.len() {
            0 => vec![],
            length @ 1..=8 => vec![(0, length)],
            length => vec![(length - 1, 1)],
        };
        assert_eq!(*selected_source.reads.borrow(), expected_reads);
    }
}

#[test]
fn selected_source_errors_and_argument_limits_still_reject_before_admission() {
    for magnitude in [vec![1], vec![255; 8], vec![255; 9]] {
        let mut source = Spy::new(&magnitude);
        source.fail_at = Some(if magnitude.len() > 8 {
            magnitude.len() - 1
        } else {
            0
        });
        let result =
            NaturalPacket::with_source(&source, 2097152, |packet| nat(packet.magnitude()?))
                .unwrap();
        assert_eq!(result, Err(Error::Codec("Tripwire field")));
    }
    let bytes = packet([&[1], &[2], &[3], &[4]]).encode().unwrap();
    let source = Spy::new(&bytes);
    assert!(matches!(
        StartPacket::with_source(&source, bytes.len() - 1, request),
        Err(SourceError::Limit)
    ));
    assert!(source.reads.borrow().is_empty());
    let oversized = vec![255; 2097153];
    let source = Spy::new(&oversized);
    let result =
        NaturalPacket::with_source(&source, oversized.len(), |packet| nat(packet.magnitude()?))
            .unwrap();
    assert_eq!(result, Err(Error::Codec("Tripwire field")));
    assert!(source.reads.borrow().is_empty());
    let source = Spy::new(&bytes[..StartPacket::FIXED_LEN - 1]);
    assert!(matches!(
        StartPacket::with_source(&source, 2097152, request),
        Err(SourceError::Truncated)
    ));
    assert!(source.reads.borrow().is_empty());
}

#[test]
fn all_workflows_and_natural_fields_match_the_frozen_request_recipe() {
    for workflow in 0..=6 {
        for magnitude in [&[][..], &[1][..], &[255; 8][..], &[255; 9][..]] {
            for selected in 0..4 {
                let mut magnitudes = [&[1][..], &[2][..], &[3][..], &[4][..]];
                magnitudes[selected] = magnitude;
                let mut args = packet(magnitudes);
                args.workflow = workflow;
                compare_request(&args.encode().unwrap()).unwrap();
            }
        }
    }
    let input = compare_request(&packet([&[1], &[2], &[3], &[4]]).encode().unwrap())
        .unwrap()
        .1;
    assert_eq!(
        (input.run, input.job, input.units, input.delay_millis),
        (Some(1), Some(2), Some(3), Some(4))
    );
}

#[test]
fn overflow_does_not_skip_later_natural_or_principal_validation() {
    let overflow = [255; 9];
    for selected in 0..4 {
        let mut magnitudes = [&overflow[..], &[2][..], &[3][..], &[4][..]];
        magnitudes[selected] = &[0];
        assert_eq!(
            compare_request(&packet(magnitudes).encode().unwrap()),
            Err(Error::Codec("Tripwire Nat"))
        );
    }
    for selected in 0..3 {
        let mut args = packet([&overflow, &[2], &[3], &[4]]);
        match selected {
            0 => args.left[0] = 30,
            1 => args.right[29] = 1,
            2 => args.child[0] = 30,
            _ => unreachable!(),
        }
        assert_eq!(
            compare_request(&args.encode().unwrap()),
            Err(Error::Codec("Tripwire Principal"))
        );
    }
}

#[test]
fn request_source_order_and_first_failure_are_unchanged() {
    assert_eq!(StartPacket::FIXED_LEN, 103);
    let overflow = [255; 9];
    let mut args = packet([&overflow, &[2], &[3], &[0]]);
    args.left[0] = 30;
    let bytes = args.encode().unwrap();
    let source = Spy::new(&bytes);
    let result = StartPacket::with_source(&source, 2097152, request).unwrap();
    assert_eq!(result, Err(Error::Codec("Tripwire Principal")));
    assert_eq!(result, compare_request(&bytes));
    assert_eq!(*source.reads.borrow(), [(0, 103), (111, 1), (112, 1)]);

    args.left = codec::principal(Principal::anonymous());
    let bytes = args.encode().unwrap();
    let source = Spy::new(&bytes);
    assert_eq!(
        StartPacket::with_source(&source, 2097152, request).unwrap(),
        Err(Error::Codec("Tripwire Nat"))
    );
    assert_eq!(
        *source.reads.borrow(),
        [(0, 103), (111, 1), (112, 1), (113, 1), (114, 1)]
    );

    args.workflow = 7;
    let bytes = args.encode().unwrap();
    let source = Spy::new(&bytes);
    assert_eq!(
        StartPacket::with_source(&source, 2097152, request).unwrap(),
        Err(Error::Codec("ingress workflow"))
    );
    assert_eq!(*source.reads.borrow(), [(0, 103)]);
}

fn reference_response(value: api::Admission) -> Vec<u8> {
    let empty = Nat::default();
    let (accepted, receipt, problem) = match &value {
        api::Admission::Ok(id) => (true, id, 0),
        api::Admission::Err(problem) => (false, &empty, problem_tag(problem)),
    };
    AdmissionPacketArgs {
        accepted,
        receipt: receipt.as_le_bytes(),
        problem,
    }
    .encode()
    .unwrap()
}

#[test]
fn stack_reply_matches_every_receipt_width_and_problem_byte() {
    assert_eq!(AdmissionPacket::FIXED_LEN, 2);
    for id in [0, 1, 255, 256, 65535, 65536, u32::MAX as u64, u64::MAX] {
        let reply = response(Ok(id));
        assert_eq!(
            reply.as_ref(),
            reference_response(api::Admission::Ok(id.into()))
        );
        let decoded = AdmissionPacket::with_slice(reply.as_ref(), 10, |packet| {
            assert!(packet.accepted().unwrap());
            assert_eq!(packet.problem(), 0);
            codec::nat(
                packet
                    .receipt()
                    .unwrap()
                    .read_in(std::alloc::Global)
                    .unwrap(),
            )
            .unwrap()
            .try_to_u64()
        })
        .unwrap();
        assert_eq!(decoded, Some(id));
    }
    use cdk_rsx_takt::Problem::*;
    for (tag, problem) in [
        Busy,
        PayloadTooLarge,
        Missing,
        Pending,
        StaleKey,
        NotBlocked,
        UnsafeRetry,
        InvalidEvent,
        DefinitionChanged,
        PendingCalls,
        PendingAddress,
    ]
    .into_iter()
    .enumerate()
    {
        let reply = response(Err(problem.clone()));
        assert_eq!(reply.as_ref(), [0, tag as u8]);
        assert_eq!(
            reply.as_ref(),
            reference_response(api::Admission::Err(problem))
        );
    }
}
