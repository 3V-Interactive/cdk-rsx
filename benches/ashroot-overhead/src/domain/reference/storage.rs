//! Direct SDK carriers. No Ashroot storage adapter or planner is used here.
#[cfg(feature = "hylix")]
use crate::model::Encoded;
use crate::model::{Id, Row};
use cdk_rsx_ashroot::{Error, Key, Result};
use core::ops::Bound;

#[derive(Clone, Default)]
pub struct Resources {
    #[cfg(feature = "minima")]
    inner: Option<MinimaResources>,
}
#[cfg(feature = "minima")]
#[derive(Clone)]
struct MinimaResources {
    root: cdk_rsx_engine_minima::Root,
    storage: std::rc::Rc<std::cell::RefCell<dyn cdk_rsx_engine_minima::Storage>>,
    buffer: std::rc::Rc<std::cell::RefCell<cdk_rsx_engine_minima::NodeBuffer>>,
}
impl Resources {
    #[cfg(feature = "minima")]
    pub fn minima<T: cdk_rsx_engine_minima::Storage + 'static>(
        root: cdk_rsx_engine_minima::Root,
        storage: std::rc::Rc<std::cell::RefCell<T>>,
    ) -> Result<Self> {
        if !storage
            .try_borrow()
            .map_err(|_| Error::Resource)?
            .same_root(&root)
        {
            return Err(Error::Resource);
        }
        Ok(Self {
            inner: Some(MinimaResources {
                root,
                storage,
                buffer: std::rc::Rc::new(std::cell::RefCell::new(
                    cdk_rsx_engine_minima::NodeBuffer::new(),
                )),
            }),
        })
    }
    #[cfg(feature = "minima")]
    pub fn root(&self) -> Result<cdk_rsx_engine_minima::Root> {
        Ok(self.inner.as_ref().ok_or(Error::Resource)?.root.clone())
    }
    #[cfg(feature = "minima")]
    fn read<T>(
        &self,
        run: impl FnOnce(&dyn cdk_rsx_engine_minima::Storage) -> Result<T>,
    ) -> Result<T> {
        let resources = self.inner.as_ref().ok_or(Error::Resource)?;
        let storage = resources
            .storage
            .try_borrow()
            .map_err(|_| Error::Resource)?;
        if !storage.same_root(&resources.root) {
            return Err(Error::Resource);
        }
        run(&*storage)
    }
    #[cfg(feature = "minima")]
    fn write<T>(
        &self,
        run: impl FnOnce(&mut dyn cdk_rsx_engine_minima::Storage) -> Result<T>,
    ) -> Result<T> {
        let resources = self.inner.as_ref().ok_or(Error::Resource)?;
        let mut storage = resources
            .storage
            .try_borrow_mut()
            .map_err(|_| Error::Resource)?;
        if !storage.same_root(&resources.root) {
            return Err(Error::Resource);
        }
        run(&mut *storage)
    }
    #[cfg(feature = "minima")]
    fn with<T>(
        &self,
        run: impl FnOnce(
            &mut dyn cdk_rsx_engine_minima::Storage,
            &mut cdk_rsx_engine_minima::Workspace<'_>,
        ) -> Result<T>,
    ) -> Result<T> {
        let resources = self.inner.as_ref().ok_or(Error::Resource)?;
        self.write(|storage| {
            let mut buffer = resources
                .buffer
                .try_borrow_mut()
                .map_err(|_| Error::Resource)?;
            run(storage, &mut buffer.workspace())
        })
    }
}

#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub type Rows<R> = cdk_rsx_collections::nyxus::Map<Id, R>;
#[cfg(feature = "hylix")]
pub type Rows<R> = cdk_rsx_collections::hylix::Map<Encoded<Id>, R>;
#[cfg(feature = "minima")]
pub struct Rows<R: cdk_rsx_engine_minima::Fixed> {
    slots: cdk_rsx_collections_minima::SlotArena<R>,
    directory: cdk_rsx_collections::nyxus::Map<Id, (u64, u64)>,
}
#[cfg(feature = "minima")]
unsafe impl<R: cdk_rsx_engine_minima::Fixed> cdk_rsx_engine_nyxus::NyxusData for Rows<R> {
    // Own helper meaning is explicit; the compiled walk separately collects
    // the concrete SlotArena<R> and retained directory carrier contracts.
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "ashroot-overhead-minima-primary",
        &[],
        &[
            cdk_rsx_engine_minima::MINIMA_POLICY,
            cdk_rsx_source_policy::source_policy!(),
        ],
    );
}

