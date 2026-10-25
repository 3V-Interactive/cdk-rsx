use super::engine::{Active, Frame};
use super::*;
use crate::BlockId;

pub(super) trait CollectionTask {
    fn copy(
        &mut self,
        write: &mut dyn PlanningWrite,
        engine: Engine,
        budget: &mut WorkBudget,
    ) -> Result<bool>;
}
pub(super) struct RebuildCollection<C: CollectionConversion, F> {
    pub source: C::Source,
    pub target: C::Target,
    pub convert: F,
    pub frame: BlockId,
}
impl<C, F> CollectionTask for RebuildCollection<C, F>
where
    C: CollectionConversion,
    F: Fn(&mut UpgradeContext<'_>, C::Old) -> Result<C::New>,
{
    fn copy(
        &mut self,
        write: &mut dyn PlanningWrite,
        engine: Engine,
        budget: &mut WorkBudget,
    ) -> Result<bool> {
        let work = const {
            match C::Cursor::MAX_SIZE.checked_add(C::Old::MAX_SIZE) {
                Some(size) => match size.checked_add(C::New::MAX_SIZE) {
                    Some(size) => size as u64,
                    None => panic!("upgrade item work bound overflows"),
                },
                None => panic!("upgrade item work bound overflows"),
            }
        };
        let mut frame = engine.frame::<C::Cursor>(write, self.frame)?;
        loop {
            if frame.active.is_none() {
                let after = frame.cursor.as_deref().map(C::Cursor::decode).transpose()?;
                let Some(cursor) = C::next(self.source, write, after.as_ref())? else {
                    C::validate(self.source, self.target, write)?;
                    write.free(engine.id, self.frame)?;
                    return Ok(true);
                };
                if budget.remaining_items() == 0 || budget.remaining_bytes() < work {
                    return Ok(false);
                }
                budget.charge(work)?;
                let previous = C::read(self.source, write, &cursor)?;
                let storage = write.storage(C::target_id(self.target))?;
                let mut context = UpgradeContext::declaration(write, engine);
                context.storage = storage;
                let value = (self.convert)(&mut context, previous)?;
                let declarations = context.finish()?;
                check_target(&declarations, &value)?;
                let encoded_cursor = to_bytes(&cursor)?;
                if declarations.tasks.is_empty() {
                    C::insert(self.target, write, cursor, value)?;
                    frame.cursor = Some(encoded_cursor);
                    engine.save_frame::<C::Cursor>(write, self.frame, &frame)?;
                    continue;
                }
                let bytes = to_bytes(&value)?;
                let saved = write.alloc(engine.id, (bytes.len() + 8) as u64)?;
                write.write_block(engine.id, saved, 0, &(bytes.len() as u64).to_le_bytes())?;
                write.write_block(engine.id, saved, 8, &bytes)?;
                let operations = engine.save_operations(write, &declarations.operations)?;
                frame.active = Some(Active {
                    cursor: encoded_cursor,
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
                    engine.save_frame::<C::Cursor>(write, self.frame, &frame)?;
                    return Ok(false);
                }
            } else {
                let active = frame.active.as_ref().unwrap();
                let cursor = C::Cursor::decode(&active.cursor)?;
                let previous = C::read(self.source, write, &cursor)?;
                let operations = engine.load_operations(write, active.operations)?;
                let storage = write.storage(C::target_id(self.target))?;
                let mut context = UpgradeContext::replay(&operations, write, engine, storage);
                let value = (self.convert)(&mut context, previous)?;
                let declarations = context.finish()?;
                check_target(&declarations, &value)?;
                let saved = active.value.ok_or(Error::Corrupt("upgrade active value"))?;
                let mut length = [0; 8];
                write.read_block(engine.id, saved, 0, &mut length)?;
                let length = u64::from_le_bytes(length);
                if length > C::New::MAX_SIZE as u64 {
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
                    engine.save_frame::<C::Cursor>(write, self.frame, &frame)?;
                    return Ok(false);
                }
            }
        }
    }
}
impl<C: CollectionConversion, F> RebuildCollection<C, F> {
    fn finish_entry(
        &self,
        write: &mut dyn PlanningWrite,
        engine: Engine,
        budget: &mut WorkBudget,
        frame: &mut Frame,
        value: C::New,
        mut tasks: Vec<Box<dyn CollectionTask>>,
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
        C::insert(
            self.target,
            write,
            C::Cursor::decode(&active.cursor)?,
            value,
        )?;
        engine.free_operations(write, active.operations)?;
        write.free(
            engine.id,
            active.value.ok_or(Error::Corrupt("upgrade active value"))?,
        )?;
        frame.cursor = Some(active.cursor);
        engine.save_frame::<C::Cursor>(write, self.frame, frame)?;
        Ok(true)
    }
}
