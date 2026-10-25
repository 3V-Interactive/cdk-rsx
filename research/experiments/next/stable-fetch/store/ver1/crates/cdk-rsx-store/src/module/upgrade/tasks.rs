use super::engine::{Active, Frame};
use super::*;
use crate::BlockId;

pub(super) trait MapTask {
    fn copy(
        &mut self,
        write: &mut dyn PlanningWrite,
        engine: Engine,
        budget: &mut WorkBudget,
    ) -> Result<bool>;
}
pub(super) struct RebuildMap<K: Codec, V: Codec, U: Codec, F> {
    pub source: Map<K, V>,
    pub target: Map<K, U>,
    pub convert: F,
    pub frame: BlockId,
}
impl<K, V, U, F> MapTask for RebuildMap<K, V, U, F>
where
    K: Codec + Ord,
    V: Codec,
    U: Codec,
    F: Fn(&mut UpgradeContext<'_>, V) -> Result<U>,
{
    fn copy(
        &mut self,
        write: &mut dyn PlanningWrite,
        engine: Engine,
        budget: &mut WorkBudget,
    ) -> Result<bool> {
        let work = K::MAX_SIZE
            .checked_add(V::MAX_SIZE)
            .and_then(|size| size.checked_add(U::MAX_SIZE))
            .ok_or(Error::Overflow)? as u64;
        let mut frame = engine.frame(write, self.frame)?;
        loop {
            if frame.active.is_none() {
                let after = frame.key.as_deref().map(K::decode).transpose()?;
                let mut keys = self.source.keys(
                    write,
                    after.as_ref().map_or(Unbounded, Excluded),
                    Unbounded,
                    1,
                )?;
                let Some(key) = keys.pop() else {
                    if self.source.len(write)? != self.target.len(write)? {
                        return Err(Error::Corrupt("upgrade map cardinality"));
                    }
                    write.free(engine.id, self.frame)?;
                    return Ok(true);
                };
                if budget.remaining_items() == 0 || budget.remaining_bytes() < work {
                    return Ok(false);
                }
                budget.charge(work)?;
                if self.target.contains_key(write, &key)? {
                    return Err(Error::Corrupt("upgrade target entry already exists"));
                }
                let previous = self
                    .source
                    .get(write, &key)?
                    .ok_or(Error::Corrupt("upgrade source entry disappeared"))?;
                let storage = write.storage(self.target.id())?;
                let mut context = UpgradeContext::declaration(write, engine);
                context.storage = storage;
                let value = (self.convert)(&mut context, previous)?;
                let declarations = context.finish()?;
                check_target(&declarations, &value)?;
                let encoded_key = to_bytes(&key)?;
                if declarations.tasks.is_empty() {
                    self.target.put(write, key, value)?;
                    frame.key = Some(encoded_key);
                    engine.save_frame(write, self.frame, &frame)?;
                    continue;
                }
                let bytes = to_bytes(&value)?;
                let saved = write.alloc(engine.id, (bytes.len() + 8) as u64)?;
                write.write_block(engine.id, saved, 0, &(bytes.len() as u64).to_le_bytes())?;
                write.write_block(engine.id, saved, 8, &bytes)?;
                let operations = engine.save_operations(write, &declarations.operations)?;
                frame.active = Some(Active {
                    key: encoded_key,
                    operations,
                    value: Some(saved),
                    task: 0,
                });
                // Use this invocation's closures immediately. A later turn
                // reconstructs only this entry and its currently active children.
                if !self.finish_entry(
                    write,
                    engine,
                    budget,
                    &mut frame,
                    value,
                    declarations.tasks,
                )? {
                    engine.save_frame(write, self.frame, &frame)?;
                    return Ok(false);
                }
            } else {
                let active = frame.active.as_ref().unwrap();
                let key = K::decode(&active.key)?;
                let previous = self
                    .source
                    .get(write, &key)?
                    .ok_or(Error::Corrupt("upgrade active entry disappeared"))?;
                let operations = engine.load_operations(write, active.operations)?;
                let storage = write.storage(self.target.id())?;
                let mut context = UpgradeContext::replay(&operations, write, engine, storage);
                let value = (self.convert)(&mut context, previous)?;
                let declarations = context.finish()?;
                check_target(&declarations, &value)?;
                let saved = active.value.ok_or(Error::Corrupt("upgrade active value"))?;
                let mut length = [0; 8];
                write.read_block(engine.id, saved, 0, &mut length)?;
                let length = u64::from_le_bytes(length);
                if length > U::MAX_SIZE as u64 {
                    return Err(Error::Corrupt("upgrade active value bound"));
                }
                let mut bytes = vec![0; length as usize];
                write.read_block(engine.id, saved, 8, &mut bytes)?;
                if to_bytes(&value)? != bytes {
                    return Err(Error::InvalidInput("upgrade target entry changed"));
                }
                if !self.finish_entry(
                    write,
                    engine,
                    budget,
                    &mut frame,
                    value,
                    declarations.tasks,
                )? {
                    engine.save_frame(write, self.frame, &frame)?;
                    return Ok(false);
                }
            }
        }
    }
}
impl<K, V, U, F> RebuildMap<K, V, U, F>
where
    K: Codec + Ord,
    V: Codec,
    U: Codec,
{
    fn finish_entry(
        &self,
        write: &mut dyn PlanningWrite,
        engine: Engine,
        budget: &mut WorkBudget,
        frame: &mut Frame,
        value: U,
        mut tasks: Vec<Box<dyn MapTask>>,
    ) -> Result<bool> {
        let active = frame
            .active
            .as_mut()
            .ok_or(Error::Corrupt("upgrade entry state"))?;
        if active.task > tasks.len() {
            return Err(Error::Corrupt("upgrade child task cursor"));
        }
        while active.task < tasks.len() {
            if !tasks[active.task].copy(write, engine, budget)? {
                return Ok(false);
            }
            active.task += 1;
        }
        let active = frame.active.take().unwrap();
        self.target.put(write, K::decode(&active.key)?, value)?;
        engine.free_operations(write, active.operations)?;
        write.free(
            engine.id,
            active.value.ok_or(Error::Corrupt("upgrade active value"))?,
        )?;
        frame.key = Some(active.key);
        engine.save_frame(write, self.frame, frame)?;
        Ok(true)
    }
}
