//! Ordinary heap application composition. Business state stays behind Commands.
use crate::{
    ledger, wire,
    workflows::{self, Seed, Services},
};
use cdk_rsx::Principal;
use hrrt_common::Result;
use hrrt_takt as flow;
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
    reactor: Rc<hrrt_reactor::Reactor>,
}
impl Flows {
    pub fn new(
        concurrent: u32,
        scheduler: hrrt_reactor::scheduler::Scheduler,
        commands: Rc<ledger::Commands>,
        coordinator: Rc<flow::coordination::Coordinator>,
        reactor: Rc<hrrt_reactor::Reactor>,
    ) -> Result<Rc<Self>> {
        let settings = flow::Settings {
            max_pending: 4096,
            max_concurrent: concurrent,
            max_results: 4096,
            ..Default::default()
        };
        let runtime = flow::Runtime::new(
            flow::RuntimeSettings {
                max_pending: 20_000,
                max_concurrent: concurrent,
                max_physical: 40,
            },
            scheduler,
        )?;
        Ok(Rc::new(Self {
            local: Rc::new(flow::Engine::new(
                1,
                workflows::local::generated::settings(settings),
                runtime.clone(),
            )?),
            parallel: Rc::new(flow::Engine::new(
                2,
                workflows::parallel::generated::settings(settings),
                runtime.clone(),
            )?),
            sequence: Rc::new(flow::Engine::new(
                3,
                workflows::sequence::generated::settings(settings),
                runtime.clone(),
            )?),
            scheduled: Rc::new(flow::Engine::new(
                4,
                workflows::scheduled::generated::settings(settings),
                runtime.clone(),
            )?),
            child: Rc::new(flow::Engine::new(
                5,
                workflows::child::generated::settings(settings),
                runtime.clone(),
            )?),
            fanout: Rc::new(flow::Engine::new(
                6,
                workflows::fanout::generated::settings(settings),
                runtime.clone(),
            )?),
            relay: Rc::new(flow::Engine::new(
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
    pub fn reactor(&self) -> &Rc<hrrt_reactor::Reactor> {
        &self.reactor
    }
    pub fn coordinator(&self) -> &Rc<flow::coordination::Coordinator> {
        &self.coordinator
    }
    pub fn start_drivers(self: &Rc<Self>) -> Result<()> {
        flow::driver::attach(
            self.local.clone(),
            self.local_definition(),
            self.reactor.clone(),
            |_| workflows::local::data::Error::Transport,
        )?;
        flow::driver::attach(
            self.parallel.clone(),
            self.parallel_definition(),
            self.reactor.clone(),
            |_| workflows::parallel::data::Error::Transport,
        )?;
        flow::driver::attach(
            self.sequence.clone(),
            self.sequence_definition(),
            self.reactor.clone(),
            |_| workflows::sequence::data::Error::Transport,
        )?;
        flow::driver::attach(
            self.scheduled.clone(),
            self.scheduled_definition(),
            self.reactor.clone(),
            |_| workflows::scheduled::data::Error::Transport,
        )?;
        flow::driver::attach(
            self.child.clone(),
            self.child_definition(),
            self.reactor.clone(),
            |_| workflows::child::data::Error::Transport,
        )?;
        flow::driver::attach(
            self.fanout.clone(),
            self.fanout_definition(),
            self.reactor.clone(),
            |_| workflows::fanout::data::Error::Transport,
        )?;
        flow::driver::attach(
            self.relay.clone(),
            self.relay_definition(),
            self.reactor.clone(),
            |_| workflows::relay::data::Error::Transport,
        )?;
        Ok(())
    }
}
impl Services for Rc<Flows> {
    type Coordinator<'a>
        = &'a flow::coordination::Coordinator
    where
        Self: 'a;
    fn coordinator(&self) -> Self::Coordinator<'_> {
        self.coordinator.as_ref()
    }
    fn reactor(&self) -> flow::ReactorContext {
        let runtime = self.reactor.as_ref().runtime_handle();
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
        self.commands.dispatch(caller, now, command)
    }
    fn accepts_peer(&self, peer: Principal) -> bool {
        self.reactor
            .as_ref()
            .authorized(peer)
            .expect("peer list storage")
    }
}
impl Flows {
    pub fn local_definition(
        self: &Rc<Self>,
    ) -> workflows::local::generated::Workflow<workflows::local::operations::Operations<Rc<Self>>>
    {
        workflows::local::generated::Workflow::new(workflows::local::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn parallel_definition(
        self: &Rc<Self>,
    ) -> workflows::parallel::generated::Workflow<
        workflows::parallel::operations::Operations<Rc<Self>>,
    > {
        workflows::parallel::generated::Workflow::new(
            workflows::parallel::operations::Operations::new(self.clone()),
        )
    }
    pub fn sequence_definition(
        self: &Rc<Self>,
    ) -> workflows::sequence::generated::Workflow<
        workflows::sequence::operations::Operations<Rc<Self>>,
    > {
        workflows::sequence::generated::Workflow::new(
            workflows::sequence::operations::Operations::new(self.clone()),
        )
    }
    pub fn scheduled_definition(
        self: &Rc<Self>,
    ) -> workflows::scheduled::generated::Workflow<
        workflows::scheduled::operations::Operations<Rc<Self>>,
    > {
        workflows::scheduled::generated::Workflow::new(
            workflows::scheduled::operations::Operations::new(self.clone()),
        )
    }
    pub fn child_definition(
        self: &Rc<Self>,
    ) -> workflows::child::generated::Workflow<workflows::child::operations::Operations<Rc<Self>>>
    {
        workflows::child::generated::Workflow::new(workflows::child::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn fanout_definition(
        self: &Rc<Self>,
    ) -> workflows::fanout::generated::Workflow<workflows::fanout::operations::Operations<Rc<Self>>>
    {
        workflows::fanout::generated::Workflow::new(workflows::fanout::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn relay_definition(
        self: &Rc<Self>,
    ) -> workflows::relay::generated::Workflow<workflows::relay::operations::Operations<Rc<Self>>>
    {
        workflows::relay::generated::Workflow::new(workflows::relay::operations::Operations::new(
            self.clone(),
        ))
    }
    pub fn start(self: &Rc<Self>, kind: Workflow, input: Seed, now: u64) -> flow::Outcome<u64> {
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
        self: &Rc<Self>,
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
        self: &Rc<Self>,
        context: hrrt_reactor::Context,
        bytes: &[u8],
        now: u64,
    ) -> Result<hrrt_reactor::Decision<Vec<u8>>> {
        let def = self.scheduled_definition();
        def.receive(self.reactor.as_ref(), context, bytes, |input| {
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
impl Flows {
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
                    self.$module(),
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
