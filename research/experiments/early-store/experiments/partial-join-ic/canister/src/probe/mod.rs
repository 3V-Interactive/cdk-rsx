pub mod memory;
use memory::v1::Payload;
use cdk_rsx_store::{Bindings, Result, binding::{Access, MutAccess}, codec::BoundedBytes};
use cdk_rsx_takt::*;
#[derive(Bindings)]
pub struct Probe {
    engine: Engine<Payload, Payload>,
    #[binding(value)] fail: bool,
}
impl Probe {
    pub fn new(engine: Engine<Payload, Payload>, fail: bool) -> Self { Self {engine, fail} }
}
struct Parallel { fail: bool }
impl Parallel {
    fn marker(data: &Payload, marker: u64) -> Payload {
        let mut value = data.clone(); value.fixed[0] = marker; value
    }
}
impl Definition for Parallel {
    type Data = Payload; type Error = Payload;
    const ID: &'static str = "probe.partial-join";
    const VERSION: u32 = 1; const START: u32 = 0;
    fn step(&self, node: u32, data: &Payload, _: &Context) -> Step<Payload, Payload> {
        match node {
            0 => Step::Parallel { branches: vec![(1,Self::marker(data,11)),(2,Self::marker(data,22)),(3,Self::marker(data,33))], next: None },
            2 => Step::Wait {until:data.fixed[1],next:Some(4),data:data.clone()},
            3|4 if self.fail => Step::Fail(data.clone()),
            _ => Step::Succeed(data.clone()),
        }
    }
    fn join(&self, _: u32, input: &Payload, branches: &[Payload]) -> Payload {
        assert_eq!(branches.len(),3);
        for (branch,marker) in branches.iter().zip([11,22,33]) {
            assert_eq!(branch,&Self::marker(input,marker));
        }
        Self::marker(input,112233)
    }
}
#[derive(candid::CandidType, serde::Deserialize)]
pub struct Snapshot {
    pub status: u8, pub nodes: u32, pub remaining: Option<u32>, pub deadline: Option<u64>,
    pub input_fixed: Vec<u64>, pub input_bytes: Vec<u8>,
    pub result_fixed: Vec<u64>, pub result_bytes: Vec<u8>,
}
impl<A: Access> ProbeView<'_, A> {
    pub fn inspect(&self) -> Result<Option<Snapshot>> {
        let Some(saved) = self.engine().snapshot(0)? else { return Ok(None) };
        let (status,result) = match saved.status {
            Status::Running => (0,None), Status::Succeeded(d) => (1,Some(d)),
            Status::Failed(Failure::App(e)) => (2,Some(e)),
            _ => panic!("unexpected partial-join status"),
        };
        let remaining = saved.nodes.iter().find(|n|n.parent.is_none()).map(|n|n.remaining);
        Ok(Some(Snapshot {status,nodes:saved.nodes.len() as u32,remaining,deadline:self.engine().deadline()?,
            input_fixed:saved.input.fixed.to_vec(),input_bytes:saved.input.bytes.into_vec(),
            result_fixed:result.as_ref().map_or_else(Vec::new,|r|r.fixed.to_vec()),
            result_bytes:result.map_or_else(Vec::new,|r|r.bytes.into_vec())}))
    }
}
impl<A: MutAccess> ProbeView<'_, A> {
    pub fn recover(&self, now: u64) -> Result<()> {
        self.engine().recover(&Parallel {fail:*self.fail()},now)?.expect("same frozen definition"); Ok(())
    }
    pub fn start(&self, now: u64) -> Result<u64> {
        let mut fixed=[7;128]; fixed[1]=now.checked_add(30_000_000_000).unwrap();
        let data=Payload {fixed,bytes:BoundedBytes::new((0..60000).map(|i|(i%251) as u8).collect::<Vec<_>>())?};
        let id=self.engine().send(&Parallel {fail:*self.fail()},data,now,20)?.expect("bounded admission");
        self.run(now)?; Ok(id)
    }
    pub fn run(&self, now: u64) -> Result<()> {
        for _ in 0..128 {
            match self.engine().run_one(&Parallel {fail:*self.fail()},now)? {
                Run::Idle => return Ok(()), Run::Progress => (), _ => panic!("local fixture scheduled physical call"),
            }
        }
        panic!("partial-join bounded run did not become idle")
    }
    pub fn forget(&self) -> Result<()> { self.engine().forget_execution(0)?.expect("finished execution"); Ok(()) }
}
