//! Finite Heavy16 Tripwire contracts. Every nested byte value below has its own
//! explicit Tripwire schema; none contains a Serde/Wire serialization.
use crate::wire::*;
#[cfg(not(target_family = "wasm"))]
use cdk_rsx::wire::serde_json;
use cdk_rsx::{
    Principal,
    tripwire::{Builder, Message},
    wire::{Int, Nat},
};
use cdk_rsx_reactor::tripwire_codec::{self as codec, MAX_MESSAGE};
pub use cdk_rsx_reactor::tripwire_codec::{Decode, Encode, decode, encode};
use cdk_rsx_reactor::{Context, Decision};
use cdk_rsx_reactor::{Error, Result};
use std::{borrow::Cow, marker::PhantomData};

pub struct Endpoint<I, O> {
    pub route: &'static str,
    marker: PhantomData<fn(I) -> O>,
}
impl<I, O> Endpoint<I, O> {
    pub const fn new(route: &'static str) -> Self {
        Self {
            route,
            marker: PhantomData,
        }
    }
}
impl<I: Encode, O> Endpoint<I, O> {
    pub fn encode(&self, value: &I) -> Result<Vec<u8>> {
        encode(value)
    }
}
impl<I, O: Decode> Endpoint<I, O> {
    pub fn decode(&self, bytes: &[u8]) -> Result<O> {
        decode(bytes)
    }
}
impl<I: Decode, O: Encode> Endpoint<I, O> {
    pub fn dispatch(
        &self,
        context: Context,
        bytes: &[u8],
        handler: impl FnOnce(Context, I) -> Result<Decision<O>>,
    ) -> Result<Decision<Vec<u8>>> {
        let Ok(input) = decode(bytes) else {
            return Ok(Decision::Blocked);
        };
        Ok(match handler(context, input)? {
            Decision::Reply(value) => Decision::Reply(encode(&value)?),
            Decision::Later => Decision::Later,
            Decision::Blocked => Decision::Blocked,
        })
    }
}

fn kind(value: Kind) -> u8 {
    match value {
        Kind::Open => 0,
        Kind::Reserve => 1,
        Kind::Deliver => 2,
        Kind::Close => 3,
        Kind::Audit => 4,
    }
}
fn read_kind(value: u8) -> Result<Kind> {
    match value {
        0 => Ok(Kind::Open),
        1 => Ok(Kind::Reserve),
        2 => Ok(Kind::Deliver),
        3 => Ok(Kind::Close),
        4 => Ok(Kind::Audit),
        _ => Err(Error::Codec("command kind")),
    }
}
fn read_nat<const N: usize>(view: cdk_rsx::tripwire::BytesView<'_, N>) -> Result<Nat> {
    codec::nat(codec::bytes(view)?)
}
impl Encode for NatRef<'_> {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        codec::encode_magnitude(self.as_le_bytes())
    }
}
fn signed(negative: bool, magnitude: Nat) -> Result<Int> {
    Int::new(negative, magnitude).map_err(|_| Error::Codec("signed magnitude"))
}

