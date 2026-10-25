//! Borrowed workflow service composition on the caller's existing actor frame.
pub mod memory;
use crate::{
    ledger, wire,
    workflows::{self, Seed, Services},
};
use cdk_rsx::Principal;
use cdk_rsx_common::Result;
use cdk_rsx_store::{Access, ModuleRef, Scope};
use cdk_rsx_takt as flow;
use std::ops::Deref;
use std::rc::Rc;
#[derive(
    Clone, Copy, Debug, cdk_rsx::WireType, serde::Deserialize, PartialEq, Eq, serde::Serialize,
)]
pub enum Workflow {
    Local,
    Parallel,
    Sequence,
    Scheduled,
    Child,
    Fanout,
    Relay,
}
pub struct Flows {
    runtime: Rc<flow::Runtime>,
    local: Rc<flow::Engine<workflows::local::data::Progress, workflows::local::data::Error>>,
    parallel:
        Rc<flow::Engine<workflows::parallel::data::Progress, workflows::parallel::data::Error>>,
    sequence:
        Rc<flow::Engine<workflows::sequence::data::Progress, workflows::sequence::data::Error>>,
    scheduled:
        Rc<flow::Engine<workflows::scheduled::data::Progress, workflows::scheduled::data::Error>>,
    child: Rc<flow::Engine<workflows::child::data::Progress, workflows::child::data::Error>>,
    fanout: Rc<flow::Engine<workflows::fanout::data::Progress, workflows::fanout::data::Error>>,
    relay: Rc<flow::Engine<workflows::relay::data::Progress, workflows::relay::data::Error>>,
    commands: Rc<ledger::Commands>,
    coordinator: Rc<flow::coordination::Coordinator>,
    reactor: Rc<cdk_rsx_reactor::Reactor>,
}
impl Flows {
    pub fn bind(
        access: &impl Access,
        reference: ModuleRef<memory::Memory>,
        concurrent: u32,
        scheduler: cdk_rsx_reactor::scheduler::Scheduler,
        commands: Rc<ledger::Commands>,
        coordinator: Rc<flow::coordination::Coordinator>,
        reactor: Rc<cdk_rsx_reactor::Reactor>,
    ) -> Result<Rc<Self>> {
        if reference.read(access, &memory::v1::KEY)?.concurrent != concurrent {
            return Err(cdk_rsx_common::Error::InvalidInput(
                "saved workflow concurrency differs",
            ));
        }
        let children = reference.children(access, &memory::v1::KEY)?;
        let settings = flow::Settings {
            max_pending: 4096,
            max_concurrent: concurrent,
            max_results: 4096,
            ..Default::default()
        };
        let runtime = flow::Runtime::bind(
            children.runtime.reference(access)?.unwrap(),
            flow::RuntimeSettings {
                max_pending: 20_000,
                max_concurrent: concurrent,
                max_physical: 40,
            },
            scheduler,
        )?;
        Ok(Rc::new(Self {
            local: Rc::new(flow::Engine::bind(
                children.local.reference(access)?.unwrap(),
                1,
                workflows::local::generated::settings(settings),
                runtime.clone(),
            )?),
            parallel: Rc::new(flow::Engine::bind(
                children.parallel.reference(access)?.unwrap(),
                2,
                workflows::parallel::generated::settings(settings),
                runtime.clone(),
            )?),
            sequence: Rc::new(flow::Engine::bind(
                children.sequence.reference(access)?.unwrap(),
                3,
                workflows::sequence::generated::settings(settings),
                runtime.clone(),
            )?),
            scheduled: Rc::new(flow::Engine::bind(
                children.scheduled.reference(access)?.unwrap(),
                4,
                workflows::scheduled::generated::settings(settings),
                runtime.clone(),
            )?),
            child: Rc::new(flow::Engine::bind(
                children.child.reference(access)?.unwrap(),
                5,
                workflows::child::generated::settings(settings),
                runtime.clone(),
            )?),
            fanout: Rc::new(flow::Engine::bind(
                children.fanout.reference(access)?.unwrap(),
                6,
                workflows::fanout::generated::settings(settings),
                runtime.clone(),
            )?),
            relay: Rc::new(flow::Engine::bind(
                children.relay.reference(access)?.unwrap(),
                7,
                workflows::relay::generated::settings(settings),
                runtime.clone(),
            )?),
            runtime,
            commands,
            coordinator,
            reactor,
        }))
    }
    pub fn local(
        &self,
    ) -> &Rc<flow::Engine<workflows::local::data::Progress, workflows::local::data::Error>> {
        &self.local
    }
    pub fn parallel(
        &self,
    ) -> &Rc<flow::Engine<workflows::parallel::data::Progress, workflows::parallel::data::Error>>
    {
        &self.parallel
    }
    pub fn sequence(
        &self,
    ) -> &Rc<flow::Engine<workflows::sequence::data::Progress, workflows::sequence::data::Error>>
    {
        &self.sequence
    }
    pub fn scheduled(
        &self,
    ) -> &Rc<flow::Engine<workflows::scheduled::data::Progress, workflows::scheduled::data::Error>>
    {
        &self.scheduled
    }
    pub fn child(
        &self,
    ) -> &Rc<flow::Engine<workflows::child::data::Progress, workflows::child::data::Error>> {
        &self.child
    }
    pub fn fanout(
        &self,
    ) -> &Rc<flow::Engine<workflows::fanout::data::Progress, workflows::fanout::data::Error>> {
        &self.fanout
    }
    pub fn relay(
        &self,
    ) -> &Rc<flow::Engine<workflows::relay::data::Progress, workflows::relay::data::Error>> {
        &self.relay
    }
    pub fn runtime(&self) -> &Rc<flow::Runtime> {
        &self.runtime
    }
    pub fn reactor(&self) -> &Rc<cdk_rsx_reactor::Reactor> {
        &self.reactor
    }
    pub fn coordinator(&self) -> &Rc<flow::coordination::Coordinator> {
        &self.coordinator
    }
    pub fn start_drivers(self: &Rc<Self>, store: cdk_rsx_store::Store) -> Result<()> {
        flow::driver::attach(
            store.clone(),
            self.local.clone(),
            factories::local::Factory(self.clone()),
            self.reactor.clone(),
            |_| workflows::local::data::Error::Transport,
        )?;
        flow::driver::attach(
            store.clone(),
            self.parallel.clone(),
            factories::parallel::Factory(self.clone()),
            self.reactor.clone(),
            |_| workflows::parallel::data::Error::Transport,
        )?;
        flow::driver::attach(
            store.clone(),
            self.sequence.clone(),
            factories::sequence::Factory(self.clone()),
            self.reactor.clone(),
            |_| workflows::sequence::data::Error::Transport,
        )?;
        flow::driver::attach(
            store.clone(),
            self.scheduled.clone(),
            factories::scheduled::Factory(self.clone()),
            self.reactor.clone(),
            |_| workflows::scheduled::data::Error::Transport,
        )?;
        flow::driver::attach(
            store.clone(),
            self.child.clone(),
            factories::child::Factory(self.clone()),
            self.reactor.clone(),
            |_| workflows::child::data::Error::Transport,
        )?;
        flow::driver::attach(
            store.clone(),
            self.fanout.clone(),
            factories::fanout::Factory(self.clone()),
            self.reactor.clone(),
            |_| workflows::fanout::data::Error::Transport,
        )?;
        flow::driver::attach(
            store.clone(),
            self.relay.clone(),
            factories::relay::Factory(self.clone()),
            self.reactor.clone(),
            |_| workflows::relay::data::Error::Transport,
        )?;
        Ok(())
    }
}
pub struct FlowsView<'a, A: Access> {
    service: &'a Flows,
    access: &'a A,
}
impl<A: Access> Copy for FlowsView<'_, A> {}
impl<A: Access> Clone for FlowsView<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: Access> Deref for FlowsView<'_, A> {
    type Target = Flows;
    fn deref(&self) -> &Flows {
        self.service
    }
}
#[cdk_rsx::service_view(view = FlowsView<'a, A>)]
impl Flows {
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> FlowsView<'a, A> {
        FlowsView {
            service: self,
            access,
        }
    }
}
impl<A: Access> FlowsView<'_, A> {
    pub fn local(
        &self,
    ) -> flow::EngineView<'_, A, workflows::local::data::Progress, workflows::local::data::Error>
    {
        cdk_rsx_store::binding::Service::view(&self.service.local, self.access)
    }
    pub fn parallel(
        &self,
    ) -> flow::EngineView<
        '_,
        A,
        workflows::parallel::data::Progress,
        workflows::parallel::data::Error,
    > {
        self.service.parallel.view(self.access)
    }
    pub fn sequence(
        &self,
    ) -> flow::EngineView<
        '_,
        A,
        workflows::sequence::data::Progress,
        workflows::sequence::data::Error,
    > {
        self.service.sequence.view(self.access)
    }
    pub fn scheduled(
        &self,
    ) -> flow::EngineView<
        '_,
        A,
        workflows::scheduled::data::Progress,
        workflows::scheduled::data::Error,
    > {
        self.service.scheduled.view(self.access)
    }
    pub fn child(
        &self,
    ) -> flow::EngineView<'_, A, workflows::child::data::Progress, workflows::child::data::Error>
    {
        self.service.child.view(self.access)
    }
    pub fn fanout(
        &self,
    ) -> flow::EngineView<'_, A, workflows::fanout::data::Progress, workflows::fanout::data::Error>
    {
        self.service.fanout.view(self.access)
    }
    pub fn relay(
        &self,
    ) -> flow::EngineView<'_, A, workflows::relay::data::Progress, workflows::relay::data::Error>
    {
        self.service.relay.view(self.access)
    }
    pub fn runtime(&self) -> flow::runtime::RuntimeView<'_, A> {
        cdk_rsx_store::binding::Service::view(&self.service.runtime, self.access)
    }
    pub fn reactor(&self) -> cdk_rsx_reactor::ReactorView<'_, A> {
        cdk_rsx_store::binding::Service::view(&self.service.reactor, self.access)
    }
    pub fn coordinator(&self) -> flow::coordination::CoordinatorView<'_, A> {
        cdk_rsx_store::binding::Service::view(&self.service.coordinator, self.access)
    }
}
impl<'s> Services for FlowsView<'_, Scope<'s>> {
    type Coordinator<'a>
        = flow::coordination::CoordinatorView<'a, Scope<'s>>
    where
        Self: 'a;
    fn coordinator(&self) -> Self::Coordinator<'_> {
        cdk_rsx_store::binding::Service::view(&self.service.coordinator, self.access)
    }
    fn reactor(&self) -> flow::ReactorContext {
        let runtime = self.service.reactor.runtime_handle();
        flow::ReactorContext {
            reader_version: runtime.reader_version,
            priority: flow::Priority::Interactive,
            caller: runtime.canister,
        }
    }
    fn dispatch(
        &self,
        caller: Principal,
        now: u64,
        command: wire::Command,
    ) -> Result<wire::DispatchResult> {
        self.service
            .commands
            .view(self.access)
            .dispatch(caller, now, command)
    }
    fn accepts_peer(&self, peer: Principal) -> bool {
        self.service
            .reactor
            .view(self.access)
            .authorized(peer)
            .expect("peer list storage")
    }
}
impl<'a, 's> FlowsView<'a, Scope<'s>> {
    pub fn local_definition(
        &self,
    ) -> workflows::local::generated::Workflow<workflows::local::operations::Operations<Self>> {
        workflows::local::generated::Workflow::new(workflows::local::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn parallel_definition(
        &self,
    ) -> workflows::parallel::generated::Workflow<workflows::parallel::operations::Operations<Self>>
    {
        workflows::parallel::generated::Workflow::new(
            workflows::parallel::operations::Operations::new(self.clone()),
        )
    }
    pub fn sequence_definition(
        &self,
    ) -> workflows::sequence::generated::Workflow<workflows::sequence::operations::Operations<Self>>
    {
        workflows::sequence::generated::Workflow::new(
            workflows::sequence::operations::Operations::new(self.clone()),
        )
    }
    pub fn scheduled_definition(
        &self,
    ) -> workflows::scheduled::generated::Workflow<workflows::scheduled::operations::Operations<Self>>
    {
        workflows::scheduled::generated::Workflow::new(
            workflows::scheduled::operations::Operations::new(self.clone()),
        )
    }
    pub fn child_definition(
        &self,
    ) -> workflows::child::generated::Workflow<workflows::child::operations::Operations<Self>> {
        workflows::child::generated::Workflow::new(workflows::child::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn fanout_definition(
        &self,
    ) -> workflows::fanout::generated::Workflow<workflows::fanout::operations::Operations<Self>>
    {
        workflows::fanout::generated::Workflow::new(workflows::fanout::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn relay_definition(
        &self,
    ) -> workflows::relay::generated::Workflow<workflows::relay::operations::Operations<Self>> {
        workflows::relay::generated::Workflow::new(workflows::relay::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn start(&self, kind: Workflow, input: Seed, now: u64) -> flow::Outcome<u64> {
        match kind {
            Workflow::Local => self.local().send(
                &self.local_definition(),
                workflows::local::data::Progress::Request(input.into()),
                now,
                32,
            ),
            Workflow::Parallel => self.parallel().send(
                &self.parallel_definition(),
                workflows::parallel::data::Progress::Request(input.into()),
                now,
                32,
            ),
            Workflow::Sequence => self.sequence().send(
                &self.sequence_definition(),
                workflows::sequence::data::Progress::Request(input.into()),
                now,
                32,
            ),
            Workflow::Scheduled => self.scheduled().send(
                &self.scheduled_definition(),
                workflows::scheduled::data::Progress::Request(input.into()),
                now,
                32,
            ),
            Workflow::Child => self.child().send(
                &self.child_definition(),
                workflows::child::data::Progress::Request(input.into()),
                now,
                32,
            ),
            Workflow::Fanout => self.fanout().send(
                &self.fanout_definition(),
                workflows::fanout::data::Progress::Request(input.into()),
                now,
                32,
            ),
            Workflow::Relay => self.relay().send(
                &self.relay_definition(),
                workflows::relay::data::Progress::Request(input.into()),
                now,
                32,
            ),
        }
    }
    pub fn configure_tracing(&self, kind: Workflow, enabled: bool) -> Result<()> {
        match kind {
            Workflow::Local => self.local().configure_tracing(enabled),
            Workflow::Parallel => self.parallel().configure_tracing(enabled),
            Workflow::Sequence => self.sequence().configure_tracing(enabled),
            Workflow::Scheduled => self.scheduled().configure_tracing(enabled),
            Workflow::Child => self.child().configure_tracing(enabled),
            Workflow::Fanout => self.fanout().configure_tracing(enabled),
            Workflow::Relay => self.relay().configure_tracing(enabled),
        }
    }
    pub fn signal(
        &self,
        key: flow::Key,
        producer: Principal,
        bytes: &[u8],
        now: u64,
    ) -> flow::Outcome<()> {
        if key.namespace != self.child().namespace()? {
            return Ok(Err(flow::Problem::InvalidEvent));
        }
        self.child()
            .signal(&self.child_definition(), key, producer, bytes, now)
    }
    pub fn scheduled_receive(
        &self,
        context: cdk_rsx_reactor::Context,
        bytes: &[u8],
        now: u64,
    ) -> Result<cdk_rsx_reactor::Decision<Vec<u8>>> {
        let def = self.scheduled_definition();
        def.receive(&self.reactor(), context, bytes, |input| {
            self.scheduled().send(&def, input, now, 32)
        })
    }
}

#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct CatalogEntry {
    pub tag: String,
    #[serde(rename = "workflowId")]
    pub workflow_id: String,
    pub version: cdk_rsx::wire::Nat,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum InspectionRequest {
    Catalog,
    Local(flow::inspector::Request),
    Parallel(flow::inspector::Request),
    Sequence(flow::inspector::Request),
    Scheduled(flow::inspector::Request),
    Child(flow::inspector::Request),
    Fanout(flow::inspector::Request),
    Relay(flow::inspector::Request),
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum InspectionResponse {
    Catalog(Vec<CatalogEntry>),
    Local(flow::inspector::Response<workflows::local::rules::Status>),
    Parallel(flow::inspector::Response<workflows::parallel::rules::Status>),
    Sequence(flow::inspector::Response<workflows::sequence::rules::Status>),
    Scheduled(flow::inspector::Response<workflows::scheduled::rules::Status>),
    Child(flow::inspector::Response<workflows::child::rules::Status>),
    Fanout(flow::inspector::Response<workflows::fanout::rules::Status>),
    Relay(flow::inspector::Response<workflows::relay::rules::Status>),
}
impl<A: Access> FlowsView<'_, A> {
    pub fn runtime_handle(&self) -> Rc<flow::Runtime> {
        self.local().runtime_handle()
    }
    pub fn inspect(
        &self,
        caller: Principal,
        request: InspectionRequest,
        now: u64,
    ) -> Result<InspectionResponse> {
        macro_rules! inspect {
            ($module:ident,$request:expr) => {
                flow::inspector::route(
                    &self.$module(),
                    &workflows::$module::generated::profile(),
                    caller,
                    $request,
                    now,
                )?
            };
        }
        Ok(match request {
            InspectionRequest::Catalog => InspectionResponse::Catalog(vec![
                CatalogEntry {
                    tag: "Local".into(),
                    workflow_id: workflows::local::generated::WORKFLOW_ID.into(),
                    version: workflows::local::generated::DEFINITION_VERSION.into(),
                },
                CatalogEntry {
                    tag: "Parallel".into(),
                    workflow_id: workflows::parallel::generated::WORKFLOW_ID.into(),
                    version: workflows::parallel::generated::DEFINITION_VERSION.into(),
                },
                CatalogEntry {
                    tag: "Sequence".into(),
                    workflow_id: workflows::sequence::generated::WORKFLOW_ID.into(),
                    version: workflows::sequence::generated::DEFINITION_VERSION.into(),
                },
                CatalogEntry {
                    tag: "Scheduled".into(),
                    workflow_id: workflows::scheduled::generated::WORKFLOW_ID.into(),
                    version: workflows::scheduled::generated::DEFINITION_VERSION.into(),
                },
                CatalogEntry {
                    tag: "Child".into(),
                    workflow_id: workflows::child::generated::WORKFLOW_ID.into(),
                    version: workflows::child::generated::DEFINITION_VERSION.into(),
                },
                CatalogEntry {
                    tag: "Fanout".into(),
                    workflow_id: workflows::fanout::generated::WORKFLOW_ID.into(),
                    version: workflows::fanout::generated::DEFINITION_VERSION.into(),
                },
                CatalogEntry {
                    tag: "Relay".into(),
                    workflow_id: workflows::relay::generated::WORKFLOW_ID.into(),
                    version: workflows::relay::generated::DEFINITION_VERSION.into(),
                },
            ]),
            InspectionRequest::Local(query) => InspectionResponse::Local(inspect!(local, query)),
            InspectionRequest::Parallel(query) => {
                InspectionResponse::Parallel(inspect!(parallel, query))
            }
            InspectionRequest::Sequence(query) => {
                InspectionResponse::Sequence(inspect!(sequence, query))
            }
            InspectionRequest::Scheduled(query) => {
                InspectionResponse::Scheduled(inspect!(scheduled, query))
            }
            InspectionRequest::Child(query) => InspectionResponse::Child(inspect!(child, query)),
            InspectionRequest::Fanout(query) => InspectionResponse::Fanout(inspect!(fanout, query)),
            InspectionRequest::Relay(query) => InspectionResponse::Relay(inspect!(relay, query)),
        })
    }
}

mod factories {
    use super::*;
    pub mod local {
        use super::*;
        pub struct Factory(pub Rc<Flows>);
        impl flow::DefinitionFactory for Factory {
            type Data = workflows::local::data::Progress;
            type Error = workflows::local::data::Error;
            type View<'a, 's>
                = workflows::local::generated::Workflow<
                workflows::local::operations::Operations<FlowsView<'a, Scope<'s>>>,
            >
            where
                Self: 'a,
                's: 'a;
            fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
                self.0.view(scope).local_definition()
            }
        }
    }
    pub mod parallel {
        use super::*;
        pub struct Factory(pub Rc<Flows>);
        impl flow::DefinitionFactory for Factory {
            type Data = workflows::parallel::data::Progress;
            type Error = workflows::parallel::data::Error;
            type View<'a, 's>
                = workflows::parallel::generated::Workflow<
                workflows::parallel::operations::Operations<FlowsView<'a, Scope<'s>>>,
            >
            where
                Self: 'a,
                's: 'a;
            fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
                self.0.view(scope).parallel_definition()
            }
        }
    }
    pub mod sequence {
        use super::*;
        pub struct Factory(pub Rc<Flows>);
        impl flow::DefinitionFactory for Factory {
            type Data = workflows::sequence::data::Progress;
            type Error = workflows::sequence::data::Error;
            type View<'a, 's>
                = workflows::sequence::generated::Workflow<
                workflows::sequence::operations::Operations<FlowsView<'a, Scope<'s>>>,
            >
            where
                Self: 'a,
                's: 'a;
            fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
                self.0.view(scope).sequence_definition()
            }
        }
    }
    pub mod scheduled {
        use super::*;
        pub struct Factory(pub Rc<Flows>);
        impl flow::DefinitionFactory for Factory {
            type Data = workflows::scheduled::data::Progress;
            type Error = workflows::scheduled::data::Error;
            type View<'a, 's>
                = workflows::scheduled::generated::Workflow<
                workflows::scheduled::operations::Operations<FlowsView<'a, Scope<'s>>>,
            >
            where
                Self: 'a,
                's: 'a;
            fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
                self.0.view(scope).scheduled_definition()
            }
        }
    }
    pub mod child {
        use super::*;
        pub struct Factory(pub Rc<Flows>);
        impl flow::DefinitionFactory for Factory {
            type Data = workflows::child::data::Progress;
            type Error = workflows::child::data::Error;
            type View<'a, 's>
                = workflows::child::generated::Workflow<
                workflows::child::operations::Operations<FlowsView<'a, Scope<'s>>>,
            >
            where
                Self: 'a,
                's: 'a;
            fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
                self.0.view(scope).child_definition()
            }
        }
    }
    pub mod fanout {
        use super::*;
        pub struct Factory(pub Rc<Flows>);
        impl flow::DefinitionFactory for Factory {
            type Data = workflows::fanout::data::Progress;
            type Error = workflows::fanout::data::Error;
            type View<'a, 's>
                = workflows::fanout::generated::Workflow<
                workflows::fanout::operations::Operations<FlowsView<'a, Scope<'s>>>,
            >
            where
                Self: 'a,
                's: 'a;
            fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
                self.0.view(scope).fanout_definition()
            }
        }
    }
    pub mod relay {
        use super::*;
        pub struct Factory(pub Rc<Flows>);
        impl flow::DefinitionFactory for Factory {
            type Data = workflows::relay::data::Progress;
            type Error = workflows::relay::data::Error;
            type View<'a, 's>
                = workflows::relay::generated::Workflow<
                workflows::relay::operations::Operations<FlowsView<'a, Scope<'s>>>,
            >
            where
                Self: 'a,
                's: 'a;
            fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
                self.0.view(scope).relay_definition()
            }
        }
    }
}