#[cfg(not(feature = "hylix"))]
pub type Index<K> = cdk_rsx_collections::nyxus::Set<(K, Id)>;
#[cfg(feature = "hylix")]
pub type Index<K> = cdk_rsx_collections::hylix::Set<Encoded<(K, Id)>>;
#[cfg(not(feature = "hylix"))]
pub type Unique<K> = cdk_rsx_collections::nyxus::Map<K, Id>;
#[cfg(feature = "hylix")]
pub type Unique<K> = cdk_rsx_collections::hylix::Map<Encoded<K>, Encoded<Id>>;

pub trait Value: 'static {
    fn base(&self) -> &Row;
    fn from_input(row: &crate::api::Row, payload: &[u8]) -> Result<Self>
    where
        Self: Sized;
    fn output(&self) -> crate::api::Row {
        self.base().output()
    }
    fn body(&self, _: &mut crate::api::Outcome) {}
    fn bonus(&self) -> Option<u64> {
        None
    }
    fn digest(out: &mut crate::api::Outcome, id: Id, row: Option<&Self>, kind: u8) -> bool
    where
        Self: Sized,
    {
        let accepted = out.row(id.0, row.map(Value::base), kind);
        if accepted
            && kind != 0
            && let Some(bonus) = row.and_then(Value::bonus)
        {
            out.mix(bonus)
        }
        if accepted
            && kind == 2
            && let Some(row) = row
        {
            row.body(out)
        }
        accepted
    }
}
impl Value for Row {
    fn base(&self) -> &Row {
        self
    }
    fn from_input(row: &crate::api::Row, _: &[u8]) -> Result<Self> {
        Self::from_input(row)
    }
}

#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub trait Stored: Value + cdk_rsx_engine_nyxus::NyxusData {}
#[cfg(not(any(feature = "hylix", feature = "minima")))]
impl<T: Value + cdk_rsx_engine_nyxus::NyxusData> Stored for T {}
#[cfg(feature = "hylix")]
pub trait Stored: Value + cdk_rsx_engine_hylix::HylixValue {}
#[cfg(feature = "hylix")]
impl<T: Value + cdk_rsx_engine_hylix::HylixValue> Stored for T {}
#[cfg(feature = "minima")]
pub trait Stored: Value + cdk_rsx_engine_minima::Fixed {}
#[cfg(feature = "minima")]
impl<T: Value + cdk_rsx_engine_minima::Fixed> Stored for T {}

pub fn rows_new<R: Stored>(resources: &Resources) -> Result<Rows<R>> {
    #[cfg(not(feature = "minima"))]
    {
        let _ = resources;
        Ok(Rows::new())
    }
    #[cfg(feature = "minima")]
    {
        resources.write(|storage| {
            Ok(Rows {
                slots: cdk_rsx_collections_minima::SlotArena::new(storage)
                    .map_err(|_| Error::Resource)?,
                directory: cdk_rsx_collections::nyxus::Map::new(),
            })
        })
    }
}
pub fn len<R: Stored>(rows: &Rows<R>) -> usize {
    #[cfg(not(feature = "minima"))]
    {
        rows.len()
    }
    #[cfg(feature = "minima")]
    {
        rows.directory.len()
    }
}
pub fn with<R: Stored, T>(
    rows: &Rows<R>,
    key: Id,
    resources: &Resources,
    read: impl FnOnce(Option<&R>) -> Result<T>,
) -> Result<T> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        read(rows.get(&key))
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        let row = rows.get(&Encoded(key));
        read(row.as_deref())
    }
    #[cfg(feature = "minima")]
    {
        let Some(&(index, generation)) = rows.directory.get(&key) else {
            return read(None);
        };
        let id = cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
            .map_err(|_| Error::Corrupt)?;
        let row = resources.with(|storage, workspace| {
            rows.slots
                .get(storage, id, workspace)
                .map_err(|_| Error::Corrupt)?
                .ok_or(Error::Corrupt)
        })?;
        read(Some(&row))
    }
}
pub fn contains<R: Stored>(rows: &Rows<R>, key: Id, resources: &Resources) -> Result<bool> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        Ok(rows.contains_key(&key))
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        Ok(rows.contains_by(|saved| saved.0.cmp(&key)))
    }
    #[cfg(feature = "minima")]
    {
        let Some(&(index, generation)) = rows.directory.get(&key) else {
            return Ok(false);
        };
        let id = cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
            .map_err(|_| Error::Corrupt)?;
        if !resources
            .read(|storage| rows.slots.contains(storage, id).map_err(|_| Error::Corrupt))?
        {
            return Err(Error::Corrupt);
        }
        Ok(true)
    }
}