#[cdk_rsx::tripwire::message]
struct CommandMessage {
    kind: u8,
    run: Bytes<1_000_000>,
    job: Bytes<1_000_000>,
    units: Bytes<1_000_000>,
    topic: Bytes<256>,
    has_memo: bool,
    memo: Bytes<1_000_000>,
    has_created: bool,
    created: u64,
    has_expiry: bool,
    expiry: u64,
}
impl Encode for Command {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        self.as_ref().tripwire_encode()
    }
}
impl Encode for CommandRef<'_> {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(command_args(*self).encode()?)
    }
}
fn command_args(value: CommandRef<'_>) -> CommandMessageArgs<'_> {
    CommandMessageArgs {
        kind: kind(value.kind),
        run: value.run.as_le_bytes(),
        job: value.job.as_le_bytes(),
        units: value.units.as_le_bytes(),
        topic: value.topic,
        has_memo: value.metadata.memo.is_some(),
        memo: value.metadata.memo.unwrap_or(&[]),
        has_created: value.metadata.created_at_time.is_some(),
        created: value.metadata.created_at_time.unwrap_or(0),
        has_expiry: value.metadata.expire_at.is_some(),
        expiry: value.metadata.expire_at.unwrap_or(0),
    }
}
/// The callback owns no reconstructed command. Every variable field is a slice
/// of the same immutable packet, and its lifetime ends before dispatch returns.
pub(crate) fn with_command<R>(
    input: &[u8],
    consume: impl for<'packet> FnOnce(CommandRef<'packet>) -> Result<R>,
) -> Result<R> {
    CommandMessage::with_slice(input, MAX_MESSAGE, |v| {
        fn magnitude<const N: usize>(
            value: cdk_rsx::tripwire::BytesView<'_, N>,
        ) -> Result<NatRef<'_>> {
            NatRef::from_le_bytes(value.as_slice().ok_or(Error::Codec("Tripwire field"))?)
        }
        let kind = read_kind(v.kind())?;
        let run = magnitude(v.run()?)?;
        let job = magnitude(v.job()?)?;
        let units = magnitude(v.units()?)?;
        let topic = v
            .topic()?
            .as_slice()
            .ok_or(Error::Codec("Tripwire field"))?;
        let memo = if v.has_memo()? {
            Some(v.memo()?.as_slice().ok_or(Error::Codec("Tripwire field"))?)
        } else {
            None
        };
        let created_at_time = if v.has_created()? {
            Some(v.created())
        } else {
            None
        };
        let expire_at = if v.has_expiry()? {
            Some(v.expiry())
        } else {
            None
        };
        consume(CommandRef {
            kind,
            run,
            job,
            units,
            topic,
            metadata: cdk_rsx_rechain::idempotency::MetadataRef {
                memo,
                created_at_time,
                expire_at,
            },
        })
    })?
}
pub(crate) fn dispatch_command<O: Encode>(
    context: Context,
    bytes: &[u8],
    handler: impl for<'packet> FnOnce(Context, CommandRef<'packet>) -> Result<Decision<O>>,
) -> Result<Decision<Vec<u8>>> {
    // A codec rejection blocks the addressed request; handler failures keep their
    // normal storage/error propagation after successful input admission.
    let Ok(decision) = with_command(bytes, |command| Ok(handler(context, command))) else {
        return Ok(Decision::Blocked);
    };
    Ok(match decision? {
        Decision::Reply(value) => Decision::Reply(encode(&value)?),
        Decision::Later => Decision::Later,
        Decision::Blocked => Decision::Blocked,
    })
}
fn read_command(v: CommandMessage<'_>) -> Result<Command> {
    Ok(Command {
        kind: read_kind(v.kind())?,
        run: read_nat(v.run()?)?,
        job: read_nat(v.job()?)?,
        units: read_nat(v.units()?)?,
        topic: codec::bytes(v.topic()?)?,
        metadata: Metadata {
            memo: if v.has_memo()? {
                Some(codec::bytes(v.memo()?)?)
            } else {
                None
            },
            created_at_time: if v.has_created()? {
                Some(v.created())
            } else {
                None
            },
            expire_at: if v.has_expiry()? {
                Some(v.expiry())
            } else {
                None
            },
        },
    })
}
impl Decode for Command {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        CommandMessage::with_slice(input, MAX_MESSAGE, read_command)?
    }
}
#[cdk_rsx::tripwire::message]
struct OptionalCommandMessage {
    present: bool,
    // The absent variant has no child frame; the present writer is typed below.
    command: Bytes<1_000_000>,
}
// The tag-selected Some carrier shares the exact optional frame layout, while
// writing the required child directly into the parent's final allocation.
#[cdk_rsx::tripwire::message]
struct PresentCommandMessage {
    present: bool,
    command: Nested<CommandMessage, 1_000_000>,
}
pub fn encode_command_option(value: &Option<CommandRef<'_>>) -> Result<Vec<u8>> {
    Ok(if let Some(command) = value {
        PresentCommandMessageArgs {
            present: true,
            command: command_args(*command),
        }
        .encode()?
    } else {
        OptionalCommandMessageArgs {
            present: false,
            command: &[],
        }
        .encode()?
    })
}
#[cdk_rsx::tripwire::message]
struct ActionMessage {
    caller: [u8; 30],
    negative: bool,
    timestamp: Bytes<1_000_000>,
    has_command: bool,
    // This tag-selected span is empty for None and retains prepared identity bytes.
    command: Bytes<1_000_000>,
}
#[cdk_rsx::tripwire::message]
struct ActionWithCommandMessage {
    caller: [u8; 30],
    negative: bool,
    timestamp: Bytes<1_000_000>,
    has_command: bool,
    command: Nested<CommandMessage, 1_000_000>,
}
fn encode_action_command(value: &ActionRef<'_>, command: &[u8]) -> Result<Vec<u8>> {
    Ok(ActionMessageArgs {
        caller: codec::principal(value.caller),
        negative: value.timestamp.0,
        timestamp: value.timestamp.1.as_le_bytes(),
        has_command: value.command.is_some(),
        command,
    }
    .encode()?)
}
impl Encode for Action {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        self.as_ref().tripwire_encode()
    }
}
impl Encode for ActionRef<'_> {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        if let Some(command) = self.command {
            Ok(ActionWithCommandMessageArgs {
                caller: codec::principal(self.caller),
                negative: self.timestamp.0,
                timestamp: self.timestamp.1.as_le_bytes(),
                has_command: true,
                command: command_args(command),
            }
            .encode()?)
        } else {
            encode_action_command(self, &[])
        }
    }
}
/// Envelope owns an immutable identity constructed by encode_command_option.
/// Its only variable field starts immediately after the compiled header. Reuse
/// those exact Command bytes without a second Command allocation/serialization;
/// the independent Action encoder and permanent record bytes remain unchanged.
pub(crate) fn encode_prepared_action(value: &ActionRef<'_>, identity: &[u8]) -> Result<Vec<u8>> {
    let command = identity
        .get(OptionalCommandMessage::FIXED_LEN..)
        .ok_or(Error::Codec("prepared command identity"))?;
    let bytes = encode_action_command(
        value,
        if value.command.is_some() {
            command
        } else {
            &[]
        },
    )?;
    if bytes.len() > MAX_MESSAGE {
        return Err(Error::Bounds);
    }
    Ok(bytes)
}
impl Decode for Action {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        ActionMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                caller: codec::read_principal(v.caller())?,
                timestamp: signed(v.negative()?, read_nat(v.timestamp()?)?)?,
                command: if v.has_command()? {
                    Some(read_command(CommandMessage::open_window(
                        v.command()?.window(),
                        1_000_000,
                    )?)?)
                } else {
                    None
                },
            })
        })?
    }
}

