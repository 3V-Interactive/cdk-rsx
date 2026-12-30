//! Inter-canister Call API
//!
//! This module provides the necessary APIs to make and manage inter-canister calls within a canister.
//! It offers a builder pattern to configure and execute calls, allowing for flexible and customizable interactions
//! between canisters.
//!
//! # Overview
//!
//! The primary type in this module is [`Call`], which represents an inter-canister call. For detailed usage and examples,
//! refer to the [`Call`] type documentation.
//!
//! ```rust, no_run
//! # use cdk_rsx::call::Call;
//! # async fn bar() {
//! # let canister_id = cdk_rsx::api::canister_self();
//! # let method = "foo";
//! let result: u32 = Call::bounded_wait(canister_id, method).await.unwrap().wire().unwrap();
//! # }
//! ```
//!
//! # Error Handling
//!
//! The module defines various error types to handle different failure scenarios during inter-canister calls:
//!
//! - The base error cases:
//!   - [`DispatchPaused`]: The controller paused outgoing calls before this request was dispatched.
//!   - [`InsufficientLiquidCycleBalance`]: Errors when the liquid cycle balance is insufficient to perform the call.
//!   - [`CallPerformFailed`]: Errors when the `ic0.call_perform` operation fails.
//!   - [`CallRejected`]: Errors when an inter-canister call is rejected.
//!   - [`WireDecodeFailed`]: Errors when the response cannot be decoded as Wire.
//! - The composite error types:
//!   - [`enum@Error`]: The top-level error type encapsulating all possible errors.
//!   - [`CallFailed`]: Errors related to the execution of the call itself, i.e. all the errors except for the Wire decoding failure.
//!   - [`OnewayError`]: The error type for when sending a [`oneway`](Call::oneway) call.
//!
//! # Internal Details
//!
//! The module also includes internal types and functions to manage the state and execution of inter-canister calls,
//! such as [`CallFuture`] and its associated state management.

use crate::api::{cost_call, msg_arg_data, msg_reject_code, msg_reject_msg};
use crate::{futures::is_recovering_from_trap, trap};

thread_local! {
    // Includes callbacks whose waiting task has already been cancelled.
    static PENDING_CALLBACKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn pending_callbacks() -> u64 {
    PENDING_CALLBACKS.get() as u64
}
use crate::Principal;
use crate::wire::{DEFAULT_LIMITS, Limits};
use cdk_rsx_executor::{MethodHandle, TaskHandle};
use serde::{Serialize, de::DeserializeOwned};
use std::borrow::Cow;
use std::future::IntoFuture;
use std::mem;
use std::pin::Pin;
use std::sync::{Arc, RwLock};
use std::task::{Context, Poll, Waker};
use thiserror::Error;

pub use ic_error_types::RejectCode;

/// Inter-canister Call.
///
/// This type enables the configuration and execution of inter-canister calls using a builder pattern.
///
/// # Constructors
///
/// [`Call`] has two constructors that differentiate whether the call's response is waited for an unbounded amount of time or not.
/// - [`bounded_wait`][Self::bounded_wait]: wait boundedly (defaults with 300-second timeout).
/// - [`unbounded_wait`][Self::unbounded_wait]: wait unboundedly.
///
/// # Configuration
///
/// Before execution, a [`Call`] can be configured in following aspects:
///
/// - Arguments:
///   - [`with_arg`][Self::with_arg]: single `Serialize` value that will be encoded.
///   - [`with_args`][Self::with_args]: a tuple of multiple `Serialize` values that will be encoded.
///   - [`with_raw_args`][Self::with_raw_args]: raw bytes that won't be encoded.
///   - *Note*: If no methods in this category are invoked, the [`Call`] defaults to sending a **Wire empty tuple `()`**.
/// - Cycles:
///   - [`with_cycles`][Self::with_cycles]: set the cycles attached in this call.
/// - Response waiting timeout:
///   - [`change_timeout`][Self::change_timeout]: change the timeout for **`bounded_wait`** call.
///
/// Please note that all the configuration methods are chainable and can be called multiple times.
/// For each **aspect** of the call, the **last** configuration takes effect.
///
/// ## Example
///
/// ```rust, no_run
/// # use cdk_rsx::call::Call;
/// # async fn bar() {
/// # let canister_id = cdk_rsx::api::canister_self();
/// # let method = "foo";
/// let call = Call::bounded_wait(canister_id, method)
///     .with_raw_args(&[1,0])
///     .with_cycles(1000)
///     .change_timeout(5)
///     .with_arg(42)
///     .with_cycles(2000);
/// # }
/// ```
///
/// The `call` above will have the following configuration in effect:
/// - Arguments: `42` encoded as Wire bytes.
/// - Attach 2000 cycles.
/// - Boundedly waiting for response with a 5-second timeout.
///
/// # Execution
///
/// A [`Call`] can be executed in two ways:
/// - **Asynchronously**: Convert to a [`CallFuture`] and await the response.
///   - Direct approach: Use `.await` on the call (e.g., `call.await`).
///   - Collective approach: Use [`IntoFuture::into_future`] to obtain futures explicitly,
///     then combine them with `join!`, `select!`, or other combinators.
/// - **One-way**: Send a call with [`oneway`][Self::oneway] when you don't need a response.
///
/// ## Example
///
/// ```rust, no_run
/// # use cdk_rsx::call::Call;
/// # use cdk_rsx::Principal;
/// # async fn bar() {
/// # let canister_id : Principal = todo!();
/// # let method: &str = todo!();
/// # let canister_id1 : Principal = todo!();
/// # let method1: &str = todo!();
/// # let canister_id2 : Principal = todo!();
/// # let method2: &str = todo!();
/// let response = Call::bounded_wait(canister_id, method).await;
/// let calls = vec![
///   Call::bounded_wait(canister_id1, method1).into_future(),
///   Call::bounded_wait(canister_id2, method2).into_future(),
/// ];
/// let responses = futures::future::join_all(calls).await;
/// Call::bounded_wait(canister_id, method).oneway().unwrap();
/// # }
/// ```
///
/// # Decoding the response
///
/// If an asynchronous [`Call`] succeeds, the response can be decoded in two ways:
/// - [`wire`][Response::wire]: decode the declared response value with its bounded Wire contract.
///
/// ## Example
///
/// ```rust, no_run
/// # use cdk_rsx::call::{Call, Response};
/// # async fn bar() {
/// # let canister_id = cdk_rsx::api::canister_self();
/// # let method = "foo";
/// let res: Response = Call::bounded_wait(canister_id, method).await.unwrap();
/// let result: u32 = res.wire().unwrap();
/// let result_tuple: (u32,) = res.wire().unwrap();
/// # }
/// ```
///
/// <div class="warning">
///
/// Using an inter-canister call creates the possibility that your async function will be canceled partway through.
/// Read the [`futures`](crate::futures) module docs for why and how this happens.
///
/// </div>
#[derive(Debug, Clone)]
pub struct Call<'m, 'a> {
    canister_id: Principal,
    method: &'m str,
    cycles: u128,
    timeout_seconds: Option<u32>,
    encoded_args: Cow<'a, [u8]>,
    response_limits: Limits,
}

// Constructors
impl<'m> Call<'m, '_> {
    /// Constructs a [`Call`] which will **boundedly** wait for response.
    ///
    /// # Note
    ///
    /// The bounded waiting is set with a default 300-second timeout.
    /// It aligns with the `MAX_CALL_TIMEOUT` constant in the current IC implementation.
    /// The timeout can be changed using the [`change_timeout`][Self::change_timeout] method.
    ///
    /// To unboundedly wait for response, use the [`Call::unbounded_wait`] constructor instead.
    #[must_use]
    pub fn bounded_wait(canister_id: Principal, method: &'m str) -> Self {
        Self {
            canister_id,
            method,
            cycles: 0,
            // Default to 300-second timeout.
            timeout_seconds: Some(300),
            // Zero-length sparse root for an empty argument tuple.
            encoded_args: Cow::Borrowed(&[0]),
            response_limits: DEFAULT_LIMITS,
        }
    }

    /// Constructs a [`Call`] which will **unboundedly** wait for response.
    ///
    /// To boundedly wait for response, use the  [`Call::bounded_wait`] constructor instead.
    #[must_use]
    pub fn unbounded_wait(canister_id: Principal, method: &'m str) -> Self {
        Self {
            canister_id,
            method,
            cycles: 0,
            timeout_seconds: None,
            // Zero-length sparse root for an empty argument tuple.
            encoded_args: Cow::Borrowed(&[0]),
            response_limits: DEFAULT_LIMITS,
        }
    }
}