/// Keep the checked primary directory entry until the input is installed.
/// Ordinary refusals precede callback success; all later failures must trap,
/// because the callback may already have committed the approved index delta.
#[cfg(feature = "minima")]
pub(super) fn edit<R: Stored, T>(
    rows: &mut Rows<R>,
    key: Id,
    mode: super::Mode,
    resources: &Resources,
    prepare: impl FnOnce(Option<&R>) -> Result<(R, T)>,
) -> Result<T> {
    use std::collections::btree_map::Entry;
    match rows.directory.entry(key) {
        Entry::Occupied(entry) => {
            let &(index, generation) = entry.get();
            let id =
                cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
                    .map_err(|_| Error::Corrupt)?;
            if matches!(mode, super::Mode::Insert) {
                if !resources
                    .read(|storage| rows.slots.contains(storage, id).map_err(|_| Error::Corrupt))?
                {
                    return Err(Error::Corrupt);
                }
                return Err(Error::DuplicatePrimary);
            }
            let old = resources.with(|storage, workspace| {
                rows.slots
                    .get(storage, id, workspace)
                    .map_err(|_| Error::Corrupt)?
                    .ok_or(Error::Corrupt)
            })?;
            // Both loans ended above, so application factories can read other
            // tables sharing this provider and node buffer.
            let (input, output) = prepare(Some(&old))?;
            drop(old);
            let live = resources
                .with(|storage, workspace| {
                    rows.slots
                        .set(storage, id, &input, workspace)
                        .map_err(|_| Error::Corrupt)
                })
                .expect("direct Minima approved replacement");
            assert!(live, "direct Minima approved slot disappeared");
            drop(entry);
            Ok(output)
        }
        Entry::Vacant(entry) => {
            if matches!(mode, super::Mode::Replace) {
                return Err(Error::MissingRow);
            }
            let (input, output) = prepare(None)?;
            let id = resources
                .with(|storage, workspace| {
                    rows.slots
                        .allocate(storage, &input, workspace)
                        .map_err(|_| Error::Resource)
                })
                .expect("direct Minima approved insertion");
            entry.insert((id.index(), id.generation()));
            Ok(output)
        }
    }
}

/// Remove the same occupied entry that supplied the immutable preflight row.
#[cfg(feature = "minima")]
pub(super) fn remove_with<R: Stored, T>(
    rows: &mut Rows<R>,
    key: Id,
    resources: &Resources,
    prepare: impl FnOnce(&R) -> Result<T>,
) -> Result<T> {
    use std::collections::btree_map::Entry;
    let Entry::Occupied(entry) = rows.directory.entry(key) else {
        return Err(Error::MissingRow);
    };
    let &(index, generation) = entry.get();
    let id = cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
        .map_err(|_| Error::Corrupt)?;
    let old = resources.with(|storage, workspace| {
        rows.slots
            .get(storage, id, workspace)
            .map_err(|_| Error::Corrupt)?
            .ok_or(Error::Corrupt)
    })?;
    let output = prepare(&old)?;
    drop(old);
    resources
        .write(|storage| {
            if rows
                .slots
                .remove_discard(storage, id)
                .map_err(|_| Error::Corrupt)?
            {
                Ok(())
            } else {
                Err(Error::Corrupt)
            }
        })
        .expect("direct Minima approved removal");
    entry.remove();
    Ok(output)
}