#[cdk_rsx::tripwire::message]
struct DispatchErrorMessage {
    tag: u8,
    first: Bytes<1_000_000>,
    second: Bytes<1_000_000>,
    negative: bool,
    text: Text<1_000_000>,
}
fn error_args(error: &DispatchError) -> DispatchErrorMessageArgs<'_> {
    use BusinessError as B;
    use LibraryError as L;
    use TransactionError as T;
    let empty: &[u8] = &[];
    let (tag, first, second, negative, text) = match error {
        DispatchError::App(B::Unauthorized) => (0, empty, empty, false, ""),
        DispatchError::App(B::InvalidUnits) => (1, empty, empty, false, ""),
        DispatchError::App(B::Unavailable) => (2, empty, empty, false, ""),
        DispatchError::App(B::Transaction(T::DuplicateOf(n))) => {
            (3, n.as_le_bytes(), empty, false, "")
        }
        DispatchError::App(B::Transaction(T::TooOld)) => (4, empty, empty, false, ""),
        DispatchError::App(B::Transaction(T::CreatedInFuture(LedgerTime { ledger_time }))) => (
            5,
            ledger_time.magnitude().as_le_bytes(),
            empty,
            ledger_time.is_negative(),
            "",
        ),
        DispatchError::App(B::Transaction(T::TransactionExpired(LedgerTime { ledger_time }))) => (
            6,
            ledger_time.magnitude().as_le_bytes(),
            empty,
            ledger_time.is_negative(),
            "",
        ),
        DispatchError::App(B::Transaction(T::CreatedAtTimeRequired)) => {
            (7, empty, empty, false, "")
        }
        DispatchError::App(B::Transaction(T::InvalidIdentity(text))) => {
            (8, empty, empty, false, text.as_str())
        }
        DispatchError::App(B::Transaction(T::IdempotencyCapacityExceeded(ReplayCapacity {
            max_records,
        }))) => {
            (9, max_records.as_le_bytes(), empty, false, "")
        }
        DispatchError::Rechain(L::StorageFull) => (10, empty, empty, false, ""),
        DispatchError::Rechain(L::StorageUnavailable) => (11, empty, empty, false, ""),
        DispatchError::Rechain(L::TransactionTooLarge(TransactionSize {
            actual_bytes,
            max_bytes,
        })) => (
            12,
            actual_bytes.as_le_bytes(),
            max_bytes.as_le_bytes(),
            false,
            "",
        ),
        DispatchError::Rechain(L::PayloadEncodingFailed(text)) => {
            (13, empty, empty, false, text.as_str())
        }
        DispatchError::Rechain(L::RecordTransformFailed(text)) => {
            (14, empty, empty, false, text.as_str())
        }
        DispatchError::Rechain(L::ReadTransformFailed(text)) => {
            (15, empty, empty, false, text.as_str())
        }
        DispatchError::Rechain(L::BlindingKeyUnavailable) => (16, empty, empty, false, ""),
    };
    DispatchErrorMessageArgs {
        tag,
        first,
        second,
        negative,
        text,
    }
}
fn read_error(v: DispatchErrorMessage<'_>) -> Result<DispatchError> {
    use BusinessError as B;
    use LibraryError as L;
    use TransactionError as T;
    Ok(match v.tag() {
        0 => DispatchError::App(B::Unauthorized),
        1 => DispatchError::App(B::InvalidUnits),
        2 => DispatchError::App(B::Unavailable),
        3 => DispatchError::App(B::Transaction(T::DuplicateOf(read_nat(v.first()?)?))),
        4 => DispatchError::App(B::Transaction(T::TooOld)),
        5 => DispatchError::App(B::Transaction(T::CreatedInFuture(LedgerTime {
            ledger_time: signed(v.negative()?, read_nat(v.first()?)?)?,
        }))),
        6 => DispatchError::App(B::Transaction(T::TransactionExpired(LedgerTime {
            ledger_time: signed(v.negative()?, read_nat(v.first()?)?)?,
        }))),
        7 => DispatchError::App(B::Transaction(T::CreatedAtTimeRequired)),
        8 => DispatchError::App(B::Transaction(T::InvalidIdentity(codec::text(v.text()?)?))),
        9 => DispatchError::App(B::Transaction(T::IdempotencyCapacityExceeded(ReplayCapacity {
            max_records: read_nat(v.first()?)?,
        }))),
        10 => DispatchError::Rechain(L::StorageFull),
        11 => DispatchError::Rechain(L::StorageUnavailable),
        12 => DispatchError::Rechain(L::TransactionTooLarge(TransactionSize {
            actual_bytes: read_nat(v.first()?)?,
            max_bytes: read_nat(v.second()?)?,
        })),
        13 => DispatchError::Rechain(L::PayloadEncodingFailed(codec::text(v.text()?)?)),
        14 => DispatchError::Rechain(L::RecordTransformFailed(codec::text(v.text()?)?)),
        15 => DispatchError::Rechain(L::ReadTransformFailed(codec::text(v.text()?)?)),
        16 => DispatchError::Rechain(L::BlindingKeyUnavailable),
        _ => return Err(Error::Codec("dispatch error tag")),
    })
}
#[cdk_rsx::tripwire::message]
struct DispatchResultMessage {
    ok: bool,
    block: Bytes<1_000_000>,
    // The success variant has no error frame; the failure writer is typed below.
    error: Bytes<1_000_000>,
}
#[cdk_rsx::tripwire::message]
struct FailedDispatchResultMessage {
    ok: bool,
    block: Bytes<1_000_000>,
    error: Nested<DispatchErrorMessage, 1_000_000>,
}
const _: () = {
    assert!(OptionalCommandMessage::FIXED_LEN == PresentCommandMessage::FIXED_LEN);
    assert!(ActionMessage::FIXED_LEN == ActionWithCommandMessage::FIXED_LEN);
    assert!(DispatchResultMessage::FIXED_LEN == FailedDispatchResultMessage::FIXED_LEN);
};
fn read_result(value: DispatchResultMessage<'_>) -> Result<DispatchResult> {
    Ok(if value.ok()? {
        Ok(read_nat(value.block()?)?)
    } else {
        Err(read_error(DispatchErrorMessage::open_window(
            value.error()?.window(),
            1_000_000,
        )?)?)
    })
}
// These two variants carry one exact tail: caller bytes followed by the value.
// Only Some has metric slots; the single variable tail has no directory word.
#[cdk_rsx::tripwire::message]
struct OutputWithoutMetricsMessage {
    caller_len: u8,
    tail: Bytes<1_000_029>,
}
#[cdk_rsx::tripwire::message]
struct OutputWithMetricsMessage {
    caller_len: u8,
    instructions: u64,
    elapsed_nanos: u64,
    tail: Bytes<1_000_029>,
}
#[cdk_rsx::tripwire::message]
struct DispatchOutputMessage {
    has_metrics: bool,
    output: Bytes<1_000_046>,
}

