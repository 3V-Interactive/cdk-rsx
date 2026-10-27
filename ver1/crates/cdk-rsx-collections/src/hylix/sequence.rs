use super::{Edit, Read, must};
use cdk_rsx_engine_hylix::{
    Block, Codec, Error, HylixValue, Result, Storage, with_storage, with_storage_read,
};
use core::marker::PhantomData;

// Collection-owned scratch/read limits. One unusually wide fixed element is
// indivisible; otherwise windows contain at most these bytes and item count.
const WINDOW_BYTES: usize = 4_080;
const WINDOW_ITEMS: u64 = 64;

/// A stable ring buffer. Headers live in the owning fixed record; pushes and
/// pops touch one fixed element, and geometric growth transfers encoded bytes.
pub struct Queue<T: HylixValue> {
    block: Block,
    head: u64,
    len: u64,
    capacity: u64,
    marker: PhantomData<fn() -> T>,
}
impl<T: HylixValue> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: HylixValue> Queue<T> {
    pub const fn new() -> Self {
        Self {
            block: Block::NULL,
            head: 0,
            len: 0,
            capacity: 0,
            marker: PhantomData,
        }
    }
    pub fn with_capacity(capacity: usize) -> Self {
        let mut result = Self::new();
        result.reserve(capacity);
        result
    }
    pub fn len(&self) -> usize {
        usize::try_from(self.len).expect("stable queue length exceeds usize")
    }
    pub fn capacity(&self) -> usize {
        usize::try_from(self.capacity).expect("stable queue capacity exceeds usize")
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    fn position(&self, index: u64) -> u64 {
        let tail = self.capacity - self.head;
        if index < tail {
            self.head + index
        } else {
            index - tail
        }
    }
    fn offset(&self, index: u64) -> u64 {
        assert!(index < self.len);
        self.position(index) * T::SIZE as u64
    }
    fn read_in(&self, storage: &dyn Storage, index: u64) -> Result<T> {
        cdk_rsx_engine_hylix::read_value(storage, self.block, self.offset(index))
    }
    fn window(&self, index: u64, limit: u64) -> (u64, u64) {
        let position = self.position(index);
        let byte_items = if T::SIZE == 0 {
            WINDOW_ITEMS
        } else {
            (WINDOW_BYTES / T::SIZE).max(1) as u64
        };
        let count = (self.len - index)
            .min(self.capacity - position)
            .min(limit)
            .min(WINDOW_ITEMS)
            .min(byte_items);
        (position * T::SIZE as u64, count)
    }
    fn visit_prefix_in(
        &self,
        storage: &dyn Storage,
        limit: u64,
        visit: &mut impl FnMut(T) -> bool,
    ) -> Result<u64> {
        let end = self.len.min(limit);
        let mut index = 0;
        while index < end {
            let (at, count) = self.window(index, end - index);
            let bytes_len = (count as usize)
                .checked_mul(T::SIZE)
                .ok_or(Error::Overflow)?;
            let mut stopped = false;
            storage.read_with(self.block, at, bytes_len, &mut |bytes| {
                for row in 0..count as usize {
                    let value = T::decode(&bytes[row * T::SIZE..(row + 1) * T::SIZE])?;
                    if !visit(value) {
                        stopped = true;
                        break;
                    }
                    index += 1;
                }
                Ok(())
            })?;
            if stopped {
                break;
            }
        }
        Ok(index)
    }
    fn advance_front(&mut self, count: u64) {
        assert!(count <= self.len);
        self.head = if count == self.len {
            0
        } else {
            self.position(count)
        };
        self.len -= count;
    }
    fn retire_elements_in(&mut self, storage: &mut dyn Storage) -> Result<()> {
        let mut values = std::vec::Vec::new();
        while self.len > 0 {
            let (_, count) = self.window(0, self.len);
            self.visit_prefix_in(storage, count, &mut |value| {
                values.push(value);
                true
            })?;
            // The decoded rows become actual removed owners before retirement.
            // End the read workspace's loan before any child may be freed.
            self.advance_front(count);
            for value in values.drain(..) {
                value.retire(storage)?;
            }
        }
        Ok(())
    }
    fn grow_in(&mut self, storage: &mut dyn Storage, needed: u64) -> Result<()> {
        if needed <= self.capacity {
            return Ok(());
        }
        let capacity = needed.max(self.capacity.saturating_mul(2)).max(8);
        self.grow_to_in(storage, capacity)
    }
    fn grow_to_in(&mut self, storage: &mut dyn Storage, capacity: u64) -> Result<()> {
        let size = capacity
            .checked_mul(T::SIZE as u64)
            .ok_or(Error::Overflow)?;
        let block = storage.allocate(size)?;
        if self.len > 0 && T::SIZE > 0 {
            let bytes_len = self
                .len
                .checked_mul(T::SIZE as u64)
                .ok_or(Error::Overflow)?;
            let first = self.len.min(self.capacity - self.head) * T::SIZE as u64;
            storage.copy_bytes(self.block, self.head * T::SIZE as u64, block, 0, first)?;
            if first < bytes_len {
                storage.copy_bytes(self.block, 0, block, first, bytes_len - first)?;
            }
        }
        if !self.block.is_null() {
            storage.deallocate(self.block)?;
        }
        self.block = block;
        self.head = 0;
        self.capacity = capacity;
        Ok(())
    }
    pub fn reserve(&mut self, additional: usize) {
        must(with_storage(|storage| {
            self.grow_in(
                storage,
                self.len
                    .checked_add(additional as u64)
                    .ok_or(Error::Overflow)?,
            )
        }));
    }
    pub fn push_back(&mut self, value: T) {
        must(with_storage(|storage| {
            self.grow_in(storage, self.len.checked_add(1).ok_or(Error::Overflow)?)?;
            let mut bytes = std::vec![0; T::SIZE];
            value.encode(&mut bytes);
            let at = self.position(self.len);
            storage.write(self.block, at * T::SIZE as u64, &bytes)?;
            self.len += 1;
            Ok(())
        }));
    }
    pub fn push_front(&mut self, value: T) {
        must(with_storage(|storage| {
            self.grow_in(storage, self.len.checked_add(1).ok_or(Error::Overflow)?)?;
            self.head = if self.head == 0 {
                self.capacity - 1
            } else {
                self.head - 1
            };
            let mut bytes = std::vec![0; T::SIZE];
            value.encode(&mut bytes);
            storage.write(self.block, self.head * T::SIZE as u64, &bytes)?;
            self.len += 1;
            Ok(())
        }));
    }
    pub fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let value = must(with_storage_read(|storage| self.read_in(storage, 0)));
        self.advance_front(1);
        Some(value)
    }
    pub fn pop_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let value = must(with_storage_read(|storage| {
            self.read_in(storage, self.len - 1)
        }));
        self.len -= 1;
        if self.len == 0 {
            self.head = 0;
        }
        Some(value)
    }
    pub fn get(&self, index: usize) -> Option<Read<'_, T>> {
        if index as u64 >= self.len {
            return None;
        }
        Some(Read::new(must(with_storage_read(|storage| {
            self.read_in(storage, index as u64)
        }))))
    }
    pub fn get_mut(&mut self, index: usize) -> Option<Edit<'_, T>> {
        if index as u64 >= self.len {
            return None;
        }
        let at = self.offset(index as u64);
        let value = must(with_storage_read(|storage| {
            self.read_in(storage, index as u64)
        }));
        Some(Edit::new(value, self.block, at))
    }
    pub fn front(&self) -> Option<Read<'_, T>> {
        self.get(0)
    }
    pub fn front_mut(&mut self) -> Option<Edit<'_, T>> {
        self.get_mut(0)
    }
    pub fn back(&self) -> Option<Read<'_, T>> {
        self.len
            .checked_sub(1)
            .and_then(|index| self.get(index as usize))
    }
    pub fn back_mut(&mut self) -> Option<Edit<'_, T>> {
        self.len
            .checked_sub(1)
            .and_then(|index| self.get_mut(index as usize))
    }
    pub fn clear(&mut self) {
        must(with_storage(|storage| self.retire_elements_in(storage)));
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Read<'_, T>> {
        (0..self.len()).map(|index| self.get(index).unwrap())
    }
    /// Visit a logical prefix, stopping before the first value whose visitor
    /// returns false. Return the number accepted. Reads are bounded by the live
    /// prefix, ring wrap, 64 items and 4,080 encoded bytes (or one wider item).
    ///
    /// The visitor sees nonowning snapshots while the provider is read-borrowed.
    /// It may perform nested reads, but cannot mutate stable storage. No read
    /// workspace or allocation validation is reused after the callback returns.
    pub fn for_each_prefix(&self, max_items: usize, mut visit: impl FnMut(&T) -> bool) -> usize {
        must(with_storage_read(|storage| {
            self.visit_prefix_in(storage, max_items as u64, &mut |value| visit(&value))
                .map(|count| count as usize)
        }))
    }
    /// Remove and retire an accepted prefix, preserving order and capacity.
    /// The predicate has the same read-only provider loan as `for_each_prefix`.
    /// Each bounded window ends before its actual removed owners are retired;
    /// the next window is freshly checked after those mutations.
    pub fn retire_front_while(
        &mut self,
        max_items: usize,
        mut predicate: impl FnMut(&T) -> bool,
    ) -> usize {
        let mut remaining = self.len.min(max_items as u64);
        let mut removed = 0;
        let mut values = std::vec::Vec::new();
        while remaining > 0 {
            let (_, count) = self.window(0, remaining);
            let accepted = must(with_storage_read(|storage| {
                self.visit_prefix_in(storage, count, &mut |value| {
                    if predicate(&value) {
                        values.push(value);
                        true
                    } else {
                        false
                    }
                })
            }));
            if accepted > 0 {
                self.advance_front(accepted);
                must(with_storage(|storage| {
                    for value in values.drain(..) {
                        value.retire(storage)?;
                    }
                    Ok(())
                }));
                removed += accepted;
                remaining -= accepted;
            }
            if accepted < count {
                break;
            }
        }
        removed as usize
    }
    /// Decode to ordinary transient data. The decoder snapshots nested stable
    /// handles; this operation does not transfer their ownership.
    pub fn to_transient(&self) -> std::vec::Vec<T>
    where
        T: Copy,
    {
        must(with_storage_read(|storage| self.read_all_in(storage)))
    }
    fn read_all_in(&self, storage: &dyn Storage) -> Result<std::vec::Vec<T>> {
        if self.len == 0 {
            return Ok(std::vec::Vec::new());
        }
        let mut values = std::vec::Vec::with_capacity(self.len());
        self.visit_prefix_in(storage, self.len, &mut |value| {
            values.push(value);
            true
        })?;
        Ok(values)
    }
    fn from_values(values: std::vec::Vec<T>) -> Self {
        if values.is_empty() {
            return Self::new();
        }
        must(with_storage(|storage| {
            let len = values.len() as u64;
            let size = len.checked_mul(T::SIZE as u64).ok_or(Error::Overflow)?;
            let block = storage.allocate(size)?;
            let mut bytes = std::vec![0; usize::try_from(size).map_err(|_| Error::Capacity)?];
            for (i, value) in values.iter().enumerate() {
                value.encode(&mut bytes[i * T::SIZE..(i + 1) * T::SIZE]);
            }
            storage.write(block, 0, &bytes)?;
            Ok(Self {
                block,
                head: 0,
                len,
                capacity: len,
                marker: PhantomData,
            })
        }))
    }
}
impl<T: HylixValue> Codec for Queue<T> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("mod.rs", "sequence.rs");
    const SIZE: usize = Block::SIZE + 3 * u64::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.block.encode(&mut out[..16]);
        self.head.encode(&mut out[16..24]);
        self.len.encode(&mut out[24..32]);
        self.capacity.encode(&mut out[32..40]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Bounds);
        }
        let block = Block::decode(&bytes[..16])?;
        let head = u64::decode(&bytes[16..24])?;
        let len = u64::decode(&bytes[24..32])?;
        let capacity = u64::decode(&bytes[32..40])?;
        if len > capacity
            || capacity.checked_mul(T::SIZE as u64).is_none()
            || (capacity == 0 && (head != 0 || !block.is_null()))
            || (capacity > 0 && (head >= capacity || (block.is_null() != (T::SIZE == 0))))
        {
            return Err(Error::Corrupt("stable queue carrier"));
        }
        Ok(Self {
            block,
            head,
            len,
            capacity,
            marker: PhantomData,
        })
    }
}
// SAFETY: only the initialized logical interval owns element edges; growth
// moves its encoded ownership unchanged, and removed values transfer ownership.
unsafe impl<T: HylixValue> HylixValue for Queue<T> {
    fn retire(mut self, storage: &mut dyn Storage) -> Result<()> {
        self.retire_elements_in(storage)?;
        if !self.block.is_null() {
            storage.deallocate(self.block)?;
        }
        Ok(())
    }
}
impl<T: HylixValue> FromIterator<T> for Queue<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::from_values(values.into_iter().collect())
    }
}
impl<T: HylixValue> Extend<T> for Queue<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        for value in values {
            self.push_back(value);
        }
    }
}

