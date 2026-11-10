//! Method contexts own their storage across calls, without allocating for the
//! first live context. Handles contain only checked slot/generation identities.
use crate::machinery::MethodContext;
use std::num::NonZeroU32;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) struct MethodId {
    slot: u32,
    generation: NonZeroU32,
}

impl MethodId {
    pub(crate) const fn null() -> Self {
        Self {
            slot: u32::MAX,
            generation: NonZeroU32::MIN,
        }
    }

    pub(crate) fn is_null(self) -> bool {
        self.slot == u32::MAX
    }
}

struct MethodSlot {
    // None retires the slot after generation exhaustion.
    generation: Option<NonZeroU32>,
    context: Option<MethodContext>,
    next_free: u32,
}

impl MethodSlot {
    fn empty(next_free: u32) -> Self {
        Self {
            generation: Some(NonZeroU32::MIN),
            context: None,
            next_free,
        }
    }
}

pub(crate) struct MethodRegistry {
    inline: MethodSlot,
    overflow: Vec<MethodSlot>,
    free_head: u32,
    live: usize,
}

impl Default for MethodRegistry {
    fn default() -> Self {
        Self {
            inline: MethodSlot::empty(0),
            overflow: Vec::new(),
            free_head: 1,
            live: 0,
        }
    }
}

impl MethodRegistry {
    fn slot(&self, index: u32) -> Option<&MethodSlot> {
        if index == 0 {
            Some(&self.inline)
        } else {
            self.overflow.get(index as usize - 1)
        }
    }

    fn slot_mut(&mut self, index: u32) -> Option<&mut MethodSlot> {
        if index == 0 {
            Some(&mut self.inline)
        } else {
            self.overflow.get_mut(index as usize - 1)
        }
    }

    pub(crate) fn insert(&mut self, context: MethodContext) -> MethodId {
        // Prefer the inline slot even after earlier calls grew the overflow.
        // Overflow reuse must not strand ordinary calls on a heap allocation.
        let index = if self.inline.context.is_none() && self.inline.generation.is_some() {
            0
        } else {
            self.free_head
        };
        if index as usize > self.overflow.len() {
            assert_ne!(index, u32::MAX, "method registry is full");
            // Allocate before changing the free list, so an allocation failure
            // leaves every existing context and identity unchanged.
            self.overflow.push(MethodSlot::empty(index + 1));
        }
        let slot = self.slot_mut(index).unwrap();
        let next_free = slot.next_free;
        let generation = slot.generation.unwrap();
        debug_assert!(slot.context.is_none());
        slot.context = Some(context);
        if index != 0 {
            self.free_head = next_free;
        }
        self.live += 1;
        MethodId {
            slot: index,
            generation,
        }
    }

    pub(crate) fn get(&self, id: MethodId) -> Option<&MethodContext> {
        let slot = self.slot(id.slot)?;
        if slot.generation != Some(id.generation) {
            return None;
        }
        slot.context.as_ref()
    }

    pub(crate) fn get_mut(&mut self, id: MethodId) -> Option<&mut MethodContext> {
        let slot = self.slot_mut(id.slot)?;
        if slot.generation != Some(id.generation) {
            return None;
        }
        slot.context.as_mut()
    }

    pub(crate) fn remove(&mut self, id: MethodId) -> Option<MethodContext> {
        let free_head = self.free_head;
        let slot = self.slot_mut(id.slot)?;
        if slot.generation != Some(id.generation) {
            return None;
        }
        let context = slot.context.take()?;
        // Retire an exhausted slot rather than ever aliasing an old handle.
        slot.generation = id.generation.get().checked_add(1).and_then(NonZeroU32::new);
        if slot.generation.is_some() && id.slot != 0 {
            slot.next_free = free_head;
            self.free_head = id.slot;
        }
        self.live -= 1;
        Some(context)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.live == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_context_reuses_inline_storage_and_rejects_stale_ids() {
        let mut registry = MethodRegistry::default();
        for _ in 0..100 {
            let id = registry.insert(MethodContext::new_update());
            assert_eq!(registry.overflow.capacity(), 0);
            assert!(!registry.is_empty());
            assert!(registry.get(id).is_some());
            assert!(registry.remove(id).is_some());
            assert!(registry.get(id).is_none());
            assert!(registry.get_mut(id).is_none());
            assert!(registry.remove(id).is_none());
            assert!(registry.get(MethodId::null()).is_none());
            assert!(registry.is_empty());
        }
    }

    #[test]
    fn overflow_growth_and_reuse_preserve_all_live_identities() {
        let mut registry = MethodRegistry::default();
        let first = registry.insert(MethodContext::new_update());
        let others: Vec<_> = (0..64)
            .map(|_| registry.insert(MethodContext::new_query()))
            .collect();
        for id in &others {
            assert!(registry.remove(*id).is_some());
        }
        let replacements: Vec<_> = (0..64)
            .map(|_| registry.insert(MethodContext::new_update()))
            .collect();
        assert!(registry.get(first).is_some());
        for id in others {
            assert!(registry.get(id).is_none());
            assert!(registry.remove(id).is_none());
        }
        for id in replacements {
            assert!(registry.remove(id).is_some());
        }
        assert!(registry.remove(first).is_some());
        assert!(registry.is_empty());
        let ordinary = registry.insert(MethodContext::new_update());
        assert_eq!(ordinary.slot, 0);
    }

    #[test]
    fn generation_exhaustion_retires_slot_without_handle_aliasing() {
        let mut registry = MethodRegistry::default();
        registry.inline.generation = NonZeroU32::new(u32::MAX);
        let exhausted = registry.insert(MethodContext::new_update());
        registry.remove(exhausted).unwrap();
        let replacement = registry.insert(MethodContext::new_update());
        assert_ne!(exhausted.slot, replacement.slot);
        assert!(registry.get(exhausted).is_none());
        assert!(registry.remove(exhausted).is_none());
        assert!(registry.remove(replacement).is_some());
        assert!(registry.is_empty());
    }
}