pub fn put<R: Stored>(rows: &mut Rows<R>, key: Id, row: R, resources: &Resources) -> Result<()> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        drop(rows.insert(key, row));
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        if let Some(old) = rows.insert(Encoded(key), row) {
            cdk_rsx_collections::hylix::retire(old);
        }
    }
    #[cfg(feature = "minima")]
    {
        use std::collections::btree_map::Entry;
        match rows.directory.entry(key) {
            Entry::Occupied(entry) => {
                let &(index, generation) = entry.get();
                let id = cdk_rsx_collections_minima::SlotId::new(
                    rows.slots.identity(),
                    index,
                    generation,
                )
                .expect("direct Minima slot identity");
                let live = resources
                    .with(|storage, workspace| {
                        rows.slots
                            .set(storage, id, &row, workspace)
                            .map_err(|_| Error::Corrupt)
                    })
                    .expect("direct Minima replacement");
                assert!(live, "direct Minima replacement missing");
            }
            Entry::Vacant(entry) => {
                let id = resources
                    .with(|storage, workspace| {
                        rows.slots
                            .allocate(storage, &row, workspace)
                            .map_err(|_| Error::Resource)
                    })
                    .expect("direct Minima insertion");
                entry.insert((id.index(), id.generation()));
            }
        }
    }
    Ok(())
}
pub fn remove<R: Stored>(rows: &mut Rows<R>, key: Id, resources: &Resources) -> Result<()> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        rows.remove(&key).ok_or(Error::Corrupt)?;
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        cdk_rsx_collections::hylix::retire(rows.remove(&Encoded(key)).ok_or(Error::Corrupt)?);
    }
    #[cfg(feature = "minima")]
    {
        use std::collections::btree_map::Entry;
        let Entry::Occupied(entry) = rows.directory.entry(key) else {
            panic!("direct Minima approved primary missing");
        };
        let &(index, generation) = entry.get();
        let id = cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
            .expect("direct Minima removal identity");
        resources
            .write(|storage| {
                if rows
                    .slots
                    .remove_discard(storage, id)
                    .map_err(|_| Error::Corrupt)?
                {
                    Ok(())
                } else {
                    Err(Error::Corrupt)
                }
            })
            .expect("direct Minima removal");
        entry.remove();
    }
    Ok(())
}
pub fn clear<R: Stored>(rows: &mut Rows<R>, resources: &Resources) -> Result<()> {
    let old = core::mem::replace(rows, rows_new(resources)?);
    retire(old);
    Ok(())
}
pub fn retire<R: Stored>(rows: Rows<R>) {
    #[cfg(feature = "hylix")]
    cdk_rsx_collections::hylix::retire(rows);
    #[cfg(not(feature = "hylix"))]
    drop(rows);
}
pub fn bounds<K: Ord + Copy>(
    mut bounds: (Bound<K>, Bound<K>),
    after: Option<K>,
) -> (Bound<K>, Bound<K>) {
    if let Some(after) = after {
        bounds.0 = match bounds.0 {
            Bound::Unbounded => Bound::Excluded(after),
            Bound::Included(k) if after >= k => Bound::Excluded(after),
            Bound::Excluded(k) if after > k => Bound::Excluded(after),
            b => b,
        };
    }
    bounds
}
pub fn empty<K: Ord>(bounds: &(Bound<K>, Bound<K>)) -> bool {
    match (&bounds.0, &bounds.1) {
        (Bound::Included(a), Bound::Included(b)) => a > b,
        (Bound::Included(a) | Bound::Excluded(a), Bound::Included(b) | Bound::Excluded(b)) => {
            a >= b
        }
        _ => false,
    }
}
pub fn keys<R: Stored>(
    rows: &Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    limit: usize,
) -> Vec<Id> {
    let mut out = Vec::new();
    key_visit(rows, range, after, limit, |id| {
        out.push(id);
        Ok(true)
    })
    .expect("infallible direct keys");
    out
}
pub fn key_visit<R: Stored>(
    rows: &Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    limit: usize,
    mut run: impl FnMut(Id) -> Result<bool>,
) -> Result<usize> {
    let range = bounds(range, after);
    if limit == 0 || empty(&range) {
        return Ok(0);
    }
    let mut n = 0;
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        for (&id, _) in rows.range(range).take(limit) {
            n += 1;
            if !run(id)? {
                break;
            }
        }
    }
    #[cfg(feature = "hylix")]
    {
        for id in rows
            .range_keys((range.0.map(Encoded), range.1.map(Encoded)))
            .take(limit)
        {
            n += 1;
            if !run(id.0)? {
                break;
            }
        }
    }
    #[cfg(feature = "minima")]
    {
        for (&id, _) in rows.directory.range(range).take(limit) {
            n += 1;
            if !run(id)? {
                break;
            }
        }
    }
    Ok(n)
}
pub fn visit<R: Stored>(
    rows: &Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    limit: usize,
    resources: &Resources,
    mut run: impl FnMut(Id, &R) -> Result<bool>,
) -> Result<usize> {
    let range = bounds(range, after);
    if limit == 0 || empty(&range) {
        return Ok(0);
    }
    let mut count = 0;
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        for (&id, row) in rows.range(range).take(limit) {
            count += 1;
            if !run(id, row)? {
                break;
            }
        }
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        for (id, row) in rows
            .range((range.0.map(Encoded), range.1.map(Encoded)))
            .take(limit)
        {
            count += 1;
            if !run(id.0, &row)? {
                break;
            }
        }
    }
    #[cfg(feature = "minima")]
    {
        for (&id, _) in rows.directory.range(range).take(limit) {
            count += 1;
            let keep = with(rows, id, resources, |row| {
                run(id, row.ok_or(Error::Corrupt)?)
            })?;
            if !keep {
                break;
            }
        }
    }
    Ok(count)
}

