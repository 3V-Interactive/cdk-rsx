//! Native size evidence using the actual seven Fourcans payload contracts and
//! the production Takt rows compiled by the enclosing standalone fixture.
use crate::memory::current::{Cell, Execution, Node, NodeTable, PayloadContract, SavedRequest, Task};
use cdk_rsx_common::hylix::{Payload, Rc, SharedSlice};
use cdk_rsx_engine_hylix::Codec;

#[path = "../../../../bench/fourcans/src/workflows/child/memory/v1.rs"]
mod child;
#[path = "../../../../bench/fourcans/src/workflows/fanout/memory/v1.rs"]
mod fanout;
#[path = "../../../../bench/fourcans/src/workflows/local/memory/v1.rs"]
mod local;
#[path = "../../../../bench/fourcans/src/workflows/parallel/memory/v1.rs"]
mod parallel;
#[path = "../../../../bench/fourcans/src/workflows/relay/memory/v1.rs"]
mod relay;
#[path = "../../../../bench/fourcans/src/workflows/scheduled/memory/v1.rs"]
mod scheduled;
#[path = "../../../../bench/fourcans/src/workflows/sequence/memory/v1.rs"]
mod sequence;

fn row<T: Codec>(workflow: &str, value: &str) {
    println!("carrier-layout,{workflow},{value},{},{}", size_of::<T>(), T::SIZE);
}
fn workflow<D: PayloadContract, E: PayloadContract>(name: &str) {
    println!("carrier-layout,{name},Progress,{},wire", size_of::<D>());
    row::<Payload<D>>(name, "Payload<Progress>");
    row::<Payload<E>>(name, "Payload<Error>");
    row::<Task<D, E>>(name, "Task");
    row::<Node<D, E>>(name, "Node");
    row::<Execution<D, E>>(name, "Execution");
    row::<Cell<NodeTable<D, E>>>(name, "NodeCell");
}

#[test]
fn actual_fourcans_native_and_encoded_sizes() {
    println!("carrier-layout,workflow,value,native-bytes,encoded-bytes");
    workflow::<child::Progress, child::Error>("child");
    workflow::<fanout::Progress, fanout::Error>("fanout");
    workflow::<local::Progress, local::Error>("local");
    workflow::<parallel::Progress, parallel::Error>("parallel");
    workflow::<relay::Progress, relay::Error>("relay");
    workflow::<scheduled::Progress, scheduled::Error>("scheduled");
    workflow::<sequence::Progress, sequence::Error>("sequence");
    row::<Rc<SavedRequest>>("all", "Rc<SavedRequest>");
    row::<SharedSlice<u32>>("all", "SharedSlice<u32>");
}
