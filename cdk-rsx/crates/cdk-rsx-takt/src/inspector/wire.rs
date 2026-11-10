//! Function-free Wire inspection contract; field spelling follows Takt Inspector.mo.
#![allow(non_snake_case)]
use cdk_rsx::wire::{Int, Nat};
macro_rules! dto {($($item:item)*)=>{$(#[derive(Clone,Debug,cdk_rsx::WireType,serde::Deserialize, serde::Serialize)] $item)*}}
dto! {
 pub struct PageRequest {pub from:Nat,pub limit:Nat}
 pub struct ExecutionQuery {pub from:Option<Nat>,pub limit:Nat}
 pub struct ArchiveKey {pub execution:Nat,pub version:Nat}
 pub struct ArchiveQuery {pub from:Option<ArchiveKey>,pub limit:Nat}
 pub struct SnapshotQuery {pub id:Nat,pub version:Option<Nat>,pub history:Option<PageRequest>}
 pub struct HistoryQuery {pub id:Nat,pub version:Nat,pub page:PageRequest}
 pub enum Request {Definition,Executions(ExecutionQuery),Archives(ArchiveQuery),Snapshot(SnapshotQuery),History(HistoryQuery),Status(Nat),Revisions(Nat)}
 pub enum Status {Running,Blocked,DefinitionChanged,Succeeded,Failed}
 pub struct Summary {pub id:Nat,pub workflowId:String,pub version:Nat,pub status:Status,pub createdAt:Int,pub updatedAt:Int,pub finishedAt:Option<Int>}
 pub struct Page {pub items:Vec<Summary>,pub nextFrom:Option<Nat>,pub limit:Nat}
 pub struct Boundary {pub migratedAt:Int,pub toVersion:Nat}
 pub struct ArchiveSummary {pub id:Nat,pub workflowId:String,pub version:Nat,pub status:Status,pub createdAt:Int,pub updatedAt:Int,pub finishedAt:Option<Int>,pub boundary:Boundary}
 pub struct ArchivePage {pub items:Vec<ArchiveSummary>,pub nextFrom:Option<ArchiveKey>,pub limit:Nat}
 pub struct Revisions {pub versions:Vec<Nat>,pub truncated:bool,pub activeVersion:Option<Nat>}
 pub struct Bundle<S> {pub snapshot:SnapshotView,pub history:Option<HistoryPage>,pub status:Option<S>,pub boundary:Option<Boundary>}
 pub enum Response<S> {Definition(Option<GraphView>),Executions(Page),Archives(ArchivePage),Snapshot(Option<Bundle<S>>),History(Option<HistoryPage>),Status(Option<S>),Revisions(Option<Revisions>)}
 pub enum Next {Next(Nat),End}
 pub enum Safety {ReadOnly,Idempotent,Reconcile}
 pub enum Exhausted {Fail,Pause}
 pub struct Backoff {pub intervalMillis:Nat,pub backoff:Nat,pub maxDelayMillis:Nat,pub maxRetries:Nat}
 pub struct Task {pub next:Next,pub catch_:Vec<Nat>,pub retry:Vec<Backoff>,pub safety:Safety,pub timeoutMillis:Nat,pub onExhausted:Exhausted}
 pub struct Pass {pub next:Next}
 pub struct Parallel {pub branches:Vec<Nat>,pub next:Next,pub catch_:Vec<Nat>}
 pub struct Route {pub next:Nat,pub label_:String}
 pub struct Select {pub routes:Vec<Route>}
 pub enum Kind {Task(Task),Pass(Pass),Wait(Pass),Parallel(Parallel),Select(Select),Choice,Succeed,Fail}
 pub enum ExecutionMode {Local,Remote}
 pub struct StateView {pub id:Nat,pub stableId:String,pub label_:String,pub internal:bool,pub kind:Kind,pub execution:Option<ExecutionMode>,pub callTimeoutMillis:Option<Nat>}
 pub enum EdgeKind {Success,Catch,Recovery,Choice,Branch,Join}
 pub struct Edge {pub from:Nat,pub to:Nat,pub kind:EdgeKind,pub label_:String,pub order:Nat}
 pub struct GraphView {pub workflowId:String,pub version:Nat,pub start:Nat,pub states:Vec<StateView>,pub edges:Vec<Edge>}
 pub struct Field {pub name:String,pub text:String}
 pub enum Category {App,Unknown,Timeout,Capacity}
 pub struct ErrorSummary {pub category:Category,pub text:String}
 pub enum Certainty {NotStarted,Pending,Unknown,ConfirmedSuccess,ConfirmedRejection,ReportedFailure}
 pub enum BlockReason {Unknown,Timeout,RetryExhausted,StorageLimit}
 pub enum VisitStatus {Ready,Queued,Running,Received,Retrying,Waiting,Joining,Blocked(BlockReason),Completed,Failed}
 pub struct Key {pub namespace:Nat,pub execution:Nat,pub node:Nat,pub visit:Nat,pub version:Nat}
 pub struct Parent {pub node:Nat,pub branch:Nat}
 pub struct BranchProgress {pub total:Nat,pub completed:Nat,pub children:Vec<Nat>}
 pub struct Current {pub key:Key,pub nodeId:Option<Nat>,pub parent:Option<Parent>,pub status:VisitStatus,pub operationKey:Option<Key>,pub attemptCount:Nat,pub retryAt:Option<Int>,pub wakeAt:Option<Int>,pub error:Option<ErrorSummary>,pub certainty:Certainty,pub branchProgress:Option<BranchProgress>,pub details:Vec<Field>}
 pub enum ContextKind {Update,Run,Remote,Reply,Recovery,Upgrade}
 pub struct Context {pub epoch:Nat,pub id:Nat,pub kind:ContextKind}
 pub struct RemoteMetrics {pub instructions:u64,pub elapsedNanos:u64}
 pub enum Scope {Handler,Message}
 pub struct Metrics {pub remote:Option<RemoteMetrics>,pub scope:Scope,pub instructions:u64,pub startedAt:Int,pub finishedAt:Option<Int>}
 pub struct Attempt {pub metrics:Option<Metrics>,pub attempt:Nat,pub startedAt:Int,pub finishedAt:Option<Int>,pub certainty:Certainty,pub error:Option<ErrorSummary>}
 pub struct VisitParent {pub visit:Nat,pub branch:Nat}
 pub struct Visit {pub instructions:Option<u64>,pub id:Nat,pub key:Key,pub operationKey:Option<Key>,pub nodeId:Option<Nat>,pub parent:Option<VisitParent>,pub status:VisitStatus,pub enteredAt:Int,pub updatedAt:Int,pub finishedAt:Option<Int>,pub attemptCount:Nat,pub attempts:Vec<Attempt>,pub attemptsTruncated:bool,pub retryAt:Option<Int>,pub wakeAt:Option<Int>,pub error:Option<ErrorSummary>,pub certainty:Certainty,pub branchProgress:Option<BranchProgress>,pub details:Vec<Field>}
 pub struct Trace {pub session:Nat,pub since:Int,pub partial:bool}
 pub enum Tracing {Off,On(Trace)}
 pub struct Progress {pub nodeId:Nat,pub entered:Nat,pub completed:Nat,pub failed:Nat,pub lastVisit:Nat}
 pub struct HistorySummary {pub firstSequence:Nat,pub nextSequence:Nat,pub truncated:bool,pub retained:Nat,pub limit:Nat}
 pub struct Execution {pub id:Nat,pub workflowId:String,pub version:Nat,pub status:Status,pub createdAt:Int,pub updatedAt:Int,pub finishedAt:Option<Int>,pub current:Vec<Current>,pub tracing:Tracing,pub visits:Vec<Visit>,pub activeVisitIds:Vec<Nat>,pub progress:Vec<Progress>,pub visitsTruncated:bool,pub details:Vec<Field>,pub error:Option<ErrorSummary>,pub history:HistorySummary}
 pub struct SnapshotView {pub graph:Option<GraphView>,pub execution:Execution}
 pub enum ResumeSource {Manual,Resolved,Reply,Upgrade}
 pub struct AttemptStarted {pub attempt:Nat}
 pub struct AttemptFinished {pub attempt:Nat,pub certainty:Certainty}
 pub struct RetryScheduled {pub attempt:Nat,pub at:Int}
 pub struct Waiting {pub until:Int}
 pub struct Completed {pub ok:bool}
 pub struct Transition {pub from:Option<Nat>,pub to:Option<Nat>,pub kind:EdgeKind,pub order:Nat,pub label_:String}
 pub struct Fork {pub children:Vec<Nat>}
 pub struct Join {pub completed:Nat,pub total:Nat}
 pub enum EventKind {Entered,Observed,AttemptStarted(AttemptStarted),AttemptFinished(AttemptFinished),HandlerStarted(AttemptStarted),HandlerFinished(AttemptStarted),RetryScheduled(RetryScheduled),Waiting(Waiting),Blocked(BlockReason),Resumed(ResumeSource),Restored,Completed(Completed),Transition(Transition),Fork(Fork),Join(Join),ExecutionFinished(Completed),DefinitionChanged}
 pub struct Event {pub sequence:Nat,pub at:Int,pub visit:Option<Nat>,pub key:Option<Key>,pub operationKey:Option<Key>,pub nodeId:Option<Nat>,pub kind:EventKind,pub error:Option<ErrorSummary>,pub context:Option<Context>}
 pub struct HistoryPage {pub session:Option<Nat>,pub events:Vec<Event>,pub firstSequence:Nat,pub nextSequence:Nat,pub nextFrom:Option<Nat>,pub truncated:bool,pub limit:Nat}
}