#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub struct ReadValue<'a, R: Stored>(&'a R);
#[cfg(feature = "hylix")]
pub struct ReadValue<'a, R: Stored>(cdk_rsx_collections::hylix::Read<'a, R>);
#[cfg(feature = "minima")]
pub struct ReadValue<'a, R: Stored>(R, core::marker::PhantomData<&'a R>);
impl<R: Stored> core::ops::Deref for ReadValue<'_, R> {
    type Target = R;
    fn deref(&self) -> &R {
        &self.0
    }
}
pub fn cursor<'a, R: Stored>(
    rows: &'a Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    resources: &'a Resources,
) -> impl Iterator<Item = Result<(Id, ReadValue<'a, R>)>> + 'a {
    let range = bounds(range, after);
    let valid = !empty(&range);
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        valid
            .then(|| rows.range(range))
            .into_iter()
            .flatten()
            .map(|(&id, row)| Ok((id, ReadValue(row))))
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        valid
            .then(|| rows.range((range.0.map(Encoded), range.1.map(Encoded))))
            .into_iter()
            .flatten()
            .map(|(id, row)| Ok((id.0, ReadValue(row))))
    }
    #[cfg(feature = "minima")]
    {
        valid
            .then(|| rows.directory.range(range))
            .into_iter()
            .flatten()
            .map(move |(&key, &(index, generation))| {
                let id = cdk_rsx_collections_minima::SlotId::new(
                    rows.slots.identity(),
                    index,
                    generation,
                )
                .map_err(|_| Error::Corrupt)?;
                let row = resources.with(|storage, workspace| {
                    rows.slots
                        .get(storage, id, workspace)
                        .map_err(|_| Error::Corrupt)?
                        .ok_or(Error::Corrupt)
                })?;
                Ok((key, ReadValue(row, core::marker::PhantomData)))
            })
    }
}
pub struct Bounded<I> {
    source: Option<I>,
    remaining: usize,
}
impl<I> Bounded<I> {
    pub fn new(source: I, limit: usize) -> Self {
        Self {
            source: (limit != 0).then_some(source),
            remaining: limit,
        }
    }
}
impl<I: Iterator> Iterator for Bounded<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            self.source = None;
            return None;
        }
        let item = self.source.as_mut()?.next();
        if item.is_some() {
            self.remaining -= 1;
            if self.remaining == 0 {
                self.source = None
            }
        } else {
            self.source = None;
            self.remaining = 0
        }
        item
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.source.is_some() {
                self.remaining
            } else {
                0
            }),
        )
    }
}

