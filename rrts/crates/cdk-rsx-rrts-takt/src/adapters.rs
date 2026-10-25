//! Reactor adaptation shares the exact immutable saved request bytes.
use crate::{
    CallTicket, Context, Definition, Engine, EngineView, ExternalAddress, Known, PayloadContract, Reply,
};
use cdk_rsx_common::{Error, PayloadSize, Result};
use cdk_rsx_reactor::{Address, Origin, Reactor, wire::SendError};
use cdk_rsx_store::Scope;
use std::rc::Rc;
impl<D: PayloadContract + PayloadSize + Clone, E: PayloadContract + PayloadSize + Clone>
    Engine<D, E>
{
    /// Bind once with the workflow driver. Registration is transient and never
    /// retains a heap borrow; the completion wake must weakly reference its host.
    #[doc(hidden)]
    pub fn bind_coordinated(
        &self,
        reactor: Rc<Reactor>,
        wake: crate::driver::Wake,
        send_error: fn(SendError) -> E,
    ) -> Result<()> {
        self.runtime_handle().bind_coordinated(
            self.namespace()?,
            crate::runtime::Coordinated {
                reactor,
                wake,
                send_error,
            },
        )
    }
}
impl<'a, 's, D: PayloadContract + PayloadSize + Clone, E: PayloadContract + PayloadSize + Clone>
    EngineView<'a, Scope<'s>, D, E>
{
    pub fn launch_reactor(
        &self,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        ticket: &CallTicket,
        wake: Rc<dyn for<'callback> Fn(&Scope<'callback>, Address)>,
        send_error: impl FnOnce(SendError) -> E,
        now: u64,
    ) -> Result<()> {
        if let Some(error) = self.request_reactor(reactor, ticket, wake, now)? {
            self.reply(ticket, Reply::Err(send_error(error)), now)?;
        }
        Ok(())
    }
    pub(crate) fn request_reactor(
        &self,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        ticket: &CallTicket,
        wake: Rc<dyn for<'callback> Fn(&Scope<'callback>, Address)>,
        now: u64,
    ) -> Result<Option<SendError>> {
        let request = self.reactor_request(ticket)?;
        self.request_reactor_prepared(reactor, &ticket.context, &request, wake, now)
    }
    /// The engine just published this exact task and invokes this method
    /// synchronously, before any application callback can retire its request.
    pub(crate) fn request_reactor_prepared(
        &self,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        context: &Context,
        request: &crate::memory::current::SavedRequest,
        wake: Rc<dyn for<'callback> Fn(&Scope<'callback>, Address)>,
        now: u64,
    ) -> Result<Option<SendError>> {
        let key = context.key;
        let mut operation = Vec::with_capacity(28);
        operation.extend_from_slice(&key.namespace.to_le_bytes());
        operation.extend_from_slice(&key.execution.to_le_bytes());
        operation.extend_from_slice(&key.node.to_le_bytes());
        operation.extend_from_slice(&key.visit.to_le_bytes());
        let origin = Origin {
            caller: request.caller,
            issuer: reactor.runtime_handle().canister,
            operation,
        };
        match reactor.request_encoded_until(
            request.canister,
            request.priority.into(),
            origin,
            request.route.as_str(),
            request.reader_version,
            request.args.share(),
            request.expires_at.into_option(),
            now,
        )? {
            Ok(address) => {
                self.attach_reactor_address(
                    context,
                    ExternalAddress {
                        canister: address.canister,
                        id: address.id,
                    },
                )?
                .map_err(|_| Error::Corrupt("new Reactor request lost its task"))?;
                reactor.watch(address, wake)?;
            }
            Err(error) => return Ok(Some(error)),
        }
        Ok(None)
    }
    pub fn receive_reactor<F: Definition<Data = D, Error = E>>(
        &self,
        def: &F,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        ticket: &CallTicket,
        address: Address,
        now: u64,
    ) -> Result<bool> {
        self.receive_address(
            def,
            reactor,
            crate::driver::Target {
                key: ticket.context.key,
                attempt: ticket.context.attempt,
                address,
            },
            now,
        )
    }
    pub fn resolve_reactor(
        &self,
        reactor: &cdk_rsx_reactor::ReactorView<'_, Scope<'_>>,
        key: crate::Key,
        result: Known<D, E>,
        now: u64,
    ) -> crate::Outcome<()> {
        let (_, address) = match self.resolution_task(key, now)? {
            Ok(v) => v,
            Err(p) => return Ok(Err(p)),
        };
        let result = self.resolve(key, result, now)?;
        if result.is_ok() {
            if let Some(a) = address {
                reactor.fence(Address {
                    canister: a.canister,
                    id: a.id,
                })?;
                self.clear_address(key, a)?;
            }
        }
        Ok(result)
    }
}