/// A contiguous stable vector. Random access decodes one fixed-size element.
pub struct Vec<T: HylixValue> {
    values: Queue<T>,
}
impl<T: HylixValue> Default for Vec<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: HylixValue> Vec<T> {
    pub const fn new() -> Self {
        Self {
            values: Queue::new(),
        }
    }
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            values: Queue::with_capacity(capacity),
        }
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn capacity(&self) -> usize {
        self.values.capacity()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    pub fn reserve(&mut self, additional: usize) {
        self.values.reserve(additional);
    }
    /// Reserve exactly the requested logical capacity, without the ring's
    /// default geometric/minimum growth policy. Existing owners move unchanged.
    pub fn reserve_exact(&mut self, additional: usize) {
        must(with_storage(|storage| {
            let needed = self
                .values
                .len
                .checked_add(additional as u64)
                .ok_or(Error::Overflow)?;
            if needed > self.values.capacity {
                self.values.grow_to_in(storage, needed)?;
            }
            Ok(())
        }));
    }
    pub fn push(&mut self, value: T) {
        self.values.push_back(value);
    }
    pub fn pop(&mut self) -> Option<T> {
        self.values.pop_back()
    }
    /// Insert an owner at an index, moving the following encoded owners right.
    /// Panics if `index > len`; shifts use bounded byte scratch.
    pub fn insert(&mut self, index: usize, value: T) {
        assert!(
            index <= self.len(),
            "stable vector insertion index out of bounds"
        );
        must(with_storage(|storage| {
            self.values.grow_in(
                storage,
                self.values.len.checked_add(1).ok_or(Error::Overflow)?,
            )?;
            let at = (index as u64)
                .checked_mul(T::SIZE as u64)
                .ok_or(Error::Overflow)?;
            let len = (self.values.len - index as u64)
                .checked_mul(T::SIZE as u64)
                .ok_or(Error::Overflow)?;
            storage.copy_bytes(
                self.values.block,
                at,
                self.values.block,
                at.checked_add(T::SIZE as u64).ok_or(Error::Overflow)?,
                len,
            )?;
            cdk_rsx_engine_hylix::write_value(storage, self.values.block, at, &value)?;
            self.values.len += 1;
            Ok(())
        }));
    }
    /// Remove and transfer one owner, moving the following encoded owners left.
    /// Panics if `index >= len`; unused tail bytes own no values.
    pub fn remove(&mut self, index: usize) -> T {
        assert!(
            index < self.len(),
            "stable vector removal index out of bounds"
        );
        must(with_storage(|storage| {
            let value = self.values.read_in(storage, index as u64)?;
            let at = (index as u64)
                .checked_mul(T::SIZE as u64)
                .ok_or(Error::Overflow)?;
            let len = (self.values.len - index as u64 - 1)
                .checked_mul(T::SIZE as u64)
                .ok_or(Error::Overflow)?;
            storage.copy_bytes(
                self.values.block,
                at.checked_add(T::SIZE as u64).ok_or(Error::Overflow)?,
                self.values.block,
                at,
                len,
            )?;
            self.values.len -= 1;
            Ok(value)
        }))
    }
    pub fn get(&self, index: usize) -> Option<Read<'_, T>> {
        self.values.get(index)
    }
    /// Read one compile-selected field without decoding the other row fields.
    /// The live vector interval proves the slot exists; the field token proves
    /// its exact codec span. This is a transient snapshot, not another owner.
    pub fn get_field<F: Codec>(
        &self,
        index: usize,
        field: cdk_rsx_engine_hylix::Field<T, F>,
    ) -> Option<Read<'_, F>> {
        if index >= self.len() {
            return None;
        }
        let at = self.values.offset(index as u64) + field.offset() as u64;
        Some(Read::new(must(with_storage_read(|storage| {
            cdk_rsx_engine_hylix::read_value(storage, self.values.block, at)
        }))))
    }
    pub fn get_mut(&mut self, index: usize) -> Option<Edit<'_, T>> {
        self.values.get_mut(index)
    }
    pub fn first(&self) -> Option<Read<'_, T>> {
        self.values.front()
    }
    pub fn last(&self) -> Option<Read<'_, T>> {
        self.values.back()
    }
    pub fn last_mut(&mut self) -> Option<Edit<'_, T>> {
        self.values.back_mut()
    }
    pub fn clear(&mut self) {
        self.values.clear();
    }
    pub fn truncate(&mut self, len: usize) {
        while self.len() > len {
            let value = self.pop().unwrap();
            must(with_storage(|storage| value.retire(storage)));
        }
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Read<'_, T>> {
        self.values.iter()
    }
    pub fn to_transient(&self) -> std::vec::Vec<T>
    where
        T: Copy,
    {
        self.values.to_transient()
    }
    pub fn from_transient(values: std::vec::Vec<T>) -> Self {
        Self {
            values: Queue::from_values(values),
        }
    }
    pub fn from_slice(values: &[T]) -> Self
    where
        T: Copy,
    {
        values.iter().copied().collect()
    }
    /// Transfer all values to transient owning carriers, reclaiming the buffer.
    pub fn into_transient(self) -> std::vec::Vec<T> {
        must(with_storage(|storage| {
            let values = self.values.read_all_in(storage)?;
            if !self.values.block.is_null() {
                storage.deallocate(self.values.block)?;
            }
            // Consuming the container transfers all existing element edges;
            // freeing its encoded buffer must not retire those children.
            Ok(values)
        }))
    }
}
impl<T: HylixValue> Codec for Vec<T> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("mod.rs", "sequence.rs");
    const SIZE: usize = Queue::<T>::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.values.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let values = Queue::decode(bytes)?;
        if values.head != 0 {
            return Err(Error::Corrupt("stable vector head"));
        }
        Ok(Self { values })
    }
}
// SAFETY: Vec owns precisely its unique ring carrier's live values.
unsafe impl<T: HylixValue> HylixValue for Vec<T> {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.values.retire(storage)
    }
}
impl<T: HylixValue> FromIterator<T> for Vec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self {
            values: values.into_iter().collect(),
        }
    }
}
impl<T: HylixValue + Ord> super::Key for Vec<T> {
    fn compare(&self, other: &Self, storage: &dyn Storage) -> core::cmp::Ordering {
        must(self.values.read_all_in(storage)).cmp(&must(other.values.read_all_in(storage)))
    }
}
impl<T: HylixValue + Ord> super::Key<[T]> for Vec<T> {
    fn compare(&self, other: &[T], storage: &dyn Storage) -> core::cmp::Ordering {
        must(self.values.read_all_in(storage)).as_slice().cmp(other)
    }
}
impl<T: HylixValue> Extend<T> for Vec<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        self.values.extend(values);
    }
}
impl<T: HylixValue, const N: usize> From<[T; N]> for Vec<T> {
    fn from(values: [T; N]) -> Self {
        values.into_iter().collect()
    }
}