pub fn index_new<K: Key>() -> Index<K> {
    Index::new()
}
pub fn index_len<K: Key>(index: &Index<K>) -> usize {
    index.len()
}
pub fn index_insert<K: Key>(index: &mut Index<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert!(index.insert((key, id)), "direct index duplicate");
    #[cfg(feature = "hylix")]
    assert!(index.insert(Encoded((key, id))), "direct index duplicate");
}
pub fn index_remove<K: Key>(index: &mut Index<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert!(index.remove(&(key, id)), "direct index missing");
    #[cfg(feature = "hylix")]
    assert!(index.remove(&Encoded((key, id))), "direct index missing");
}
pub fn index_clear<K: Key>(index: &mut Index<K>) {
    index.clear()
}
pub fn index_visit<K: Key>(
    index: &Index<K>,
    range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
    limit: usize,
    mut visit: impl FnMut(K, Id) -> Result<bool>,
) -> Result<usize> {
    if limit == 0 {
        return Ok(0);
    }
    let low = match range.0 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(0))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(u64::MAX))),
    };
    let high = match range.1 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(u64::MAX))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(0))),
    };
    let range = bounds((low, high), after);
    if empty(&range) {
        return Ok(0);
    }
    let mut count = 0;
    #[cfg(not(feature = "hylix"))]
    {
        for &(key, id) in index.range(range).take(limit) {
            count += 1;
            if !visit(key, id)? {
                break;
            }
        }
    }
    #[cfg(feature = "hylix")]
    {
        for entry in index
            .range((range.0.map(Encoded), range.1.map(Encoded)))
            .take(limit)
        {
            count += 1;
            if !visit(entry.0.0, entry.0.1)? {
                break;
            }
        }
    }
    Ok(count)
}
pub fn index_range<K: Key>(
    index: &Index<K>,
    range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
    limit: usize,
) -> Vec<(K, Id)> {
    let mut out = Vec::new();
    index_visit(index, range, after, limit, |key, id| {
        out.push((key, id));
        Ok(true)
    })
    .expect("infallible direct range");
    out
}
pub fn conflict<K: Key>(index: &Index<K>, key: K, skip: Option<Id>) -> Option<Id> {
    // This inclusive equal-key prefix is nonempty by construction. Reusing
    // general pagination would add an unrelated tuple MIN/MAX comparison.
    let range = (
        Bound::Included((key, Id(0))),
        Bound::Included((key, Id(u64::MAX))),
    );
    #[cfg(not(feature = "hylix"))]
    {
        index
            .range(range)
            .find_map(|(_, id)| (Some(*id) != skip).then_some(*id))
    }
    #[cfg(feature = "hylix")]
    {
        index
            .range((range.0.map(Encoded), range.1.map(Encoded)))
            .find_map(|entry| {
                let id = entry.0.1;
                (Some(id) != skip).then_some(id)
            })
    }
}

/// Consume ascending primary entries without n fresh root searches. The safe
/// cursor checks each append; it is not claimed to be std's private bulk builder.
#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub fn map_values<R: Stored, N: Stored>(
    source: Rows<R>,
    _: &Resources,
    mut convert: impl FnMut(R) -> Result<N>,
) -> Result<Rows<N>> {
    let mut target = Rows::new();
    {
        let mut cursor = target.lower_bound_mut(Bound::Unbounded);
        for (id, row) in source {
            cursor
                .insert_before(id, convert(row)?)
                .map_err(|_| Error::Corrupt)?;
        }
    }
    Ok(target)
}
#[cfg(feature = "minima")]
pub fn map_values<R: Stored, N: Stored>(
    source: Rows<R>,
    resources: &Resources,
    mut convert: impl FnMut(R) -> Result<N>,
) -> Result<Rows<N>> {
    let mut target = rows_new(resources)?;
    for (&id, &(index, generation)) in source.directory.iter() {
        let slot =
            cdk_rsx_collections_minima::SlotId::new(source.slots.identity(), index, generation)
                .map_err(|_| Error::Corrupt)?;
        let row = resources.with(|storage, workspace| {
            source
                .slots
                .get(storage, slot, workspace)
                .map_err(|_| Error::Corrupt)?
                .ok_or(Error::Corrupt)
        })?;
        put(&mut target, id, convert(row)?, resources)?;
    }
    drop(source);
    Ok(target)
}
#[cfg(feature = "hylix")]
pub fn map_owned_values<R: Stored, N: Stored>(
    mut source: Rows<R>,
    mut convert: impl for<'s> FnMut(
        &'s cdk_rsx_collections::hylix::ownership::Owners,
        cdk_rsx_collections::hylix::ownership::Owned<'s, R>,
    ) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, N>>,
) -> Rows<N> {
    use cdk_rsx_collections::hylix::{ownership, transform};
    let mut target = Rows::new();
    ownership::scope(|owners| {
        drop(
            transform::values(owners, owners.take(&mut source), |row| {
                convert(owners, row)
                    .unwrap_or_else(|e| panic!("direct value migration refused: {e:?}"))
            })
            .replace(&mut target),
        );
    });
    target
}

