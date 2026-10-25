//! Reactor adaptation shares the exact immutable saved request bytes.
use crate::{CallTicket, Definition, Engine, ExternalAddress, Known, Reply, Transport};
use hrrt_common::{Error, PayloadSize, Result};
use hrrt_reactor::{Address, Origin, Reactor, wire::SendError};
use std::rc::Rc;
impl<D: PayloadSize + Clone, E: PayloadSize + Clone + 'static> Engine<D, E> {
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
    pub fn launch_reactor(
        &self,
        reactor: &Reactor,
        ticket: &CallTicket,
        wake: Rc<dyn Fn(Address)>,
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
        reactor: &Reactor,
        ticket: &CallTicket,
        wake: Rc<dyn Fn(Address)>,
        now: u64,
    ) -> Result<Option<SendError>> {
        if ticket.request.transport != Transport::Reactor {
            return Err(Error::InvalidInput(
                "native task sent through Reactor adapter",
            ));
        }
        let key = ticket.context.key;
        let mut operation = Vec::with_capacity(28);
        operation.extend_from_slice(&key.namespace.to_le_bytes());
        operation.extend_from_slice(&key.execution.to_le_bytes());
        operation.extend_from_slice(&key.node.to_le_bytes());
        operation.extend_from_slice(&key.visit.to_le_bytes());
        let origin = Origin {
            caller: ticket.request.caller,
            issuer: reactor.runtime_handle().canister,
            operation,
        };
        match reactor.request_encoded_until(
            ticket.request.canister,
            ticket.request.priority.into(),
            origin,
            &ticket.request.route,
            ticket.request.reader_version,
            ticket.request.args.clone(),
            ticket.request.expires_at,
            now,
        )? {
            Ok(address) => {
                self.attach_address(
                    ticket,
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
        reactor: &Reactor,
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
        reactor: &Reactor,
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