// Configuration
impl<'a> Call<'_, 'a> {
    /// Sets the argument for the call.
    ///
    /// The argument must implement [`Serialize`].
    #[must_use]
    pub fn with_arg<A: Serialize>(self, arg: A) -> Self {
        self.with_args(&(arg,))
    }

    /// Encode the function's parameter tuple with the default public budget.
    #[must_use]
    pub fn with_args<A: Serialize + ?Sized>(self, args: &A) -> Self {
        self.with_args_with_limits(args, DEFAULT_LIMITS)
    }

    /// Encode arguments under an explicit peer contract's budget.
    #[must_use]
    pub fn with_args_with_limits<A: Serialize + ?Sized>(self, args: &A, limits: Limits) -> Self {
        Self {
            encoded_args: Cow::Owned(
                crate::wire::encode(args, limits).unwrap_or_else(panic_when_encode_fails),
            ),
            ..self
        }
    }

    /// Bound successful response bytes before copying from the IC and decoding.
    /// This applies to raw responses too; it does not change their byte protocol.
    #[must_use]
    pub fn with_response_limits(mut self, limits: Limits) -> Self {
        assert!(
            limits.bytes > 0
                && limits.allocation >= limits.bytes
                && limits.nodes > 0
                && limits.depth > 0,
            "invalid Wire response limits"
        );
        self.response_limits = limits;
        self
    }

    /// Sets the arguments for the call as raw bytes.
    ///
    /// # Note
    ///
    /// This method just borrows the bytes, so it is useful when making multiple calls with the same argument data.
    ///
    /// The `Call` object will be tied to the lifetime of the argument bytes,
    /// which may prevent storing the call in collections or returning it from functions
    /// if the arguments don't live long enough.
    ///
    /// For cases where you need to transfer ownership of the arguments bytes consider using [`Self::take_raw_args`] instead.
    #[must_use]
    pub fn with_raw_args(self, raw_args: &'a [u8]) -> Self {
        Self {
            encoded_args: Cow::Borrowed(raw_args),
            ..self
        }
    }

    /// Sets the arguments for the call as raw bytes and consumes the bytes.
    ///
    /// # Note
    ///
    /// This method takes ownership of the arguments bytes, so it is useful
    /// when you want to store the call in collections or return a `Call` from functions.
    ///
    /// For cases where you want to make multiple calls with the same argument data,
    /// consider using [`Self::with_raw_args`] instead to avoid unnecessary cloning.
    #[must_use]
    pub fn take_raw_args(self, raw_args: Vec<u8>) -> Self {
        Self {
            encoded_args: Cow::Owned(raw_args),
            ..self
        }
    }

    /// Sets the cycles payment for the call.
    ///
    /// # Note
    ///
    /// The behavior of this method when invoked multiple times is as follows:
    /// - Overrides any previously set cycle value
    /// - Last invocation determines the final cycles amount
    /// - Does not accumulate cycles across multiple invocations
    #[must_use]
    pub fn with_cycles(mut self, cycles: u128) -> Self {
        self.cycles = cycles;
        self
    }

    /// Changes the timeout for bounded response waiting.
    ///
    /// If invoked multiple times, the last value takes effect.
    ///
    /// The timeout value is silently capped by the `MAX_CALL_TIMEOUT` constant which is currently set to 300 seconds.
    /// Therefore, setting a timeout greater than 300 seconds will actually result in a 300-second timeout.
    ///
    /// # Panics
    ///
    /// This method will panic if invoked on an unbounded response waiting call constructed by [`Call::unbounded_wait`] .
    ///
    /// # Note
    ///
    /// A timeout of 0 second **DOES NOT** mean unbounded response waiting.
    /// The call would most likely time out (result in a [`SysUnknown`](RejectCode::SysUnknown) reject).
    /// Unless it's a call to the canister on the same subnet,
    /// and the execution manages to schedule both the request and the response in the same round.
    ///
    /// To unboundedly wait for response, use the [`Call::unbounded_wait`] constructor instead.
    #[must_use]
    pub fn change_timeout(mut self, timeout_seconds: u32) -> Self {
        match self.timeout_seconds {
            Some(_) => self.timeout_seconds = Some(timeout_seconds),
            None => {
                panic!("Cannot set a timeout for an instance created with Call::unbounded_wait")
            }
        }
        self
    }

    /// Returns the amount of cycles a canister needs to be above the freezing threshold in order to
    /// successfully perform this call. Takes into account the attached cycles ([`with_cycles`](Self::with_cycles))
    /// as well as
    /// - the method name byte length
    /// - the payload length
    /// - the cost of transmitting the request
    /// - the cost for the reservation of response transmission (may be partially refunded)
    /// - the cost for the reservation of callback execution (may be partially refunded).
    #[must_use]
    pub fn get_cost(&self) -> u128 {
        self.cycles.saturating_add(cost_call(
            self.method.len() as u64,
            self.encoded_args.len() as u64,
        ))
    }
}

/// Response of a successful call.
#[derive(Debug)]
pub struct Response(Vec<u8>, Limits);

