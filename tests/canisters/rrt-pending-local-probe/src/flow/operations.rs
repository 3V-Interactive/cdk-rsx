use super::{CONTRACT, Progress, generated};
use crate::probe::Probe;
use cdk_rsx_store::Scope;
use cdk_rsx_takt::{
    Context, Port, Priority, RemoteOperation, RemotePreparation, Reply, Request, Safety,
    Transport,
};

#[derive(Clone, Copy)]
pub struct Operations<'a, 's> {
    pub(super) probe: &'a Probe,
    pub(super) scope: &'a Scope<'s>,
}

impl generated::Bindings for Operations<'_, '_> {
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some(CONTRACT);
    type OperationEcho<'a> = Self where Self: 'a;
    fn echo(&self) -> Self {
        *self
    }
}

impl RemoteOperation<Progress, u32> for Operations<'_, '_> {
    const SAFETY: Safety = Safety::Reconcile;
    type Input = u64;
    type Output = u64;

    fn input(&self) -> Port<Progress, u64> {
        generated::ports::value()
    }
    fn output(&self) -> Port<Progress, u64> {
        generated::ports::value()
    }
    fn prepare(&self, _: &Context, _: &u64) -> RemotePreparation<u64, u32> {
        RemotePreparation::Request(Request {
            canister: crate::checked(self.probe.read(self.scope)).peer,
            caller: crate::self_id(),
            route: "native_echo".into(),
            reader_version: 1,
            args: 700u64.to_le_bytes().to_vec().into(),
            expires_at: None,
            transport: Transport::NativeUpdate,
            priority: Priority::Interactive,
        })
    }
    fn reply(&self, _: &u64, bytes: &[u8], _: &Context) -> Reply<u64, u32> {
        if crate::checked(self.probe.read(self.scope)).fault_reply {
            crate::checked(self.probe.write(self.scope)).sentinel = 999;
            cdk_rsx::trap("intentional pending-local mapper rollback");
        }
        Reply::Ok(u64::from_le_bytes(bytes.try_into().unwrap()))
    }
}