/// Fill the generated fixed prefixes and exact tail in the final output buffer.
/// A sole variable field has an implicit end, so its empty-tail prefix is the
/// same prefix as the completed frame. No temporary joined tail is constructed.
fn encode_output<M: Message>(
    value: &M::Args<'_>,
    caller: Principal,
    metrics: Option<&Metrics>,
) -> Result<Vec<u8>> {
    let value_len = M::encoded_len(value)?;
    if value_len > 1_000_000 {
        return Err(Error::Codec("Tripwire reply value"));
    }
    let caller = caller.as_slice();
    let fixed = if metrics.is_some() {
        OutputWithMetricsMessage::FIXED_LEN
    } else {
        OutputWithoutMetricsMessage::FIXED_LEN
    };
    let mut output = cdk_rsx::tripwire::allocate(1 + fixed + caller.len() + value_len)?;
    output[0] = u8::from(metrics.is_some());
    let prefix = &mut output[1..1 + fixed];
    if let Some(metrics) = metrics {
        OutputWithMetricsMessageArgs {
            caller_len: caller.len() as u8,
            instructions: metrics.instructions,
            elapsed_nanos: metrics.elapsed_nanos,
            tail: &[],
        }
        .encode_into(prefix)?;
    } else {
        OutputWithoutMetricsMessageArgs {
            caller_len: caller.len() as u8,
            tail: &[],
        }
        .encode_into(prefix)?;
    }
    output[1 + fixed..1 + fixed + caller.len()].copy_from_slice(caller);
    let mut writer = Builder::<0>::new(&mut output[1 + fixed + caller.len()..])?;
    writer.encoded::<1_000_000>(None, value_len, |destination| {
        M::encode_into(value, destination)
    })?;
    writer.finish();
    Ok(output)
}

