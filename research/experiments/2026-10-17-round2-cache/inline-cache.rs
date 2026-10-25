/// Keep a few admitted entries local; larger scopes retain ordered logarithmic
/// lookup. Inline entries stay hot while spill entries can be evicted.
const INLINE_CACHE_ENTRIES: usize = 4;
struct InlineCache<K, V> {
    inline: [Option<(K, V)>; INLINE_CACHE_ENTRIES],
    rest: BTreeMap<K, V>,
}
impl<K, V> Default for InlineCache<K, V> {
    fn default() -> Self {
        Self {
            inline: [const { None }; INLINE_CACHE_ENTRIES],
            rest: BTreeMap::new(),
        }
    }
}
impl<K: Ord, V> InlineCache<K, V> {
    fn get(&self, key: &K) -> Option<&V> {
        for entry in &self.inline {
            if let Some((cached, value)) = entry
                && cached == key
            {
                return Some(value);
            }
        }
        self.rest.get(key)
    }
    fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        for entry in &mut self.inline {
            if let Some((cached, value)) = entry
                && cached == key
            {
                return Some(value);
            }
        }
        self.rest.get_mut(key)
    }
    fn len(&self) -> usize {
        self.inline.iter().filter(|entry| entry.is_some()).count() + self.rest.len()
    }
    fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        for entry in &mut self.inline {
            if let Some((cached, current)) = entry
                && *cached == key
            {
                return Some(std::mem::replace(current, value));
            }
        }
        if let Some(entry) = self.inline.iter_mut().find(|entry| entry.is_none()) {
            // Removal fills an inline vacancy from the spill. Therefore a
            // vacancy proves the spill is empty and cannot contain this key.
            *entry = Some((key, value));
            None
        } else {
            self.rest.insert(key, value)
        }
    }
    fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(index) = self
            .inline
            .iter()
            .position(|entry| entry.as_ref().is_some_and(|(cached, _)| cached == key))
        {
            let (_, value) = self.inline[index].take().unwrap();
            self.inline[index] = self.rest.pop_first();
            Some(value)
        } else {
            self.rest.remove(key)
        }
    }
    fn pop_first(&mut self) -> Option<(K, V)> {
        self.rest
            .pop_first()
            .or_else(|| self.inline.iter_mut().rev().find_map(Option::take))
    }
    fn clear(&mut self) {
        self.inline = [const { None }; INLINE_CACHE_ENTRIES];
        self.rest.clear();
    }
}
