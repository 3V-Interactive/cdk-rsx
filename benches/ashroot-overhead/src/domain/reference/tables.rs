use super::storage::{self, Index, Resources, Rows, Stored};
use crate::{
    api,
    model::{self, Id, Row},
};
use cdk_rsx_ashroot::{DeleteRule, Error, Key, Result, Text};

/// Frozen source-row interpretation and common carrier helpers. Future row
/// conversion/output bodies belong only to their version's recipe below.
pub const COMMON_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!(
    "tables.rs",
    "storage.rs",
    "module.rs",
    "owning.rs",
    "../../model.rs"
);

#[cfg(not(feature = "hylix"))]
pub trait IndexState: Default + cdk_rsx_engine_nyxus::NyxusData {}
#[cfg(not(feature = "hylix"))]
impl<T: Default + cdk_rsx_engine_nyxus::NyxusData> IndexState for T {}
#[cfg(feature = "hylix")]
pub trait IndexState: Default + cdk_rsx_engine_hylix::HylixValue {}
#[cfg(feature = "hylix")]
impl<T: Default + cdk_rsx_engine_hylix::HylixValue> IndexState for T {}

pub struct State<R: Stored, I: IndexState> {
    pub rows: Rows<R>,
    pub indexes: I,
}
impl<R: Stored, I: IndexState> State<R, I> {
    pub fn new(resources: &Resources) -> Result<Self> {
        Ok(Self {
            rows: storage::rows_new(resources)?,
            indexes: I::default(),
        })
    }
}
#[cfg(not(feature = "hylix"))]
unsafe impl<R: Stored, I: IndexState> cdk_rsx_engine_nyxus::NyxusData for State<R, I> {
    const __NYXUS_POLICY: [u8; 32] = COMMON_POLICY;
}
#[cfg(feature = "hylix")]
impl<R: Stored, I: IndexState> cdk_rsx_engine_hylix::Codec for State<R, I> {
    const SIZE: usize = Rows::<R>::SIZE + I::SIZE;
    const __CODEC_POLICY: [u8; 32] = COMMON_POLICY;
    fn encode(&self, out: &mut [u8]) {
        self.rows.encode(&mut out[..Rows::<R>::SIZE]);
        self.indexes.encode(&mut out[Rows::<R>::SIZE..]);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(cdk_rsx_engine_hylix::Error::Bounds);
        }
        Ok(Self {
            rows: Rows::<R>::decode(&bytes[..Rows::<R>::SIZE])?,
            indexes: I::decode(&bytes[Rows::<R>::SIZE..])?,
        })
    }
}
#[cfg(feature = "hylix")]
unsafe impl<R: Stored, I: IndexState> cdk_rsx_engine_hylix::HylixValue for State<R, I> {
    fn retire(
        self,
        storage: &mut dyn cdk_rsx_engine_hylix::Storage,
    ) -> cdk_rsx_engine_hylix::Result<()> {
        self.rows.retire(storage)?;
        self.indexes.retire(storage)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum IndexKey {
    Number(u64),
    Name(Text<24>),
    Pair(u64, u64),
    Identity(Id),
}
impl IndexKey {
    pub fn api(self) -> api::Key {
        match self {
            Self::Number(a) => api::Key {
                a,
                ..Default::default()
            },
            Self::Name(text) => api::Key {
                text: text.as_str().to_owned(),
                ..Default::default()
            },
            Self::Pair(a, b) => api::Key {
                a,
                b,
                ..Default::default()
            },
            Self::Identity(id) => api::Key {
                a: id.0,
                ..Default::default()
            },
        }
    }
    pub fn mix(self, out: &mut api::Outcome, id: Id) {
        let (a, b, text) = match &self {
            Self::Number(a) => (*a, 0, ""),
            Self::Name(text) => (0, 0, text.as_str()),
            Self::Pair(a, b) => (*a, *b, ""),
            Self::Identity(id) => (id.0, 0, ""),
        };
        out.entry_parts(a, b, text, id.0);
    }
}
pub trait Formatted: Key {
    fn from_api(key: &api::Key) -> Result<Self>;
    fn index_key(self) -> IndexKey;
}
impl Formatted for u64 {
    fn from_api(key: &api::Key) -> Result<Self> {
        Ok(key.a)
    }
    fn index_key(self) -> IndexKey {
        IndexKey::Number(self)
    }
}
impl Formatted for Id {
    fn from_api(key: &api::Key) -> Result<Self> {
        Ok(Self(key.a))
    }
    fn index_key(self) -> IndexKey {
        IndexKey::Identity(self)
    }
}
impl Formatted for Text<24> {
    fn from_api(key: &api::Key) -> Result<Self> {
        Text::new(&key.text)
    }
    fn index_key(self) -> IndexKey {
        IndexKey::Name(self)
    }
}
impl Formatted for (u64, u64) {
    fn from_api(key: &api::Key) -> Result<Self> {
        Ok((key.a, key.b))
    }
    fn index_key(self) -> IndexKey {
        IndexKey::Pair(self.0, self.1)
    }
}
impl Formatted for cdk_rsx_ashroot::Desc<u64> {
    fn from_api(key: &api::Key) -> Result<Self> {
        Ok(Self(key.a))
    }
    fn index_key(self) -> IndexKey {
        IndexKey::Number(self.0)
    }
}

#[derive(Clone, Copy)]
pub struct Change<K> {
    pub old: Option<K>,
    pub new: Option<K>,
}
impl<K: Key> Change<K> {
    fn changed(&self) -> bool {
        self.old != self.new
    }
}
fn change<K: Key>(
    old: Option<&Row>,
    new: Option<&Row>,
    project: fn(&Row) -> Option<K>,
) -> Change<K> {
    Change {
        old: old.and_then(project),
        new: new.and_then(project),
    }
}
fn apply<K: Key>(index: &mut Index<K>, id: Id, change: Change<K>) {
    if change.changed() {
        if let Some(key) = change.old {
            storage::index_remove(index, key, id)
        }
        if let Some(key) = change.new {
            storage::index_insert(index, key, id)
        }
    }
}
fn entries<K: Formatted>(
    index: &Index<K>,
    request: &api::Request,
    limit: usize,
    run: impl FnMut(K, Id) -> Result<bool>,
) -> Result<usize> {
    storage::index_visit(
        index,
        request.bounds.map(K::from_api)?,
        request
            .after
            .as_ref()
            .map(|(key, id)| Ok::<_, Error>((K::from_api(key)?, Id(*id))))
            .transpose()?,
        limit,
        run,
    )
}
fn entries_hint<K: Formatted>(
    index: &Index<K>,
    request: &api::Request,
    out: &mut api::Outcome,
) -> Result<()> {
    let bounds = request.bounds.map(K::from_api)?;
    let after = request
        .after
        .as_ref()
        .map(|(key, id)| Ok::<_, Error>((K::from_api(key)?, Id(*id))))
        .transpose()?;
    let source = core::iter::once_with(|| storage::index_cursor(index, bounds, after)).flatten();
    let mut entries = storage::Bounded::new(source, request.visits as usize);
    for _ in 0..request.limit {
        let Some((key, id)) = entries.next() else {
            break;
        };
        key.index_key().mix(out, id);
    }
    let (low, high) = entries.size_hint();
    out.hint_low = low as u64;
    out.hint_high = high.map(|n| n as u64);
    Ok(())
}

fn p_age(row: &Row) -> Option<u64> {
    Some(model::age(row))
}
fn p_name(row: &Row) -> Option<Text<24>> {
    Some(model::name(row))
}
fn p_country(row: &Row) -> Option<u64> {
    Some(model::country(row))
}
fn p_score(row: &Row) -> Option<u64> {
    Some(model::score(row))
}
fn p_desc(row: &Row) -> Option<cdk_rsx_ashroot::Desc<u64>> {
    Some(cdk_rsx_ashroot::Desc(model::score(row)))
}
fn p_composite(row: &Row) -> Option<(u64, u64)> {
    Some(model::composite(row))
}
fn p_owner_score(row: &Row) -> Option<(u64, u64)> {
    Some(model::owner_score(row))
}

pub trait Spec: 'static {
    const ID: u8;
    const POLICY: [u8; 32] = COMMON_POLICY;
    type Indexes: IndexState;
    type Delta: Copy;
    fn prepare(
        indexes: &Self::Indexes,
        id: Id,
        old: Option<&Row>,
        new: Option<&Row>,
        exists: &mut impl FnMut(u8, Id) -> Result<bool>,
    ) -> Result<Self::Delta>;
    fn apply(indexes: &mut Self::Indexes, id: Id, delta: Self::Delta);
    fn clear(indexes: &mut Self::Indexes);
    fn visit(
        indexes: &Self::Indexes,
        request: &api::Request,
        limit: usize,
        visit: impl FnMut(IndexKey, Id) -> Result<bool>,
    ) -> Result<usize>;
    fn valid_index(index: u8) -> Result<()>;
    fn entries_hint(
        indexes: &Self::Indexes,
        request: &api::Request,
        out: &mut api::Outcome,
    ) -> Result<()>;
    fn index_len(indexes: &Self::Indexes, index: u8) -> Result<usize>;
    fn first(indexes: &Self::Indexes, index: u8, key: &api::Key) -> Result<Option<Id>>;
    fn incoming(
        indexes: &Self::Indexes,
        parent: u8,
        key: Id,
        visit: &mut impl FnMut(usize, Id, DeleteRule) -> Result<()>,
    ) -> Result<()>;
}
macro_rules! check_delta {
    (ordered,$index:expr,$delta:expr,$id:expr,$slot:expr,$exists:expr,$target:expr,$rule:expr) => {};
    (unique,$index:expr,$delta:expr,$id:expr,$slot:expr,$exists:expr,$target:expr,$rule:expr) => {
        if $delta.changed()
            && let Some(key) = $delta.new
            && storage::conflict($index, key, Some($id)).is_some()
        {
            return Err(Error::Unique { index: $slot });
        }
    };
    (foreign,$index:expr,$delta:expr,$id:expr,$slot:expr,$exists:expr,$target:expr,$rule:expr) => {
        if $delta.changed()
            && let Some(key) = $delta.new
            && !$exists($target, key)?
        {
            return Err(Error::MissingParent {
                table: $target as usize,
            });
        }
    };
}
macro_rules! incoming {
    (ordered,$index:expr,$parent:expr,$key:expr,$visit:expr,$slot:expr,$target:expr,$rule:expr) => {};
    (unique,$index:expr,$parent:expr,$key:expr,$visit:expr,$slot:expr,$target:expr,$rule:expr) => {};
    (foreign,$index:expr,$parent:expr,$key:expr,$visit:expr,$slot:expr,$target:expr,$rule:expr) => {
        if $parent == $target {
            storage::index_visit(
                $index,
                (
                    core::ops::Bound::Included($key),
                    core::ops::Bound::Included($key),
                ),
                None,
                usize::MAX,
                |_, id| {
                    $visit($slot, id, $rule)?;
                    Ok(true)
                },
            )?;
        }
    };
}
macro_rules! spec{
    ($name:ident,$state:ident,$indexes:ident,$id:expr;$( $slot:tt:$key:ty=>$projection:path,$kind:ident,$target:expr,$rule:expr );*$(;)?)=>{
        pub struct $name;
        pub type $indexes=($(Index<$key>,)*);
        pub type $state<R>=State<R,$indexes>;
        impl Spec for $name{
            const ID:u8=$id;type Indexes=($(Index<$key>,)*);type Delta=($(Change<$key>,)*);
            fn prepare(indexes:&Self::Indexes,id:Id,old:Option<&Row>,new:Option<&Row>,exists:&mut impl FnMut(u8,Id)->Result<bool>)->Result<Self::Delta>{let _=(&indexes,id,&exists,old,new);let delta=($(change::<$key>(old,new,$projection),)*);$(check_delta!($kind,&indexes.$slot,delta.$slot,id,$slot,exists,$target,$rule);)*Ok(delta)}
            fn apply(indexes:&mut Self::Indexes,id:Id,delta:Self::Delta){let _=(&indexes,id,&delta);$(apply(&mut indexes.$slot,id,delta.$slot);)*}
            fn clear(indexes:&mut Self::Indexes){let _=&indexes;$(storage::index_clear(&mut indexes.$slot);)*}
            #[allow(unused_mut)]
            fn visit(indexes:&Self::Indexes,request:&api::Request,limit:usize,mut visit:impl FnMut(IndexKey,Id)->Result<bool>)->Result<usize>{let _=(&indexes,&visit,limit);match request.index{$($slot=>entries(&indexes.$slot,request,limit,|key,id|visit(key.index_key(),id)),)*_=>Err(Error::InvalidKey)}}
            fn valid_index(index:u8)->Result<()>{match index{$($slot=>Ok(()),)*_=>Err(Error::InvalidKey)}}
            fn entries_hint(indexes:&Self::Indexes,request:&api::Request,out:&mut api::Outcome)->Result<()>{let _=(&indexes,&out);match request.index{$($slot=>entries_hint(&indexes.$slot,request,out),)*_=>Err(Error::InvalidKey)}}
            fn index_len(indexes:&Self::Indexes,index:u8)->Result<usize>{let _=&indexes;match index{$($slot=>Ok(storage::index_len(&indexes.$slot)),)*_=>Err(Error::InvalidKey)}}
            fn first(indexes:&Self::Indexes,index:u8,key:&api::Key)->Result<Option<Id>>{let _=(&indexes,key);match index{$($slot=>Ok(storage::conflict(&indexes.$slot,<$key as Formatted>::from_api(key)?,None)),)*_=>Err(Error::InvalidKey)}}
            fn incoming(indexes:&Self::Indexes,parent:u8,key:Id,visit:&mut impl FnMut(usize,Id,DeleteRule)->Result<()>)->Result<()>{let _=(&indexes,parent,key,&visit);$(incoming!($kind,&indexes.$slot,parent,key,visit,$slot,$target,$rule);)*Ok(())}
        }
    };
}
spec!(Zero,ZeroState,ZeroIndexes,api::table::ZERO;);
spec!(One,OneState,OneIndexes,api::table::ONE;0:cdk_rsx_ashroot::Desc<u64> =>p_desc,ordered,0,DeleteRule::Cascade);
spec!(Four,FourState,FourIndexes,api::table::FOUR;0:u64=>p_age,ordered,0,DeleteRule::Cascade;1:Text<24> =>p_name,ordered,0,DeleteRule::Cascade;2:u64=>p_country,ordered,0,DeleteRule::Cascade;3:cdk_rsx_ashroot::Desc<u64> =>p_desc,ordered,0,DeleteRule::Cascade);

spec!(Sparse,SparseState,SparseIndexes,api::table::SPARSE;0:u64=>model::sparse,ordered,0,DeleteRule::Cascade);
spec!(Parents,ParentsState,ParentsIndexes,api::table::PARENTS;0:u64=>p_score,ordered,0,DeleteRule::Cascade);
spec!(Cascade,CascadeState,CascadeIndexes,api::table::CASCADE;0:Id=>model::owner,foreign,api::table::PARENTS,DeleteRule::Cascade;1:Id=>model::car,foreign,api::table::PARENTS,DeleteRule::Cascade);
spec!(Restrict,RestrictState,RestrictIndexes,api::table::RESTRICT;0:Id=>model::owner,foreign,api::table::PARENTS,DeleteRule::Restrict);
spec!(Nullable,NullableState,NullableIndexes,api::table::NULLABLE;0:Id=>model::owner,foreign,api::table::PARENTS,DeleteRule::SetNull;1:Id=>model::car,foreign,api::table::PARENTS,DeleteRule::SetNull;2:(u64,u64)=>p_owner_score,unique,0,DeleteRule::Cascade);
spec!(Cycle,CycleState,CycleIndexes,api::table::CYCLE;0:Id=>model::owner,foreign,api::table::CYCLE,DeleteRule::Cascade;1:Id=>model::car,foreign,api::table::CYCLE,DeleteRule::Cascade);
spec!(Composite,CompositeState,CompositeIndexes,api::table::COMPOSITE;0:(u64,u64)=>p_composite,ordered,0,DeleteRule::Cascade);
spec!(Owned,OwnedState,OwnedIndexes,api::table::OWNED;0:u64=>p_age,ordered,0,DeleteRule::Cascade;1:Text<24> =>p_name,ordered,0,DeleteRule::Cascade;2:u64=>p_country,ordered,0,DeleteRule::Cascade;3:cdk_rsx_ashroot::Desc<u64> =>p_desc,ordered,0,DeleteRule::Cascade);
spec!(Migrate20,Migrate20State,Migrate20Indexes,api::table::MIG_REINDEX;0:u64=>p_score,ordered,0,DeleteRule::Cascade);
spec!(Migrate20New,Migrate20NewState,Migrate20NewIndexes,api::table::MIG_REINDEX;0:cdk_rsx_ashroot::Desc<u64> =>p_desc,ordered,0,DeleteRule::Cascade;1:u64=>p_country,ordered,0,DeleteRule::Cascade;2:Text<24> =>p_name,unique,0,DeleteRule::Cascade);
spec!(Migrate21,Migrate21State,Migrate21Indexes,api::table::MIG_RECODE;0:u64=>p_age,ordered,0,DeleteRule::Cascade;1:Text<24> =>p_name,ordered,0,DeleteRule::Cascade;2:u64=>p_country,ordered,0,DeleteRule::Cascade;3:cdk_rsx_ashroot::Desc<u64> =>p_desc,ordered,0,DeleteRule::Cascade);
spec!(Migrate22,Migrate22State,Migrate22Indexes,api::table::MIG_CONSUME;0:u64=>p_age,ordered,0,DeleteRule::Cascade;1:Text<24> =>p_name,ordered,0,DeleteRule::Cascade;2:u64=>p_country,ordered,0,DeleteRule::Cascade;3:cdk_rsx_ashroot::Desc<u64> =>p_desc,ordered,0,DeleteRule::Cascade);
spec!(Migrate23,Migrate23State,Migrate23Indexes,api::table::MIG_REMOVED;0:u64=>p_score,ordered,0,DeleteRule::Cascade);
spec!(Migrate24,Migrate24State,Migrate24Indexes,api::table::MIG_CHILD;0:Id=>model::owner,foreign,api::table::MIG_REINDEX,DeleteRule::Restrict);
spec!(Migrate25,Migrate25State,Migrate25Indexes,api::table::MIG_NEW;);
spec!(Migrate26,Migrate26State,Migrate26Indexes,api::table::MIG_SEED;);

pub struct Custom;
pub type CustomIndexes = u64;
pub type CustomState<R> = State<R, CustomIndexes>;
impl Spec for Custom {
    const ID: u8 = api::table::CUSTOM;
    type Indexes = u64;
    type Delta = i8;
    fn prepare(
        _: &u64,
        _: Id,
        old: Option<&Row>,
        new: Option<&Row>,
        _: &mut impl FnMut(u8, Id) -> Result<bool>,
    ) -> Result<i8> {
        Ok(new.is_some() as i8 - old.is_some() as i8)
    }
    fn apply(index: &mut u64, _: Id, delta: i8) {
        *index = index
            .checked_add_signed(delta as i64)
            .expect("direct counter overflow")
    }
    fn clear(index: &mut u64) {
        *index = 0
    }
    fn visit(
        _: &u64,
        _: &api::Request,
        _: usize,
        _: impl FnMut(IndexKey, Id) -> Result<bool>,
    ) -> Result<usize> {
        Err(Error::InvalidKey)
    }
    fn valid_index(_: u8) -> Result<()> {
        Err(Error::InvalidKey)
    }
    fn entries_hint(_: &u64, _: &api::Request, _: &mut api::Outcome) -> Result<()> {
        Err(Error::InvalidKey)
    }
    fn index_len(index: &u64, index_id: u8) -> Result<usize> {
        if index_id == 0 {
            Ok(*index as usize)
        } else {
            Err(Error::InvalidKey)
        }
    }
    fn first(_: &u64, _: u8, _: &api::Key) -> Result<Option<Id>> {
        Err(Error::InvalidKey)
    }
    fn incoming(
        _: &u64,
        _: u8,
        _: Id,
        _: &mut impl FnMut(usize, Id, DeleteRule) -> Result<()>,
    ) -> Result<()> {
        Ok(())
    }
}

/// Unique name uses the best direct map representation; nullable composite
/// uniqueness deliberately remains an ordered set to isolate that planner.
pub struct UniqueName;
pub type UniqueNameIndexes = (storage::Unique<Text<24>>, Index<u64>);
pub type UniqueNameState<R> = State<R, UniqueNameIndexes>;
fn name_query(
    request: &api::Request,
) -> Result<(
    (core::ops::Bound<Text<24>>, core::ops::Bound<Text<24>>),
    Option<(Text<24>, Id)>,
)> {
    Ok((
        request.bounds.map(Text::<24>::from_api)?,
        request
            .after
            .as_ref()
            .map(|(key, id)| Ok::<_, Error>((Text::<24>::from_api(key)?, Id(*id))))
            .transpose()?,
    ))
}
impl Spec for UniqueName {
    const ID: u8 = api::table::UNIQUE;
    type Indexes = UniqueNameIndexes;
    type Delta = (Change<Text<24>>, Change<u64>);
    fn prepare(
        indexes: &Self::Indexes,
        id: Id,
        old: Option<&Row>,
        new: Option<&Row>,
        _: &mut impl FnMut(u8, Id) -> Result<bool>,
    ) -> Result<Self::Delta> {
        let name = change(old, new, p_name);
        let age = change(old, new, p_age);
        if name.changed()
            && let Some(key) = name.new
            && let Some(owner) = storage::unique_get(&indexes.0, key)
            && owner != id
        {
            return Err(Error::Unique { index: 0 });
        }
        Ok((name, age))
    }
    fn apply(indexes: &mut Self::Indexes, id: Id, delta: Self::Delta) {
        if delta.0.changed() {
            if let Some(old) = delta.0.old {
                storage::unique_remove(&mut indexes.0, old, id)
            }
            if let Some(new) = delta.0.new {
                storage::unique_insert(&mut indexes.0, new, id)
            }
        }
        apply(&mut indexes.1, id, delta.1)
    }
    fn clear(indexes: &mut Self::Indexes) {
        indexes.0.clear();
        storage::index_clear(&mut indexes.1)
    }
    fn visit(
        indexes: &Self::Indexes,
        request: &api::Request,
        limit: usize,
        mut visit: impl FnMut(IndexKey, Id) -> Result<bool>,
    ) -> Result<usize> {
        match request.index {
            0 => {
                let (bounds, after) = name_query(request)?;
                let mut n = 0;
                if limit > 0 {
                    for (key, id) in storage::unique_cursor(&indexes.0, bounds, after).take(limit) {
                        n += 1;
                        if !visit(IndexKey::Name(key), id)? {
                            break;
                        }
                    }
                }
                Ok(n)
            }
            1 => entries(&indexes.1, request, limit, |key, id| {
                visit(IndexKey::Number(key), id)
            }),
            _ => Err(Error::InvalidKey),
        }
    }
    fn valid_index(index: u8) -> Result<()> {
        if index < 2 {
            Ok(())
        } else {
            Err(Error::InvalidKey)
        }
    }
    fn entries_hint(
        indexes: &Self::Indexes,
        request: &api::Request,
        out: &mut api::Outcome,
    ) -> Result<()> {
        match request.index {
            0 => {
                let (bounds, after) = name_query(request)?;
                let source =
                    core::iter::once_with(|| storage::unique_cursor(&indexes.0, bounds, after))
                        .flatten();
                let mut rows = storage::Bounded::new(source, request.visits as usize);
                for _ in 0..request.limit {
                    let Some((key, id)) = rows.next() else { break };
                    IndexKey::Name(key).mix(out, id)
                }
                let (low, high) = rows.size_hint();
                out.hint_low = low as u64;
                out.hint_high = high.map(|n| n as u64);
                Ok(())
            }
            1 => entries_hint(&indexes.1, request, out),
            _ => Err(Error::InvalidKey),
        }
    }
    fn index_len(indexes: &Self::Indexes, index: u8) -> Result<usize> {
        match index {
            0 => Ok(indexes.0.len()),
            1 => Ok(storage::index_len(&indexes.1)),
            _ => Err(Error::InvalidKey),
        }
    }
    fn first(indexes: &Self::Indexes, index: u8, key: &api::Key) -> Result<Option<Id>> {
        match index {
            0 => Ok(storage::unique_get(&indexes.0, Text::<24>::from_api(key)?)),
            1 => Ok(storage::conflict(&indexes.1, key.a, None)),
            _ => Err(Error::InvalidKey),
        }
    }
    fn incoming(
        _: &Self::Indexes,
        _: u8,
        _: Id,
        _: &mut impl FnMut(usize, Id, DeleteRule) -> Result<()>,
    ) -> Result<()> {
        Ok(())
    }
}