struct OutputParts<'message> {
    caller_len: u8,
    tail: cdk_rsx::tripwire::BytesView<'message, 1_000_029>,
    metrics: Option<Metrics>,
}
impl<'message> OutputParts<'message> {
    fn value(&self) -> Result<cdk_rsx::tripwire::BytesView<'message, 1_000_029>> {
        let value = self
            .tail
            .slice(usize::from(self.caller_len)..self.tail.len())?;
        if value.len() > 1_000_000 {
            return Err(Error::Codec("Tripwire reply value"));
        }
        Ok(value)
    }
    fn caller(&self) -> Result<Principal> {
        let length = usize::from(self.caller_len);
        if length > 29 || length > self.tail.len() {
            return Err(Error::Codec("Tripwire Principal"));
        }
        let caller = self.tail.slice(0..length)?;
        if let Some(bytes) = caller.as_slice() {
            return Ok(Principal::from_slice(bytes));
        }
        let mut bytes = [0; 29];
        caller.read_into(&mut bytes)?;
        Ok(Principal::from_slice(&bytes[..length]))
    }
}
fn with_output<R>(
    has_metrics: bool,
    output: cdk_rsx::tripwire::BytesView<'_, 1_000_046>,
    consume: impl for<'message> FnOnce(OutputParts<'message>, Principal) -> Result<R>,
) -> Result<R> {
    let parts = if has_metrics {
        let value = OutputWithMetricsMessage::open_window(output.window(), MAX_MESSAGE)?;
        OutputParts {
            caller_len: value.caller_len(),
            tail: value.tail()?,
            metrics: Some(Metrics {
                instructions: value.instructions(),
                elapsed_nanos: value.elapsed_nanos(),
            }),
        }
    } else {
        let value = OutputWithoutMetricsMessage::open_window(output.window(), MAX_MESSAGE)?;
        OutputParts {
            caller_len: value.caller_len(),
            tail: value.tail()?,
            metrics: None,
        }
    };
    let caller = parts.caller()?;
    consume(parts, caller)
}
impl Encode for DispatchOutput {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        match &self.result {
            Ok(block) => encode_output::<DispatchResultMessage>(
                &DispatchResultMessageArgs {
                    ok: true,
                    block: block.as_le_bytes(),
                    error: &[],
                },
                self.caller,
                self.metrics.as_ref(),
            ),
            Err(error) => encode_output::<FailedDispatchResultMessage>(
                &FailedDispatchResultMessageArgs {
                    ok: false,
                    block: &[],
                    error: error_args(error),
                },
                self.caller,
                self.metrics.as_ref(),
            ),
        }
    }
}
impl Decode for DispatchOutput {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        DispatchOutputMessage::with_slice(input, MAX_MESSAGE, |value| {
            with_output(value.has_metrics()?, value.output()?, |parts, caller| {
                Ok(Self {
                    result: read_result(DispatchResultMessage::open_window(
                        parts.value()?.window(),
                        1_000_000,
                    )?)?,
                    caller,
                    metrics: parts.metrics,
                })
            })
        })?
    }
}
/// Consume the original nested magnitude; only actual errors own an error value.
pub(crate) fn dispatch_reply_numbers(
    input: &[u8],
) -> Result<(core::result::Result<u64, DispatchError>, Principal)> {
    DispatchOutputMessage::with_slice(input, MAX_MESSAGE, |value| {
        with_output(value.has_metrics()?, value.output()?, |parts, caller| {
            let value = DispatchResultMessage::open_window(parts.value()?.window(), 1_000_000)?;
            let result = if value.ok()? {
                let block = value.block()?;
                Ok(
                    NatRef::from_le_bytes(block.as_slice().ok_or(Error::Codec("Tripwire field"))?)?
                        .try_to_u64(),
                )
            } else {
                Err(read_error(DispatchErrorMessage::open_window(
                    value.error()?.window(),
                    1_000_000,
                )?)?)
            };
            Ok((
                result.map(|block| block.expect("benchmark counters fit u64")),
                caller,
            ))
        })
    })?
}
#[cdk_rsx::tripwire::message]
struct ObserveInputMessage {
    run: Bytes<1_000_000>,
    job: Bytes<1_000_000>,
    slot: Bytes<1_000_000>,
}
impl Encode for ObserveInput {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(ObserveInputMessageArgs {
            run: self.run.as_le_bytes(),
            job: self.job.as_le_bytes(),
            slot: self.slot.as_le_bytes(),
        }
        .encode()?)
    }
}
impl Decode for ObserveInput {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        ObserveInputMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                run: read_nat(v.run()?)?,
                job: read_nat(v.job()?)?,
                slot: read_nat(v.slot()?)?,
            })
        })?
    }
}
/// The workflow's scalar fields are already u64. Borrow stack magnitudes into
/// the same compiled schema instead of allocating three temporary Nat values.
pub(crate) struct ObserveNumbers {
    pub run: u64,
    pub job: u64,
    pub slot: u64,
}
impl Encode for ObserveNumbers {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        let run = self.run.to_le_bytes();
        let job = self.job.to_le_bytes();
        let slot = self.slot.to_le_bytes();
        let length = |value: u64| ((64 - value.leading_zeros() + 7) / 8) as usize;
        Ok(ObserveInputMessageArgs {
            run: &run[..length(self.run)],
            job: &job[..length(self.job)],
            slot: &slot[..length(self.slot)],
        }
        .encode()?)
    }
}
fn validate_magnitude<const MAX: usize>(
    value: cdk_rsx::tripwire::BytesView<'_, MAX>,
) -> Result<()> {
    if let Some(last) = value.len().checked_sub(1) {
        let mut byte = [0];
        value.read_range_into(last..last + 1, &mut byte)?;
        if byte[0] == 0 {
            return Err(Error::Codec("Tripwire Nat"));
        }
    }
    Ok(())
}
/// The observer ignores all request values. Validate exactly their descriptors
/// and Nat domain (only the final magnitude byte constrains canonicality),
/// retaining arbitrary integer widths without materializing unused owned Nats.
pub(crate) struct ObserveAdmission;
fn read_observe_admission(value: ObserveInputMessage<'_>) -> Result<ObserveAdmission> {
    validate_magnitude(value.run()?)?;
    validate_magnitude(value.job()?)?;
    validate_magnitude(value.slot()?)?;
    Ok(ObserveAdmission)
}
pub(crate) fn observe_admission(
    source: &dyn cdk_rsx::tripwire::Source,
) -> Result<ObserveAdmission> {
    ObserveInputMessage::with_source(source, MAX_MESSAGE, read_observe_admission)?
}
impl Decode for ObserveAdmission {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        ObserveInputMessage::with_slice(input, MAX_MESSAGE, read_observe_admission)?
    }
}
#[cdk_rsx::tripwire::message]
struct ObserveOutputMessage {
    has_metrics: bool,
    output: Bytes<1_000_046>,
}
const _: () = {
    assert!(ObserveOutputMessage::FIXED_LEN == 1);
    assert!(DispatchOutputMessage::FIXED_LEN == 1);
    assert!(OutputWithoutMetricsMessage::FIXED_LEN == 1);
    assert!(OutputWithMetricsMessage::FIXED_LEN == 17);
};
pub(crate) struct ObserveOutputNumbers {
    pub total: u64,
    pub caller: Principal,
    pub metrics: Option<Metrics>,
}
impl Encode for ObserveOutputNumbers {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        let total = NatBytes::new(self.total);
        encode_output::<codec::NaturalValue>(
            &codec::NaturalValueArgs {
                magnitude: total.as_ref().as_le_bytes(),
            },
            self.caller,
            self.metrics.as_ref(),
        )
    }
}
impl Encode for ObserveOutput {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        encode_output::<codec::NaturalValue>(
            &codec::NaturalValueArgs {
                magnitude: self.total.as_le_bytes(),
            },
            self.caller,
            self.metrics.as_ref(),
        )
    }
}
impl Decode for ObserveOutput {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        ObserveOutputMessage::with_slice(input, MAX_MESSAGE, |value| {
            with_output(value.has_metrics()?, value.output()?, |parts, caller| {
                Ok(Self {
                    total: read_nat(parts.value()?)?,
                    caller,
                    metrics: parts.metrics,
                })
            })
        })?
    }
}
/// Preserve arbitrary Nat validation and caller checks before the u64 assertion.
pub(crate) fn observe_reply_numbers(input: &[u8]) -> Result<(u64, Principal)> {
    ObserveOutputMessage::with_slice(input, MAX_MESSAGE, |value| {
        with_output(value.has_metrics()?, value.output()?, |parts, caller| {
            let total = parts.value()?;
            let number = if total.len() <= 8 {
                let mut magnitude = [0; 8];
                total.read_into(&mut magnitude)?;
                if total.len() != 0 && magnitude[total.len() - 1] == 0 {
                    return Err(Error::Codec("Tripwire Nat"));
                }
                Some(u64::from_le_bytes(magnitude))
            } else {
                validate_magnitude(total)?;
                None
            };
            Ok((number.expect("benchmark counters fit u64"), caller))
        })
    })?
}