pub fn index_cursor<K: Key>(
    index: &Index<K>,
    range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
) -> impl Iterator<Item = (K, Id)> + '_ {
    let low = match range.0 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(0))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(u64::MAX))),
    };
    let high = match range.1 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(u64::MAX))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(0))),
    };
    let range = bounds((low, high), after);
    let valid = !empty(&range);
    #[cfg(not(feature = "hylix"))]
    {
        valid
            .then(|| index.range(range))
            .into_iter()
            .flatten()
            .copied()
    }
    #[cfg(feature = "hylix")]
    {
        valid
            .then(|| index.range((range.0.map(Encoded), range.1.map(Encoded))))
            .into_iter()
            .flatten()
            .map(|entry| entry.0)
    }
}

/// A unique key has exactly one owner. A map omits the redundant PK from
/// comparison and encoding of the lookup key; it retains all ordered reads.
pub fn unique_get<K: Key>(index: &Unique<K>, key: K) -> Option<Id> {
    #[cfg(not(feature = "hylix"))]
    {
        index.get(&key).copied()
    }
    #[cfg(feature = "hylix")]
    {
        index.get(&Encoded(key)).map(|id| id.0)
    }
}
pub fn unique_insert<K: Key>(index: &mut Unique<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert!(index.insert(key, id).is_none(), "direct unique duplicate");
    #[cfg(feature = "hylix")]
    assert!(
        index.insert(Encoded(key), Encoded(id)).is_none(),
        "direct unique duplicate"
    );
}
pub fn unique_remove<K: Key>(index: &mut Unique<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert_eq!(index.remove(&key), Some(id), "direct unique missing");
    #[cfg(feature = "hylix")]
    assert!(
        index.remove(&Encoded(key)).is_some_and(|old| old.0 == id),
        "direct unique missing"
    );
}
pub fn unique_cursor<K: Key>(
    index: &Unique<K>,
    mut range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
) -> impl Iterator<Item = (K, Id)> + '_ {
    if let Some((after, _)) = after {
        range.0 = match range.0 {
            Bound::Unbounded => Bound::Included(after),
            Bound::Included(k) if after > k => Bound::Included(after),
            Bound::Excluded(k) if after > k => Bound::Included(after),
            bound => bound,
        };
    }
    let valid = !empty(&range);
    #[cfg(not(feature = "hylix"))]
    let source = valid
        .then(|| index.range(range))
        .into_iter()
        .flatten()
        .map(|(&key, &id)| (key, id));
    #[cfg(feature = "hylix")]
    let source = valid
        .then(|| index.range((range.0.map(Encoded), range.1.map(Encoded))))
        .into_iter()
        .flatten()
        .map(|(key, id)| (key.0, id.0));
    source.skip_while(move |entry| after.is_some_and(|after| *entry <= after))
}

#[cfg(test)]
mod controls {
    use super::*;

    #[test]
    fn equal_prefix_keeps_primary_extrema_and_skips_only_one_owner() {
        let check = || {
            let mut index = index_new::<u64>();
            for (key, id) in [(10, 7), (11, 0), (11, u64::MAX), (12, 9)] {
                index_insert(&mut index, key, Id(id));
            }
            assert_eq!(conflict(&index, 11, None), Some(Id(0)));
            assert_eq!(conflict(&index, 11, Some(Id(0))), Some(Id(u64::MAX)));
            assert_eq!(conflict(&index, 11, Some(Id(u64::MAX))), Some(Id(0)));
            assert_eq!(conflict(&index, 12, Some(Id(9))), None);
            assert_eq!(conflict(&index, 13, None), None);
            #[cfg(feature = "hylix")]
            cdk_rsx_collections::hylix::retire(index);
        };
        #[cfg(not(feature = "hylix"))]
        check();
        #[cfg(feature = "hylix")]
        {
            let mut arena = cdk_rsx_engine_hylix::Arena::format(
                cdk_rsx_platform::memory::VecMemory::new(),
                [83; 32],
            )
            .unwrap();
            cdk_rsx_engine_hylix::using(&mut arena, || {
                check();
                Ok(())
            })
            .unwrap();
        }
    }