impl Response {
    /// Gets the raw bytes of the response.
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    /// Decode the declared return value using the call's bounded Wire contract.
    pub fn wire<R: DeserializeOwned>(&self) -> Result<R, WireDecodeFailed> {
        crate::wire::decode(&self.0, self.1).map_err(|e| WireDecodeFailed {
            type_name: std::any::type_name::<R>().to_string(),
            wire_error: e.to_string(),
        })
    }
}

impl PartialEq<&[u8]> for Response {
    fn eq(&self, other: &&[u8]) -> bool {
        self.0 == *other
    }
}

impl PartialEq<Vec<u8>> for Response {
    fn eq(&self, other: &Vec<u8>) -> bool {
        self.0 == *other
    }
}

impl PartialEq for Response {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl std::ops::Deref for Response {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<[u8]> for Response {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl std::borrow::Borrow<[u8]> for Response {
    fn borrow(&self) -> &[u8] {
        &self.0
    }
}

/// An owned successful response held inside its call state, without a payload allocation.
///
/// Construct this through [`Call::into_future_with_response_buffer`]. Only the
/// initialized response prefix is exposed. The buffer remains owned by the call
/// even if its waiting future is cancelled before the callback arrives.
#[derive(Debug)]
pub struct BufferedResponse<const CAPACITY: usize> {
    bytes: [u8; CAPACITY],
    len: u16,
}

impl<const CAPACITY: usize> BufferedResponse<CAPACITY> {
    fn read_with(
        actual: usize,
        limits: Limits,
        copy: impl FnOnce(&mut [u8]),
    ) -> Result<Self, ResponseLimitExceeded> {
        const { assert!(CAPACITY > 0 && CAPACITY <= 2048) };
        check_response_size(actual, limits.bytes.min(CAPACITY))?;
        let mut bytes = [0; CAPACITY];
        copy(&mut bytes[..actual]);
        Ok(Self {
            bytes,
            // The checked response length is bounded by the const capacity.
            len: actual as u16,
        })
    }
}

impl<const CAPACITY: usize> AsRef<[u8]> for BufferedResponse<CAPACITY> {
    fn as_ref(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }
}

impl<const CAPACITY: usize> std::ops::Deref for BufferedResponse<CAPACITY> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}

fn check_response_size(actual: usize, limit: usize) -> Result<(), ResponseLimitExceeded> {
    if actual > limit {
        Err(ResponseLimitExceeded { actual, limit })
    } else {
        Ok(())
    }
}

// Sealed by module privacy: callers select an owned response through Call's API.
// Callback, cleanup and Future ownership remain shared for both storage choices.
trait CallbackResponse: Sized {
    fn read(limits: Limits) -> Result<Self, ResponseLimitExceeded>;
}

impl CallbackResponse for Response {
    fn read(limits: Limits) -> Result<Self, ResponseLimitExceeded> {
        check_response_size(cdk_rsx_sys::msg_arg_data_size(), limits.bytes)?;
        Ok(Self(msg_arg_data(), limits))
    }
}

impl<const CAPACITY: usize> CallbackResponse for BufferedResponse<CAPACITY> {
    fn read(limits: Limits) -> Result<Self, ResponseLimitExceeded> {
        Self::read_with(cdk_rsx_sys::msg_arg_data_size(), limits, |out| {
            cdk_rsx_sys::msg_arg_data_copy(out, 0)
        })
    }
}

// Errors ---------------------------------------------------------------------

/// Represents errors that can occur during inter-canister calls.
///
/// This is the top-level error type for the inter-canister call API.
///
/// This encapsulates all possible errors that can arise, including:
/// - Insufficient liquid cycle balance.
/// - `ic0.call_perform` failed.
/// - Asynchronously rejected.
/// - Wire decoding of the response failed.
#[derive(Error, Debug, Clone)]
pub enum Error {
    /// Outgoing calls are paused. The request was not dispatched.
    #[error(transparent)]
    DispatchPaused(#[from] DispatchPaused),

    /// The peer replied, but its bytes exceeded the configured local cap.
    #[error(transparent)]
    ResponseLimitExceeded(#[from] ResponseLimitExceeded),

    /// The liquid cycle balance is insufficient to perform the call.
    #[error(transparent)]
    InsufficientLiquidCycleBalance(#[from] InsufficientLiquidCycleBalance),

    /// The `ic0.call_perform` operation failed.
    #[error(transparent)]
    CallPerformFailed(#[from] CallPerformFailed),

    /// The inter-canister call is rejected.
    #[error(transparent)]
    CallRejected(#[from] CallRejected),

    /// The response from the inter-canister call could not be decoded as Wire.
    ///
    /// This variant wraps errors that occur when attempting to decode the response
    /// into the expected Wire type.
    #[error(transparent)]
    WireDecodeFailed(#[from] WireDecodeFailed),
}

/// The error type when awaiting a [`CallFuture`].
///
/// This encapsulates all possible [`enum@Error`] except for the [`WireDecodeFailed`] variant.
#[derive(Error, Debug, Clone)]
pub enum CallFailed {
    /// Outgoing calls are paused. The request was not dispatched.
    #[error(transparent)]
    DispatchPaused(#[from] DispatchPaused),

    /// The peer replied, but its bytes exceeded the configured local cap.
    #[error(transparent)]
    ResponseLimitExceeded(#[from] ResponseLimitExceeded),

    /// The liquid cycle balance is insufficient to perform the call.
    #[error(transparent)]
    InsufficientLiquidCycleBalance(#[from] InsufficientLiquidCycleBalance),

    /// The `ic0.call_perform` operation failed.
    #[error(transparent)]
    CallPerformFailed(#[from] CallPerformFailed),

    /// The inter-canister call is rejected.
    #[error(transparent)]
    CallRejected(#[from] CallRejected),
}

/// The error type of [`Call::oneway`].
///
/// This encapsulates all possible errors that can occur when sending a oneway call.
#[derive(Error, Debug, Clone)]
pub enum OnewayError {
    /// Outgoing calls are paused. The request was not dispatched.
    #[error(transparent)]
    DispatchPaused(#[from] DispatchPaused),
    /// The liquid cycle balance is insufficient to perform the call.
    #[error(transparent)]
    InsufficientLiquidCycleBalance(#[from] InsufficientLiquidCycleBalance),
    /// The `ic0.call_perform` operation failed.
    #[error(transparent)]
    CallPerformFailed(#[from] CallPerformFailed),
}

impl From<OnewayError> for Error {
    fn from(e: OnewayError) -> Self {
        match e {
            OnewayError::DispatchPaused(e) => Error::DispatchPaused(e),
            OnewayError::InsufficientLiquidCycleBalance(e) => {
                Error::InsufficientLiquidCycleBalance(e)
            }
            OnewayError::CallPerformFailed(e) => Error::CallPerformFailed(e),
        }
    }
}

impl From<CallFailed> for Error {
    fn from(e: CallFailed) -> Self {
        match e {
            CallFailed::DispatchPaused(e) => Error::DispatchPaused(e),
            CallFailed::InsufficientLiquidCycleBalance(e) => {
                Error::InsufficientLiquidCycleBalance(e)
            }
            CallFailed::CallPerformFailed(e) => Error::CallPerformFailed(e),
            CallFailed::CallRejected(e) => Error::CallRejected(e),
            CallFailed::ResponseLimitExceeded(e) => Error::ResponseLimitExceeded(e),
        }
    }
}

/// The dispatch gate refused the request before cycle checks or enqueueing.
#[derive(Error, Debug, Clone, Copy)]
#[error("outgoing dispatch is paused")]
pub struct DispatchPaused;

/// Represents an error that occurs when the liquid cycle balance is insufficient to perform the call.
///
/// The liquid cycle balance is determined by [`canister_liquid_cycle_balance`](crate::api::canister_liquid_cycle_balance).
/// The cost of the call is determined by [`Call::get_cost`].
///
/// The call won't be performed if the former is less than the latter.
#[derive(Error, Debug, Clone)]
#[error("insufficient liquid cycles balance, available: {available}, required: {required}")]
pub struct InsufficientLiquidCycleBalance {
    /// The liquid cycle balance available in the canister.
    pub available: u128,
    /// The required cycles to perform the call.
    pub required: u128,
}

/// Represents an error that occurs when the `ic0.call_perform` operation fails.
///
/// This error type indicates that the underlying `ic0.call_perform` operation
/// returned a non-zero code, signaling a failure.
#[derive(Error, Debug, Clone)]
#[error("call perform failed")]
pub struct CallPerformFailed;

/// Represents an error that occurs when an inter-canister call is rejected.
///
/// The [`reject_code`][`Self::reject_code`] and [`reject_message`][`Self::reject_message`]
/// are exposed to provide details of the rejection.
///
/// This is wrapped by the [`CallFailed::CallRejected`] variant.
#[derive(Error, Debug, Clone)]
#[error("call rejected: {raw_reject_code} - {reject_message}")]
pub struct CallRejected {
    /// All fields are private so we will be able to change the implementation without breaking the API.
    /// Once we have `ic0.msg_error_code` system API, we will only store the `error_code` in this struct.
    /// It will still be possible to get the [`RejectCode`] using the public getter,
    /// because every `error_code` can map to a [`RejectCode`].
    raw_reject_code: u32,
    reject_message: String,
    cleanup: bool,
}

/// The error type for when an unrecognized reject code is encountered.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[error("unrecognized reject code: {0}")]
pub struct UnrecognizedRejectCode(u32);

impl CallRejected {
    /// Constructs a [`CallRejected`] instance with the reject code and message.
    ///
    /// # Note
    ///
    /// This constructor is primarily intended for testing scenarios where you need to simulate
    /// rejected inter-canister calls. In production code, instances of this error are typically
    /// created by the system when actual rejections occur during inter-canister communication.
    /// Use this constructor with caution outside of test environments.
    pub fn with_rejection(raw_reject_code: u32, reject_message: String) -> Self {
        Self {
            raw_reject_code,
            reject_message,
            cleanup: false,
        }
    }

    fn after_cleanup() -> Self {
        Self {
            raw_reject_code: RejectCode::CanisterReject as u32,
            reject_message: "cleanup".into(),
            cleanup: true,
        }
    }

    /// Whether this error was synthesized after a reply/reject callback trapped.
    ///
    /// Its reject code is a placeholder, not evidence of the original response.
    /// The default executor cancels the affected task. A custom executor that
    /// observes this error must not classify it as a received canister reject.
    pub fn is_cleanup(&self) -> bool {
        self.cleanup
    }

    /// Gets the [`RejectCode`].
    ///
    /// The value is converted from [`api::msg_reject_code`](`msg_reject_code`).
    ///
    /// # Errors
    ///
    /// If the raw reject code is not recognized, this method will return an [`UnrecognizedRejectCode`] error.
    /// This can happen if the IC produces a new reject code that hasn't been included in [`ic_error_types::RejectCode`].
    /// Please check if your `ic-error-types` dependency is up-to-date.
    /// If the latest version of `ic-error-types` doesn't include the new reject code, please report it to the `cdk-rsx` maintainers.
    pub fn reject_code(&self) -> Result<RejectCode, UnrecognizedRejectCode> {
        RejectCode::try_from(u64::from(self.raw_reject_code))
            .map_err(|_| UnrecognizedRejectCode(self.raw_reject_code))
    }

    /// Gets the raw numeric [`RejectCode`] value.
    ///
    /// This is a "never-fail" version of [`reject_code`](Self::reject_code) that returns the raw numeric value.
    pub fn raw_reject_code(&self) -> u32 {
        self.raw_reject_code
    }

    /// Retrieves the reject message associated with the call.
    ///
    /// This message is obtained from [`api::msg_reject_msg`](`msg_reject_msg`).
    pub fn reject_message(&self) -> &str {
        &self.reject_message
    }
}

/// Represents an error that occurs when the response from an inter-canister call
/// cannot be decoded as Wire.
///
/// This error type provides details about the Wire decoding failure, including
/// the type that was being decoded and the specific Wire error that occurred.
///
/// This is the only possible error that can occur in [`Response::wire`] and [`Response::wire`].
///
/// It is wrapped by the top-level [`Error::WireDecodeFailed`] variant.
#[derive(Error, Debug, Clone)]
#[error("Wire decode failed for type: {type_name}, Wire error: {wire_error}")]
pub struct WireDecodeFailed {
    type_name: String,
    wire_error: String,
}

/// A successful peer response rejected locally before allocating its input buffer.
#[derive(Error, Debug, Clone)]
#[error("response size {actual} exceeds byte cap {limit}")]
pub struct ResponseLimitExceeded {
    pub actual: usize,
    pub limit: usize,
}
impl CallErrorExt for ResponseLimitExceeded {
    fn is_clean_reject(&self) -> bool {
        false
    }
    fn is_immediately_retryable(&self) -> bool {
        false
    }
}

/// Extension trait for error types to provide additional methods.
pub trait CallErrorExt {
    /// Checks if the error is a clean reject.
    /// A clean reject guarantees that the callee did not change state.
    /// A transient rejection alone cannot provide this guarantee. A
    /// management request can time out after taking effect.
    fn is_clean_reject(&self) -> bool;
    /// Determines if the failed call can be retried immediately within the update method
    /// that's handling the error, as opposed to relying on a background timer or heartbeat.
    ///
    /// A return value of `true` indicates that an immediate retry *might* succeed, i.e., not result in another error.
    /// However, the caller is responsible for ensuring that retries are safe in their specific context.
    /// For idempotent methods, immediate retries are generally safe. For non-idempotent ones,
    /// checking [`is_clean_reject`](CallErrorExt::is_clean_reject) before retrying is recommended.
    fn is_immediately_retryable(&self) -> bool;
}

impl CallErrorExt for InsufficientLiquidCycleBalance {
    fn is_clean_reject(&self) -> bool {
        // The call was not performed.
        true
    }

    fn is_immediately_retryable(&self) -> bool {
        // Caller should top up cycles before retrying.
        false
    }
}

impl CallErrorExt for CallPerformFailed {
    fn is_clean_reject(&self) -> bool {
        true
    }

    fn is_immediately_retryable(&self) -> bool {
        false
    }
}

impl CallErrorExt for DispatchPaused {
    fn is_clean_reject(&self) -> bool {
        true
    }

    fn is_immediately_retryable(&self) -> bool {
        false
    }
}

impl CallErrorExt for CallRejected {
    fn is_clean_reject(&self) -> bool {
        // A management request can produce effects before a transient
        // rejection, e.g. stop_canister can time out while still stopping.
        matches!(
            self.raw_reject_code,
            x if x == RejectCode::SysFatal as u32
                || x == RejectCode::DestinationInvalid as u32
        )
    }

    fn is_immediately_retryable(&self) -> bool {
        // Here we apply a conservative whitelist of reject codes that are considered immediately retryable.
        // Once finer `error_code` is available, we can allow more cases to be immediately retryable.
        matches!(
            self.raw_reject_code,
            x if x == RejectCode::SysTransient as u32 || x == RejectCode::SysUnknown as u32
        )
    }
}

impl CallErrorExt for WireDecodeFailed {
    fn is_clean_reject(&self) -> bool {
        // Decoding failure suggests that the inter-canister call was successfully processed by the callee.
        // Therefore, the callee state is likely changed (unless the method doesn't change its own state).
        false
    }

    fn is_immediately_retryable(&self) -> bool {
        // Decoding failure suggests a mismatch between the expected and actual response types.
        // Either the callee or the caller has a bug, and retrying the call immediately is unlikely to succeed.
        false
    }
}

impl CallErrorExt for Error {
    fn is_clean_reject(&self) -> bool {
        match self {
            Error::DispatchPaused(e) => e.is_clean_reject(),
            Error::InsufficientLiquidCycleBalance(e) => e.is_clean_reject(),
            Error::CallPerformFailed(e) => e.is_clean_reject(),
            Error::CallRejected(e) => e.is_clean_reject(),
            Error::ResponseLimitExceeded(e) => e.is_clean_reject(),
            Error::WireDecodeFailed(e) => e.is_clean_reject(),
        }
    }

    fn is_immediately_retryable(&self) -> bool {
        match self {
            Error::DispatchPaused(e) => e.is_immediately_retryable(),
            Error::InsufficientLiquidCycleBalance(e) => e.is_immediately_retryable(),
            Error::CallPerformFailed(e) => e.is_immediately_retryable(),
            Error::CallRejected(e) => e.is_immediately_retryable(),
            Error::ResponseLimitExceeded(e) => e.is_immediately_retryable(),
            Error::WireDecodeFailed(e) => e.is_immediately_retryable(),
        }
    }
}

impl CallErrorExt for CallFailed {
    fn is_clean_reject(&self) -> bool {
        match self {
            CallFailed::DispatchPaused(e) => e.is_clean_reject(),
            CallFailed::InsufficientLiquidCycleBalance(e) => e.is_clean_reject(),
            CallFailed::CallPerformFailed(e) => e.is_clean_reject(),
            CallFailed::CallRejected(e) => e.is_clean_reject(),
            CallFailed::ResponseLimitExceeded(e) => e.is_clean_reject(),
        }
    }

    fn is_immediately_retryable(&self) -> bool {
        match self {
            CallFailed::DispatchPaused(e) => e.is_immediately_retryable(),
            CallFailed::InsufficientLiquidCycleBalance(e) => e.is_immediately_retryable(),
            CallFailed::CallPerformFailed(e) => e.is_immediately_retryable(),
            CallFailed::CallRejected(e) => e.is_immediately_retryable(),
            CallFailed::ResponseLimitExceeded(e) => e.is_immediately_retryable(),
        }
    }
}

impl CallErrorExt for OnewayError {
    fn is_clean_reject(&self) -> bool {
        match self {
            OnewayError::DispatchPaused(e) => e.is_clean_reject(),
            OnewayError::InsufficientLiquidCycleBalance(e) => e.is_clean_reject(),
            OnewayError::CallPerformFailed(e) => e.is_clean_reject(),
        }
    }

    fn is_immediately_retryable(&self) -> bool {
        match self {
            OnewayError::DispatchPaused(e) => e.is_immediately_retryable(),
            OnewayError::InsufficientLiquidCycleBalance(e) => e.is_immediately_retryable(),
            OnewayError::CallPerformFailed(e) => e.is_immediately_retryable(),
        }
    }
}

// Errors END -----------------------------------------------------------------

/// Result of a inter-canister call.
pub type CallResult<R> = Result<R, Error>;

impl<'m, 'a> IntoFuture for Call<'m, 'a> {
    type Output = Result<Response, CallFailed>;
    type IntoFuture = CallFuture<'m, 'a>;

    fn into_future(self) -> Self::IntoFuture {
        CallFuture {
            state: Arc::new(RwLock::new(CallFutureState::Prepared { call: self })),
        }
    }
}

impl<'m, 'a> Call<'m, 'a> {
    /// Await a small owned reply without allocating a separate payload buffer.
    ///
    /// The capacity must be between 1 and 2048 bytes. It also bounds successful
    /// callback bytes, in addition to [`Self::with_response_limits`], before any
    /// copy. An oversized successful reply remains [`CallFailed::ResponseLimitExceeded`],
    /// with the same remote-outcome uncertainty as an ordinary call.
    ///
    /// The inline buffer belongs to the call state through callback completion,
    /// including when its waiting task is cancelled. No caller buffer is borrowed
    /// across the call. The returned response owns its bytes and may outlive the
    /// callback. Ordinary `Call::await` continues to return [`Response`].
    pub fn into_future_with_response_buffer<const CAPACITY: usize>(
        self,
    ) -> CallFuture<'m, 'a, BufferedResponse<CAPACITY>> {
        const { assert!(CAPACITY > 0 && CAPACITY <= 2048) };
        CallFuture {
            state: Arc::new(RwLock::new(CallFutureState::Prepared { call: self })),
        }
    }
}

// Execution
impl Call<'_, '_> {
    /// Sends the call and ignores the reply.
    pub fn oneway(&self) -> Result<(), OnewayError> {
        if crate::dispatch::is_paused() {
            return Err(DispatchPaused.into());
        }
        self.check_liquid_cycle_balance_sufficient()?;
        match self.perform::<Response>(None) {
            0 => Ok(()),
            _ => Err(CallPerformFailed.into()),
        }
    }

    /// Checks if the liquid cycle balance is sufficient to perform the call.
    fn check_liquid_cycle_balance_sufficient(&self) -> Result<(), InsufficientLiquidCycleBalance> {
        let required = self.get_cost();
        let available = crate::api::canister_liquid_cycle_balance();
        if available >= required {
            Ok(())
        } else {
            Err(InsufficientLiquidCycleBalance {
                available,
                required,
            })
        }
    }

    /// Performs the call.
    ///
    /// This is an internal helper function only for [`Self::call_oneway`] and [`CallFuture::poll`].
    ///
    /// # Arguments
    ///
    /// - `state_ptr`: An optional pointer to the internal state of the [`CallFuture`].
    ///   - If `Some`, the call will be prepared for asynchronous execution:
    ///     - `ic0.call_new` will be invoked with [`callback`] and state pointer.
    ///     - `ic0.call_on_cleanup` will be invoked with [`cleanup`].
    ///   - If `None`, the call will be prepared for oneway execution:
    ///     - `ic0.call_new` will be invoked with invalid callback functions.
    ///     - `ic0.call_on_cleanup` won't be invoked.
    ///
    /// # Returns
    ///
    /// The return value of `ic0.call_perform`.
    fn perform<R: CallbackResponse>(
        &self,
        state_opt: Option<Arc<RwLock<CallFutureState<'_, '_, R>>>>,
    ) -> u32 {
        let callee = self.canister_id.as_slice();
        let method = self.method;
        let arg = match &self.encoded_args {
            Cow::Owned(vec) => vec,
            Cow::Borrowed(r) => *r,
        };
        let state_ptr_opt = state_opt.map(Arc::<RwLock<CallFutureState<'_, '_, R>>>::into_raw);
        match state_ptr_opt {
            Some(state_ptr) => {
                // asynchronous execution
                //
                // # SAFETY:
                // - `callback` is intended as an entrypoint and therefore can be called as both reply and reject fn
                //      for ic0.call_new.
                // - `cleanup` is intended as an entrypoint and therefore can be called as cleanup fn for ic0.call_on_cleanup.
                // - `state_ptr` is a pointer created via Arc::<RwLock<CallFutureState>>::into_raw, and can therefore be passed as the userdata for
                //      `callback` and `cleanup`.
                // - if-and-only-if ic0.call_perform returns 0, exactly one(‡) of `callback` or `cleanup`
                //      receive ownership of `state_ptr`
                // - both functions deallocate `state_ptr`, and this enclosing function deallocates `state_ptr` if ic0.call_perform
                //      returns !=0, and therefore `state_ptr`'s ownership can be passed to FFI without leaking memory.
                //
                // ‡ The flow from outside the WASM runtime is that the callback runs, it traps, state is rolled back,
                //   and the cleanup callback runs afterwards. Inside the runtime, there is no difference between
                //   'state is rolled back to before the callback was called' and 'the callback was never called'.
                //   So from the code's perspective, exactly one function is called.
                unsafe {
                    cdk_rsx_sys::call_new(
                        callee,
                        method,
                        callback::<R>,
                        state_ptr as usize,
                        callback::<R>,
                        state_ptr as usize,
                    );
                    cdk_rsx_sys::call_on_cleanup(cleanup::<R>, state_ptr as usize);
                }
            }

            None => {
                cdk_rsx_sys::call_new_oneway(callee, method);
                // There is no `call_on_cleanup` invocation because:
                // - the callback does not exist, and so cannot trap to require cleanup
                // - under the current behavior of the IC, this produces an error,
                //   which would unconditionally call the cleanup callback
            }
        }
        if !arg.is_empty() {
            cdk_rsx_sys::call_data_append(arg);
        }
        if self.cycles > 0 {
            cdk_rsx_sys::call_cycles_add128(self.cycles);
        }
        if let Some(timeout_seconds) = self.timeout_seconds {
            cdk_rsx_sys::call_with_best_effort_response(timeout_seconds);
        }
        let res = cdk_rsx_sys::call_perform();
        if res == 0 && state_ptr_opt.is_some() {
            PENDING_CALLBACKS.set(
                PENDING_CALLBACKS
                    .get()
                    .checked_add(1)
                    .expect("callback count overflow"),
            );
        }
        if res != 0
            && let Some(state_ptr) = state_ptr_opt
        {
            // SAFETY:
            // - `state_ptr_opt` is `Some` if-and-only-if ic0.call_new was called with ownership of `state`
            // - by returning !=0, ic0.call_new relinquishes ownership of `state_ptr`; it will never be passed
            //      to any functions
            // therefore, there is an outstanding handle to `state`, which it is safe to deallocate
            unsafe {
                Arc::from_raw(state_ptr);
            }
        }
        res
    }
}

// # Internal =================================================================

/// Internal state for the Future when sending a call.
#[derive(Debug)]
enum CallFutureState<'m, 'a, R = Response> {
    /// The future has been constructed, and the call has not yet been performed.
    /// Needed because futures are supposed to do nothing unless polled.
    /// Polling will attempt to fire off the request. Success returns `Pending` and transitions to `Executing`,
    /// failure returns `Ready` and transitions to `PostComplete.`
    Prepared { call: Call<'m, 'a> },
    /// The call has been performed and the message is in flight. Neither callback has been called. Polling will return `Pending`.
    /// This state will transition to `Trapped` if the future is canceled because of a trap in another future.
    Executing {
        waker: Waker,
        method: MethodHandle,
        task: Option<TaskHandle>,
        response_limits: Limits,
    },
    /// `callback` has been called, so the call has been completed. This completion state has not yet been read by the user.
    /// Polling will return `Ready` and transition to `PostComplete`.
    Complete { result: Result<R, CallFailed> },
    /// The completion state of `Complete` has been returned from `poll` as `Poll::Ready`. Polling again will trap.
    PostComplete,
    /// Another trap cancelled the waiter. The outstanding callback still
    /// owns its method until the IC retires it through cleanup.
    Trapped(MethodHandle),
}

impl<R> Default for CallFutureState<'_, '_, R> {
    fn default() -> Self {
        Self::PostComplete
    }
}

/// Represents a future that resolves to the result of an inter-canister call.
///
/// This type is returned by [`IntoFuture::into_future`] when called on a [`Call`].
/// The [`Call`] type implements the [`IntoFuture`] trait, allowing it to be converted
/// into a [`CallFuture`]. The future can be awaited to retrieve the result of the call.
#[derive(Debug)]
pub struct CallFuture<'m, 'a, R = Response> {
    state: Arc<RwLock<CallFutureState<'m, 'a, R>>>,
}

impl<R: CallbackResponse> std::future::Future for CallFuture<'_, '_, R> {
    type Output = Result<R, CallFailed>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let self_ref = Pin::into_inner(self);
        let mut state = self_ref.state.write().unwrap();
        match mem::take(&mut *state) {
            CallFutureState::Prepared { call } => {
                if crate::dispatch::is_paused() {
                    return Poll::Ready(Err(DispatchPaused.into()));
                }
                if let Err(e) = call.check_liquid_cycle_balance_sufficient() {
                    *state = CallFutureState::PostComplete;
                    Poll::Ready(Err(e.into()))
                } else {
                    match call.perform(Some(self_ref.state.clone())) {
                        0 => {
                            // call_perform returns 0 means the call was successfully enqueued.
                            *state = CallFutureState::Executing {
                                waker: context.waker().clone(),
                                method: cdk_rsx_executor::extend_current_method_context(),
                                task: TaskHandle::current(),
                                response_limits: call.response_limits,
                            };
                            Poll::Pending
                        }
                        _ => {
                            *state = CallFutureState::PostComplete;
                            Poll::Ready(Err(CallPerformFailed.into()))
                        }
                    }
                }
            }
            CallFutureState::Executing {
                method,
                response_limits,
                ..
            } => {
                *state = CallFutureState::Executing {
                    waker: context.waker().clone(),
                    method,
                    task: TaskHandle::current(),
                    response_limits,
                };
                Poll::Pending
            }
            CallFutureState::Complete { result } => {
                *state = CallFutureState::PostComplete;
                Poll::Ready(result)
            }
            CallFutureState::Trapped(_) => trap("Call already trapped"),
            CallFutureState::PostComplete => trap("CallFuture polled after completing"),
        }
    }
}

impl<R> Drop for CallFuture<'_, '_, R> {
    fn drop(&mut self) {
        // If this future is dropped while is_recovering_from_trap is true,
        // then it has been canceled due to a trap in another future.
        if is_recovering_from_trap() {
            let mut state = self.state.write().unwrap();
            if let CallFutureState::Executing { method, .. } = mem::take(&mut *state) {
                *state = CallFutureState::Trapped(method);
            }
        }
    }
}

/// The reply/reject callback for `ic0.call_new`.
///
/// It dereferences the future from a raw pointer, assigns the result and calls the waker.
/// We cannot use a closure here because we pass raw pointers to the System and back.
///
/// # Safety
///
/// This function must only be passed to the IC with a pointer from `Arc::<RwLock<CallFutureState>>::into_raw` as userdata.
unsafe extern "C" fn callback<R: CallbackResponse>(env: usize) {
    PENDING_CALLBACKS.set(
        PENDING_CALLBACKS
            .get()
            .checked_sub(1)
            .expect("callback count underflow"),
    );
    let state_ptr = env as *const RwLock<CallFutureState<'_, '_, R>>;
    // SAFETY: This function is only ever called by the IC, and we only ever pass an Arc as userdata.
    let state = unsafe { Arc::from_raw(state_ptr) };
    let response_limits = match &*state.read().unwrap() {
        CallFutureState::Executing {
            response_limits, ..
        } => *response_limits,
        CallFutureState::Trapped(_) => trap("Call already trapped"),
        _ => unreachable!("callback requires an in-flight call"),
    };
    let completed_state = CallFutureState::Complete {
        result: match msg_reject_code() {
            0 => R::read(response_limits).map_err(Into::into),
            code => {
                // The conversion is safe because the code is not 0.
                Err(CallFailed::CallRejected(CallRejected {
                    raw_reject_code: code,
                    reject_message: msg_reject_msg(),
                    cleanup: false,
                }))
            }
        },
    };
    let (waker, method) = match mem::replace(&mut *state.write().unwrap(), completed_state) {
        CallFutureState::Executing { waker, method, .. } => (waker, method),
        // This future has already been cancelled and waking it will do nothing.
        // All that's left is to explicitly trap in case this is the last call being multiplexed,
        // to replace an automatic trap from not replying.
        CallFutureState::Trapped(_) => trap("Call already trapped"),
        _ => {
            unreachable!(
                "CallFutureState for in-flight calls should only be Executing or Trapped (callback)"
            )
        }
    };
    cdk_rsx_executor::in_callback_executor_context_for(method, || {
        waker.wake();
    });
}

/// The cleanup callback for `ic0.call_on_cleanup`.
///
/// This function is called when [`callback`] was just called with the same parameter, and trapped.
/// We can't guarantee internal consistency at this point, but we can at least e.g. drop mutex guards.
/// Waker is a very opaque API, so the best we can do is set a global flag and proceed normally.
///
/// # Safety
///
/// This function must only be passed to the IC with a pointer from `Arc::<RwLock<CallFutureState>>::into_raw` as userdata.
unsafe extern "C" fn cleanup<R>(env: usize) {
    PENDING_CALLBACKS.set(
        PENDING_CALLBACKS
            .get()
            .checked_sub(1)
            .expect("callback count underflow"),
    );
    let state_ptr = env as *const RwLock<CallFutureState<'_, '_, R>>;
    // SAFETY: This function is only ever called by the IC, and we only ever pass a Arc as userdata.
    let state = unsafe { Arc::from_raw(state_ptr) };
    // The default executor cancels the affected task, but a custom executor may
    // observe this result. Preserve its cleanup origin separately: the synthetic
    // reject code is not evidence of the original reply/reject disposition.
    //
    // Borrowing does not trap - the rollback from the
    // previous trap ensures that the RwLock can be borrowed again.
    let err_state = CallFutureState::Complete {
        result: Err(CallFailed::CallRejected(CallRejected::after_cleanup())),
    };
    let previous = mem::replace(&mut *state.write().unwrap(), err_state);
    let (method, task, waker) = match previous {
        CallFutureState::Executing {
            method,
            task,
            waker,
            ..
        } => (method, task, waker),
        CallFutureState::Trapped(method) => {
            // Release this method's handle in its own context. The waiter
            // is gone and other callbacks may still need the same method.
            return cdk_rsx_executor::in_trap_recovery_context_for(method, || {});
        }
        _ => {
            unreachable!(
                "CallFutureState for in-flight calls should only be Executing or Trapped (cleanup)"
            )
        }
    };
    cdk_rsx_executor::in_trap_recovery_context_for(method, || {
        drop(waker); // Custom waker destructors retain the originating memory capability context.
        cdk_rsx_executor::cancel_all_tasks_attached_to_current_method();
        if let Some(task) = task {
            cdk_rsx_executor::cancel_task(&task);
        }
    });
}

// # Internal END =============================================================

/// Panic before submitting a request when its Wire contract is not satisfied.
fn panic_when_encode_fails(err: crate::wire::Error) -> Vec<u8> {
    panic!("failed to encode args: {err}")
}

#[cfg(test)]
mod rejection_origin_tests {
    use super::*;

    #[test]
    fn paused_calls_are_refused_before_the_native_system_api_is_needed() {
        assert!(cdk_rsx_executor::dispatch::set_paused(true));
        let call = || Call::bounded_wait(Principal::anonymous(), "paused_target");
        let mut future = std::pin::pin!(call().into_future());
        let mut context = Context::from_waker(Waker::noop());
        let Poll::Ready(Err(failure @ CallFailed::DispatchPaused(_))) =
            std::future::Future::poll(future.as_mut(), &mut context)
        else {
            panic!("paused call was not refused");
        };
        let reject = call().oneway().unwrap_err();
        assert!(matches!(reject, OnewayError::DispatchPaused(_)));
        for error in [Error::from(failure), Error::from(reject)] {
            assert!(matches!(error, Error::DispatchPaused(_)));
            assert!(error.is_clean_reject());
            assert!(!error.is_immediately_retryable());
        }
        assert_eq!(pending_callbacks(), 0);
        assert!(cdk_rsx_executor::dispatch::set_paused(false));
    }

    #[test]
    fn cleanup_is_not_inferred_from_the_reject_code_or_message() {
        let observed =
            CallRejected::with_rejection(RejectCode::CanisterReject as u32, "cleanup".into());
        let cleanup = CallRejected::after_cleanup();
        assert_eq!(observed.raw_reject_code(), cleanup.raw_reject_code());
        assert_eq!(observed.reject_message(), cleanup.reject_message());
        assert!(!observed.is_cleanup());
        assert!(cleanup.is_cleanup());
        assert!(cleanup.clone().is_cleanup());
    }

    #[test]
    fn cleanup_origin_survives_call_error_conversion_and_clone() {
        let failed = CallFailed::CallRejected(CallRejected::after_cleanup());
        let Error::CallRejected(rejected) = Error::from(failed.clone()) else {
            panic!("call rejection variant changed");
        };
        assert!(rejected.is_cleanup());
        let CallFailed::CallRejected(rejected) = failed else {
            unreachable!();
        };
        assert!(rejected.is_cleanup());
    }

    #[test]
    fn inline_reply_exposes_only_the_owned_initialized_prefix() {
        for actual in [0, 1, 42, 60] {
            let reply = BufferedResponse::<60>::read_with(actual, DEFAULT_LIMITS, |out| {
                assert_eq!(out.len(), actual);
                out.fill(17);
            })
            .unwrap();
            assert_eq!(reply.as_ref(), vec![17; actual]);
        }
    }

    #[test]
    fn inline_reply_capacity_and_configured_cap_reject_before_copy() {
        for (actual, cap, expected) in [(61, 1024, 60), (5, 4, 4)] {
            let error = BufferedResponse::<60>::read_with(
                actual,
                Limits {
                    bytes: cap,
                    ..DEFAULT_LIMITS
                },
                |_| panic!("oversized callback copied bytes"),
            )
            .unwrap_err();
            assert_eq!((error.actual, error.limit), (actual, expected));
            let failure = CallFailed::from(error);
            assert!(!failure.is_clean_reject());
            assert!(!failure.is_immediately_retryable());
        }
    }

    #[test]
    fn default_call_arguments_encode_an_empty_wire_tuple() {
        let expected = crate::wire::encode(&(), DEFAULT_LIMITS).unwrap();
        let bounded = Call::bounded_wait(Principal::anonymous(), "typed");
        let unbounded = Call::unbounded_wait(Principal::anonymous(), "typed");
        assert_eq!(bounded.encoded_args.as_ref(), expected);
        assert_eq!(unbounded.encoded_args.as_ref(), expected);
        assert!(unbounded.with_raw_args(&[]).encoded_args.is_empty());
    }

    #[test]
    fn cancelled_waiter_does_not_borrow_the_inline_reply_buffer() {
        let future = Call::bounded_wait(Principal::anonymous(), "owned_reply")
            .into_future_with_response_buffer::<60>();
        let callback_owner = future.state.clone();
        *callback_owner.write().unwrap() = CallFutureState::Complete {
            result: Ok(BufferedResponse::read_with(3, DEFAULT_LIMITS, |out| {
                out.copy_from_slice(&[1, 2, 3]);
            })
            .unwrap()),
        };
        drop(future);
        let CallFutureState::Complete { result } = mem::take(&mut *callback_owner.write().unwrap())
        else {
            panic!("callback result lost with its waiter");
        };
        drop(callback_owner);
        assert_eq!(result.unwrap().as_ref(), &[1, 2, 3]);
    }
}

#[cfg(test)]
mod callback_ownership_tests {
    use super::*;
    use cdk_rsx_executor as executor;
    use std::{future::pending, rc::Rc};

    // Supply the same two owners as a successful call_perform, without an IC.
    fn inflight() -> (CallFuture<'static, 'static>, usize) {
        let state = Arc::new(RwLock::new(CallFutureState::Executing {
            method: executor::extend_current_method_context(),
            task: TaskHandle::current(),
            waker: Waker::noop().clone(),
            response_limits: DEFAULT_LIMITS,
        }));
        let env = Arc::into_raw(state.clone()) as usize;
        PENDING_CALLBACKS.set(PENDING_CALLBACKS.get() + 1);
        (CallFuture { state }, env)
    }

    #[test]
    fn trap_cancels_the_task_now_awaiting_the_call() {
        let waiter = Rc::new(());
        let (future, env) = executor::in_tracking_executor_context(inflight);
        executor::in_tracking_executor_context(|| {
            let guard = waiter.clone();
            executor::spawn_migratory(async move {
                let _guard = guard;
                let _ = future.await;
            });
        });
        assert_eq!(Rc::strong_count(&waiter), 2);
        // SAFETY: inflight supplied one callback owner. This is its only use.
        unsafe { cleanup::<Response>(env) };
        assert_eq!(Rc::strong_count(&waiter), 1);
        assert!(executor::is_idle());
    }

    #[test]
    fn cancellation_from_another_method_retires_the_original_context() {
        let (future, env) = executor::in_tracking_executor_context(|| {
            executor::spawn_protected(pending());
            inflight()
        });
        let other = executor::in_tracking_executor_context(executor::extend_current_method_context);
        executor::in_trap_recovery_context_for(other, || drop(future));
        // SAFETY: the cancelled call's callback trapped and rolled back.
        unsafe { cleanup::<Response>(env) };
        assert!(executor::is_idle());
    }

    #[test]
    fn transient_rejection_does_not_prove_absence_of_effects() {
        let rejection =
            CallRejected::with_rejection(RejectCode::SysTransient as u32, String::new());
        assert!(rejection.is_immediately_retryable());
        assert!(!rejection.is_clean_reject());
    }
}