#[cfg(not(target_family = "wasm"))]
pub fn output_layout_manifest() -> serde_json::Value {
    macro_rules! record {
        ($name:ident) => { serde_json::json!({"descriptor": $name::DESCRIPTOR, "schema": $name::SCHEMA}) };
    }
    serde_json::json!({
        "format": "fourcans-tripwire-output-v1",
        "dispatch": record!(DispatchOutputMessage),
        "observe": record!(ObserveOutputMessage),
        "without_metrics": record!(OutputWithoutMetricsMessage),
        "with_metrics": record!(OutputWithMetricsMessage),
    })
}
#[cdk_rsx::tripwire::message]
struct MemoMessage {
    workflow: Text<256>,
    run: u64,
    job: u64,
    kind: u8,
}
impl Encode for Memo<'_> {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(MemoMessageArgs {
            workflow: &self.workflow,
            run: self.run,
            job: self.job,
            kind: kind(self.kind),
        }
        .encode()?)
    }
}
impl Decode for Memo<'_> {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        MemoMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                workflow: Cow::Owned(codec::text(v.workflow()?)?),
                run: v.run(),
                job: v.job(),
                kind: read_kind(v.kind())?,
            })
        })?
    }
}
#[cdk_rsx::tripwire::message]
struct FanoutMemoMessage {
    workflow: Text<256>,
    run: u64,
    job: u64,
    slot: u64,
    observations: u64,
    observed_total: u64,
}
impl Encode for FanoutMemo<'_> {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(FanoutMemoMessageArgs {
            workflow: &self.workflow,
            run: self.run,
            job: self.job,
            slot: self.slot,
            observations: self.observations,
            observed_total: self.observed_total,
        }
        .encode()?)
    }
}
impl Decode for FanoutMemo<'_> {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        FanoutMemoMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                workflow: Cow::Owned(codec::text(v.workflow()?)?),
                run: v.run(),
                job: v.job(),
                slot: v.slot(),
                observations: v.observations(),
                observed_total: v.observed_total(),
            })
        })?
    }
}
#[cdk_rsx::tripwire::message]
struct RelayMemoMessage {
    workflow: Text<256>,
    run: u64,
    job: u64,
    hop: u64,
}
impl Encode for RelayMemo<'_> {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(RelayMemoMessageArgs {
            workflow: &self.workflow,
            run: self.run,
            job: self.job,
            hop: self.hop,
        }
        .encode()?)
    }
}
impl Decode for RelayMemo<'_> {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        RelayMemoMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                workflow: Cow::Owned(codec::text(v.workflow()?)?),
                run: v.run(),
                job: v.job(),
                hop: v.hop(),
            })
        })?
    }
}

