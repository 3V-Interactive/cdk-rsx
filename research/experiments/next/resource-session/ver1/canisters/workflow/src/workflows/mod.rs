//! Durable execution state bound independently from its root attachment.
pub mod memory;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::collections::{
    blob::Blob,
    cell::Cell,
    map::Map,
    sequence::{Deque, HistoryRing},
};
use cdk_rsx_store::{Bindings, Error, Result};
use memory::current as Mem;
const MAX_EXECUTIONS: u64 = 64;
const MAX_NODES: u32 = 128;
const MAX_INPUT: usize = 64 * 1024;
#[derive(Bindings)]
pub struct Workflows {
    memory: Memory<Mem::Root>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Progress {
    pub total_nodes: u64,
    pub completed: u32,
    pub ready: u64,
    pub history_entries: u64,
    pub input_bytes: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Completion {
    pub node: u32,
    pub result: u64,
}
impl<A: Access> WorkflowsView<'_, A> {
    pub fn progress(&self, id: u64) -> Result<Progress> {
        let mem = self.memory;
        let e = mem.executions()?.get(&id)?.ok_or(Error::NotFound)?;
        Ok(Progress {
            total_nodes: mem.bind(e.nodes).len()?,
            completed: e.completed,
            ready: mem.bind(e.ready).len()?,
            history_entries: mem.bind(e.history).len()?,
            input_bytes: mem.bind(e.input).len()?,
        })
    }
    pub fn recent(&self, id: u64) -> Result<Vec<Completion>> {
        let mem = self.memory;
        let e = mem.executions()?.get(&id)?.ok_or(Error::NotFound)?;
        Ok(mem
            .bind(e.history)
            .values(16)?
            .into_iter()
            .map(|e| Completion {
                node: e.node,
                result: e.result,
            })
            .collect())
    }
}
impl<A: MutAccess> WorkflowsView<'_, A> {
    pub fn admit(&self, id: u64, nodes: u32, input: &[u8]) -> Result<()> {
        if nodes == 0 || nodes > MAX_NODES || input.len() > MAX_INPUT {
            return Err(Error::InvalidInput("execution exceeds admission bounds"));
        }
        let mem = self.memory;
        let executions = mem.executions()?;
        if executions.contains_key(&id)? {
            return Err(Error::AlreadyExists);
        }
        if executions.len()? >= MAX_EXECUTIONS {
            return Err(Error::Capacity);
        }
        let execution = mem.create(|tx| {
            let e = Mem::Execution {
                input: Blob::new(tx, input)?,
                nodes: Map::new(tx)?,
                ready: Deque::new(tx)?,
                history: HistoryRing::new(tx, 16)?,
                completed: 0,
            };
            for id in 0..nodes {
                let node = Cell::new(
                    tx,
                    Mem::Node {
                        phase: Mem::Phase::Ready,
                        attempts: 0,
                        result: 0,
                    },
                )?;
                e.nodes.put(tx, id, node)?;
                e.ready.push_back(tx, id)?;
            }
            Ok(e)
        })?;
        executions.put(id, execution)
    }
    pub fn advance(&self, id: u64) -> Result<Option<Completion>> {
        let mem = self.memory;
        let executions = mem.executions()?;
        let mut e = executions.get(&id)?.ok_or(Error::NotFound)?;
        let Some(node_id) = mem.bind(e.ready).pop_front()? else {
            return Ok(None);
        };
        let cell = mem
            .bind(e.nodes)
            .get(&node_id)?
            .ok_or(Error::Corrupt("queued node missing"))?;
        let mut node = mem.bind(cell).get()?;
        if node.phase != Mem::Phase::Ready {
            return Err(Error::Corrupt("completed node in ready queue"));
        }
        let mut prefix = [0u8; 32];
        let copied = mem.bind(e.input).read_range(0, &mut prefix)?;
        node.result =
            prefix[..copied].iter().map(|v| u64::from(*v)).sum::<u64>() + u64::from(node_id);
        node.attempts = node.attempts.checked_add(1).ok_or(Error::Overflow)?;
        node.phase = Mem::Phase::Complete;
        let completion = Completion {
            node: node_id,
            result: node.result,
        };
        mem.bind(cell).set(node)?;
        mem.bind(e.history).push(Mem::Event {
            node: node_id,
            result: completion.result,
        })?;
        e.completed += 1;
        executions.put(id, e)?;
        Ok(Some(completion))
    }
}
#[cfg(test)]
mod tests;