    #[cfg(feature = "minima")]
    fn resources() -> Resources {
        let arena =
            cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::memory::VecMemory::new())
                .unwrap();
        Resources::minima(
            arena.root(),
            std::rc::Rc::new(std::cell::RefCell::new(arena)),
        )
        .unwrap()
    }
    #[cfg(feature = "minima")]
    fn row(id: u64) -> Row {
        Row::from_input(&crate::api::Row::seeded(id)).unwrap()
    }

    #[cfg(feature = "minima")]
    #[test]
    fn construction_presence_and_retirement_do_not_take_payload_workspace() {
        let resources = resources();
        let mut rows = rows_new::<Row>(&resources).unwrap();
        put(&mut rows, Id(1), row(1), &resources).unwrap();
        let held = resources.inner.as_ref().unwrap().buffer.borrow_mut();
        let empty = rows_new::<Row>(&resources).unwrap();
        assert!(contains(&rows, Id(1), &resources).unwrap());
        assert_eq!(
            with(&rows, Id(1), &resources, |row| Ok(row.copied())),
            Err(Error::Resource)
        );
        clear(&mut rows, &resources).unwrap();
        retire(empty);
        drop(held);
        assert_eq!(len(&rows), 0);
    }

    #[cfg(feature = "minima")]
    #[test]
    fn directory_edit_checks_identity_without_duplicate_payload_decode() {
        use crate::model::counts;
        let resources = resources();
        let mut rows = rows_new::<Row>(&resources).unwrap();
        put(&mut rows, Id(1), row(1), &resources).unwrap();
        counts::reset();
        assert_eq!(
            edit::<_, ()>(
                &mut rows,
                Id(1),
                super::super::Mode::Insert,
                &resources,
                |_| panic!("duplicate factory called")
            ),
            Err(Error::DuplicatePrimary)
        );
        #[cfg(feature = "counted")]
        {
            let count = counts::get();
            assert_eq!(count[counts::ID_COMPARE], 1);
            assert_eq!(count[counts::VALUE_DECODE], 0);
        }
        assert_eq!(
            edit::<_, ()>(
                &mut rows,
                Id(2),
                super::super::Mode::Replace,
                &resources,
                |_| panic!("missing factory called")
            ),
            Err(Error::MissingRow)
        );
        rows.directory.get_mut(&Id(1)).unwrap().1 += 1;
        assert_eq!(
            edit::<_, ()>(
                &mut rows,
                Id(1),
                super::super::Mode::Insert,
                &resources,
                |_| panic!("stale slot factory called")
            ),
            Err(Error::Corrupt)
        );
    }

    #[cfg(feature = "minima")]
    #[test]
    fn directory_edit_and_removal_release_loans_and_preserve_refusals() {
        use crate::model::counts;
        let resources = resources();
        let mut rows = rows_new::<Row>(&resources).unwrap();
        let mut other = rows_new::<Row>(&resources).unwrap();
        put(&mut rows, Id(1), row(1), &resources).unwrap();
        put(&mut other, Id(7), row(7), &resources).unwrap();
        assert_eq!(
            edit::<_, ()>(
                &mut rows,
                Id(1),
                super::super::Mode::Upsert,
                &resources,
                |old| {
                    assert_eq!(old, Some(&row(1)));
                    assert_eq!(
                        with(&other, Id(7), &resources, |saved| Ok(saved.copied()))?,
                        Some(row(7))
                    );
                    Err(Error::InvalidKey)
                }
            ),
            Err(Error::InvalidKey)
        );
        assert_eq!(
            with(&rows, Id(1), &resources, |saved| Ok(saved.copied())).unwrap(),
            Some(row(1))
        );
        assert_eq!(
            edit(
                &mut rows,
                Id(1),
                super::super::Mode::Replace,
                &resources,
                |old| Ok((row(9), old.unwrap().score))
            )
            .unwrap(),
            row(1).score
        );
        assert_eq!(
            remove_with::<_, ()>(&mut rows, Id(1), &resources, |_| Err(Error::InvalidKey)),
            Err(Error::InvalidKey)
        );
        assert_eq!(len(&rows), 1);
        counts::reset();
        assert_eq!(
            remove_with(&mut rows, Id(1), &resources, |saved| Ok(saved.score)).unwrap(),
            row(9).score
        );
        #[cfg(feature = "counted")]
        {
            let count = counts::get();
            assert_eq!(count[counts::ID_COMPARE], 1);
            // SDK remove returns the removed value and decodes its payload;
            // the separate fallible preflight also needs an immutable row.
            assert_eq!(count[counts::VALUE_DECODE], 2);
        }
        assert_eq!(len(&rows), 0);
        assert_eq!(
            remove_with::<_, ()>(&mut rows, Id(1), &resources, |_| panic!(
                "missing removal factory called"
            )),
            Err(Error::MissingRow)
        );
    }
}