pub(crate) fn with_workflow_memo<R>(
    workflow: &str,
    run: u64,
    job: u64,
    action: Kind,
    detail: Option<(u64, u64)>,
    consume: impl FnOnce(&[u8]) -> R,
) -> Result<R> {
    // All three compiled memo headers plus their bounded workflow text fit.
    const _: () = assert!(MemoMessage::FIXED_LEN + 256 <= 512);
    const _: () = assert!(FanoutMemoMessage::FIXED_LEN + 256 <= 512);
    const _: () = assert!(RelayMemoMessage::FIXED_LEN + 256 <= 512);
    let mut scratch = [0; 512];
    let bytes = match workflow {
        "fanout" => {
            let (observations, observed_total) = detail.expect("fanout details");
            FanoutMemoMessageArgs {
                workflow,
                run,
                job,
                slot: 12,
                observations,
                observed_total,
            }
            .encode_into(&mut scratch)?
        }
        "relay" => RelayMemoMessageArgs {
            workflow,
            run,
            job,
            hop: detail.expect("relay details").0,
        }
        .encode_into(&mut scratch)?,
        _ => MemoMessageArgs {
            workflow,
            run,
            job,
            kind: kind(action),
        }
        .encode_into(&mut scratch)?,
    };
    Ok(consume(bytes))
}

#[cdk_rsx::tripwire::message]
struct ChildTopicMessage {
    canister: [u8; 30],
    namespace: u64,
    execution: u64,
    node: u32,
    visit: u64,
    version: u32,
}
pub fn child_topic(
    canister: Principal,
    key: cdk_rsx_takt::coordination::EventAddress,
) -> Result<Vec<u8>> {
    Ok(ChildTopicMessageArgs {
        canister: codec::principal(canister),
        namespace: key.namespace,
        execution: key.execution,
        node: key.node,
        visit: key.visit,
        version: key.version,
    }
    .encode()?)
}

#[cdk_rsx::tripwire::message]
struct ScheduledRequestMessage {
    caller: [u8; 30],
    run: u64,
    job: u64,
    left: [u8; 30],
    right: [u8; 30],
    child: [u8; 30],
    units: u64,
    wake_at: u64,
    created_at: u64,
    expires_at: u64,
    topic: Bytes<256>,
    blocks: Bytes<256>,
}
type ScheduledRequest = crate::workflows::scheduled::memory::current::Request;
impl Encode for ScheduledRequest {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        if self.blocks.len() > 32 {
            return Err(Error::Bounds);
        }
        let mut block_bytes = [0; 256];
        for (chunk, block) in block_bytes.chunks_exact_mut(8).zip(self.blocks.iter()) {
            chunk.copy_from_slice(&block.to_le_bytes());
        }
        Ok(ScheduledRequestMessageArgs {
            caller: codec::principal(self.caller),
            run: self.run,
            job: self.job,
            left: codec::principal(self.left),
            right: codec::principal(self.right),
            child: codec::principal(self.child),
            units: self.units,
            wake_at: self.wake_at,
            created_at: self.created_at,
            expires_at: self.expires_at,
            topic: self.topic.as_slice(),
            blocks: &block_bytes[..8 * self.blocks.len()],
        }
        .encode()?)
    }
}
impl Decode for ScheduledRequest {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        ScheduledRequestMessage::with_slice(input, MAX_MESSAGE, |v| {
            let topic = v.topic()?;
            let block_view = v.blocks()?;
            if input.len() != ScheduledRequestMessage::FIXED_LEN + topic.len() + block_view.len() {
                return Err(Error::Codec("scheduled request framing"));
            }
            let raw = block_view
                .as_slice()
                .ok_or(Error::Codec("Tripwire field"))?;
            if raw.len() % 8 != 0 {
                return Err(Error::Codec("block references"));
            }
            let blocks = raw
                .chunks_exact(8)
                .map(|chunk| u64::from_le_bytes(chunk.try_into().expect("exact block width")))
                .collect();
            Ok(Self {
                caller: codec::read_principal(v.caller())?,
                run: v.run(),
                job: v.job(),
                left: codec::read_principal(v.left())?,
                right: codec::read_principal(v.right())?,
                child: codec::read_principal(v.child())?,
                units: v.units(),
                wake_at: v.wake_at(),
                created_at: v.created_at(),
                expires_at: v.expires_at(),
                topic: cdk_rsx_collections::nyxus::Vec::from_transient(codec::bytes(topic)?),
                blocks: cdk_rsx_collections::nyxus::Vec::from_transient(blocks),
            })
        })?
    }
}

#[cfg(test)]
mod tests;
