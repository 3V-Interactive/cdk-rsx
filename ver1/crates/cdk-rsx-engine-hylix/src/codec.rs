use crate::{Block, Error, Result, Storage};
const CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("codec.rs");

/// A compiled, fixed positional record contract. SIZE is fixed by the type;
/// schemas are never discovered from stable bytes. Encoding receives exactly
/// SIZE bytes. Decoding owns transient values and creates no ownership edges.
/// Both operations are pure conversions: they do not mutate persistent state,
/// invoke domain callbacks or reenter Store.
/// The required own policy must cover a manual codec's implementation, owning
/// interpretation and helpers, including concrete contracts of erased encoded
/// type parameters. Derives capture the selected declaration; custom semantics
/// outside it remain explicit frozen-owner sources/dependencies. Encoded retained
/// carriers seed child codec policies at compile time without recursive constant
/// evaluation. An incidental Codec API on native data adds no codec policy.
pub trait Codec: Sized {
    /// Own positional interpretation recipe; child codec policies are collected
    /// by the compiled type walk rather than recursively evaluated here.
    #[doc(hidden)]
    const __CODEC_POLICY: [u8; 32];
    const SIZE: usize;
    fn encode(&self, out: &mut [u8]);
    fn decode(bytes: &[u8]) -> Result<Self>;

    /// Decode a complete sequence of nonzero-size positional values. A codec
    /// may specialize this operation when its typed and encoded slices coincide.
    fn decode_slice(bytes: &[u8]) -> Result<std::vec::Vec<Self>> {
        if Self::SIZE == 0 || !bytes.len().is_multiple_of(Self::SIZE) {
            return Err(Error::Bounds);
        }
        bytes.chunks_exact(Self::SIZE).map(Self::decode).collect()
    }

    /// Lend one exact encoding of nonzero-size values for a synchronous use.
    /// This creates no ownership edges, just like individual Codec operations.
    fn with_encoded_slice<R>(values: &[Self], visit: impl FnOnce(&[u8]) -> R) -> R {
        assert!(
            Self::SIZE > 0,
            "Hylix slices require nonzero-sized elements"
        );
        let len = values
            .len()
            .checked_mul(Self::SIZE)
            .expect("Hylix slice length");
        let mut bytes = vec![0; len];
        for (value, out) in values.iter().zip(bytes.chunks_exact_mut(Self::SIZE)) {
            value.encode(out);
        }
        visit(&bytes)
    }
}

/// A retained descriptor whose sole type argument is its encoded Codec payload.
/// The compiled catalog follows that logical argument in the codec context.
///
/// # Safety
/// Self must have exactly one type argument implementing Codec, and that type
/// must describe its complete encoded payload. The descriptor's native proof
/// still owns its allocation, retirement, helper and engine interpretation.
#[doc(hidden)]
pub unsafe trait CodecCarrier: 'static {}

/// Fresh compiler metadata only; the raw receiver is never read.
#[doc(hidden)]
pub trait Interpretation: interpretation_sealed::Sealed {
    fn policy(self: *const Self) -> [u8; 32];
    fn size(self: *const Self) -> usize;
}
mod interpretation_sealed {
    pub trait Sealed {}
    impl<T: super::Codec> Sealed for T {}
}
// TypeId already requires a static concrete type. The pinned reflection MVP
// misses this blanket implementation when a redundant `+ 'static` is added.
impl<T: Codec> Interpretation for T {
    fn policy(self: *const Self) -> [u8; 32] {
        T::__CODEC_POLICY
    }
    fn size(self: *const Self) -> usize {
        T::SIZE
    }
}

/// One statically compiled field in an exact positional record codec.
/// Named-struct Codec derives expose `Record::FIELDS` with the original field
/// visibility. Tokens carry no live allocation, decoded value or owning edge.
///
/// ```compile_fail
/// mod owner {
///     #[derive(cdk_rsx_engine_hylix::Codec)]
///     pub struct Record { secret: u64 }
/// }
/// let field = owner::Record::FIELDS.secret;
/// ```
///
/// ```compile_fail
/// #[derive(cdk_rsx_engine_hylix::Codec)]
/// enum State { Count { value: u64 } }
/// let field = State::FIELDS.value;
/// ```
///
/// ```compile_fail
/// #[derive(cdk_rsx_engine_hylix::Codec)]
/// struct Left { value: u64 }
/// #[derive(cdk_rsx_engine_hylix::Codec)]
/// struct Right { value: u64 }
/// let field: cdk_rsx_engine_hylix::Field<Left, u64> = Right::FIELDS.value;
/// ```
pub struct Field<Record: Codec, Value: Codec> {
    offset: usize,
    native_offset: usize,
    marker: core::marker::PhantomData<fn(Record) -> Value>,
}
impl<Record: Codec, Value: Codec> Copy for Field<Record, Value> {}
impl<Record: Codec, Value: Codec> Clone for Field<Record, Value> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<Record: Codec, Value: Codec> Field<Record, Value> {
    /// Constructed by the codec that owns the complete positional contract.
    ///
    /// # Safety
    /// The span must encode exactly one complete Value field in Record, with
    /// that field's precise ownership and codec contract. It must not overlap
    /// another field or select bytes conditional on a runtime discriminant.
    /// native_offset must be the same field's current Rust offset_of!, in a
    /// valid, aligned Record. Neither offset is interchangeable with the other.
    #[doc(hidden)]
    pub const unsafe fn new(offset: usize, native_offset: usize) -> Self {
        assert!(offset <= Record::SIZE && Value::SIZE <= Record::SIZE - offset);
        assert!(native_offset <= core::mem::size_of::<Record>());
        assert!(core::mem::size_of::<Value>() <= core::mem::size_of::<Record>() - native_offset);
        assert!(core::mem::align_of::<Record>() >= core::mem::align_of::<Value>());
        assert!(native_offset.is_multiple_of(core::mem::align_of::<Value>()));
        Self {
            offset,
            native_offset,
            marker: core::marker::PhantomData,
        }
    }

    pub const fn offset(self) -> usize {
        self.offset
    }

    /// Select a nested field without decoding either containing record.
    pub const fn then<Nested: Codec>(self, field: Field<Value, Nested>) -> Field<Record, Nested> {
        // SAFETY: the two complete field spans compose the same exact codecs.
        unsafe {
            Field::new(
                self.offset + field.offset,
                self.native_offset + field.native_offset,
            )
        }
    }

    /// Borrow the current native field, rather than decoding its stable bytes.
    #[inline]
    pub fn get<'a>(self, record: &'a Record) -> &'a Value {
        // SAFETY: the token constructor proves this exact aligned native field;
        // the returned reference inherits the complete record's borrow.
        unsafe {
            &*(core::ptr::from_ref(record)
                .byte_add(self.native_offset)
                .cast::<Value>())
        }
    }

    #[inline]
    pub fn get_mut<'a>(self, record: &'a mut Record) -> &'a mut Value {
        // SAFETY: the same complete field proof, with an exclusive parent loan.
        unsafe {
            &mut *(core::ptr::from_mut(record)
                .byte_add(self.native_offset)
                .cast::<Value>())
        }
    }
}

/// A complete Hylix value's explicit ownership contract.
///
/// # Safety
/// Normal Drop and decoding must never reclaim persisted children. retire is
/// called once only when the actual owning edge is removed; it must recursively
/// reclaim precisely that edge's owned resources. Nonowning snapshots must not
/// be passed to retire. Shared implementations own their explicit sharing policy.
pub unsafe trait HylixValue: Codec + 'static {
    /// Add the owning persisted edges implemented by explicitly shared
    /// carriers. Unique containers transfer ownership without adding edges.
    /// Decoding, reads and ordinary Clone never call this hook.
    fn retain(&self, _storage: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
    fn retire(self, storage: &mut dyn Storage) -> Result<()>;
}

/// A struct whose complete ownership contract is the union of its fields.
/// Derived `HylixValue` emits this proof for structs. It has no runtime data
/// or methods; structural owner moves require it at compile time.
///
/// # Safety
/// Retain and retire must delegate exactly once to each field's HylixValue
/// contract. No field may be treated as a nonowning alias, and the record must
/// not add hidden owning edges. Moving all fields must move the whole owner.
pub unsafe trait FieldwiseValue: HylixValue {}

/// Reusable transient I/O workspace, never an authoritative durable cache.
#[derive(Default)]
pub struct Buffer {
    bytes: std::vec::Vec<u8>,
}
impl Buffer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn bytes(&mut self, len: usize) -> &mut [u8] {
        self.bytes.resize(len, 0);
        &mut self.bytes
    }
    pub fn read<T: Codec>(&mut self, storage: &dyn Storage, block: Block, at: u64) -> Result<T> {
        let bytes = self.bytes(T::SIZE);
        storage.read(block, at, bytes)?;
        T::decode(bytes)
    }
    pub fn write<T: Codec>(
        &mut self,
        storage: &mut dyn Storage,
        block: Block,
        at: u64,
        value: &T,
    ) -> Result<()> {
        let bytes = self.bytes(T::SIZE);
        value.encode(bytes);
        storage.write(block, at, bytes)
    }
}
pub fn encode<T: Codec>(value: &T) -> std::vec::Vec<u8> {
    let mut bytes = vec![0; T::SIZE];
    value.encode(&mut bytes);
    bytes
}
/// Encode for one synchronous operation without allocating a transient buffer
/// for ordinary fixed records. Large codecs keep their exact-size heap buffer;
/// neither workspace survives the callback or becomes a decoded-value cache.
#[inline]
pub fn with_encoded<T: Codec, R>(value: &T, visit: impl FnOnce(&[u8]) -> R) -> R {
    const INLINE_BYTES: usize = 4_096;
    if T::SIZE <= INLINE_BYTES {
        let mut workspace = core::mem::MaybeUninit::<[u8; INLINE_BYTES]>::uninit();
        // SAFETY: the allocation has INLINE_BYTES bytes and the branch proves
        // T::SIZE fits. Initialize precisely the prefix exposed as a slice;
        // no reference to the uninitialized tail is ever formed or read.
        let bytes = unsafe {
            let pointer = workspace.as_mut_ptr().cast::<u8>();
            pointer.write_bytes(0, T::SIZE);
            core::slice::from_raw_parts_mut(pointer, T::SIZE)
        };
        value.encode(bytes);
        visit(bytes)
    } else {
        visit(&encode(value))
    }
}
pub fn decode<T: Codec>(bytes: &[u8]) -> Result<T> {
    if bytes.len() != T::SIZE {
        return Err(Error::Bounds);
    }
    T::decode(bytes)
}
pub fn read_value<T: Codec>(storage: &dyn Storage, block: Block, at: u64) -> Result<T> {
    let mut value = None;
    storage.read_with(block, at, T::SIZE, &mut |bytes| {
        value = Some(T::decode(bytes)?);
        Ok(())
    })?;
    Ok(value.expect("Storage::read_with must call its visitor"))
}
pub fn write_value<T: Codec>(
    storage: &mut dyn Storage,
    block: Block,
    at: u64,
    value: &T,
) -> Result<()> {
    with_encoded(value, |bytes| storage.write(block, at, bytes))
}

macro_rules! scalars {
    ($($ty:ty),* $(,)?) => { $(
        impl Codec for $ty {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
            const SIZE: usize = std::mem::size_of::<Self>();
            fn encode(&self, out: &mut [u8]) { out.copy_from_slice(&self.to_le_bytes()); }
            fn decode(bytes: &[u8]) -> Result<Self> {
                Ok(Self::from_le_bytes(bytes.try_into().map_err(|_| Error::Bounds)?))
            }
        }
        // SAFETY: a scalar owns no stable resources.
        unsafe impl HylixValue for $ty { fn retire(self, _: &mut dyn Storage) -> Result<()> { Ok(()) } }
    )* };
}
scalars!(u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64);
impl Codec for u8 {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
    const SIZE: usize = 1;
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&[*self]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        match bytes {
            [value] => Ok(*value),
            _ => Err(Error::Bounds),
        }
    }
    fn decode_slice(bytes: &[u8]) -> Result<std::vec::Vec<Self>> {
        Ok(bytes.to_vec())
    }
    fn with_encoded_slice<R>(values: &[Self], visit: impl FnOnce(&[u8]) -> R) -> R {
        visit(values)
    }
}
// SAFETY: a byte owns no stable resources.
unsafe impl HylixValue for u8 {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
macro_rules! words {
    ($($ty:ty => $fixed:ty),* $(,)?) => { $(
        impl Codec for $ty {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
            const SIZE: usize = 8;
            fn encode(&self, out: &mut [u8]) {
                <$fixed>::try_from(*self).expect("Hylix word exceeds 64 bits").encode(out);
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
                Self::try_from(<$fixed>::decode(bytes)?).map_err(|_| Error::Overflow)
            }
        }
        // SAFETY: an integer word owns no stable resources.
        unsafe impl HylixValue for $ty { fn retire(self, _: &mut dyn Storage) -> Result<()> { Ok(()) } }
    )* };
}
words!(usize => u64, isize => i64);
impl Codec for ic_principal::Principal {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
    const SIZE: usize = 30;
    fn encode(&self, out: &mut [u8]) {
        assert_eq!(out.len(), Self::SIZE);
        out.fill(0);
        let bytes = self.as_slice();
        out[0] = bytes.len() as u8;
        out[1..1 + bytes.len()].copy_from_slice(bytes);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Bounds);
        }
        let len = bytes[0] as usize;
        if len > 29 {
            return Err(Error::Corrupt("Hylix principal length"));
        }
        Ok(Self::from_slice(&bytes[1..1 + len]))
    }
}
// SAFETY: a Principal owns no stable resources.
unsafe impl HylixValue for ic_principal::Principal {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
impl Codec for bool {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
    const SIZE: usize = 1;
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&[u8::from(*self)]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        match bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(Error::Corrupt("Hylix bool")),
        }
    }
}
// SAFETY: bool owns no stable resources.
unsafe impl HylixValue for bool {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
impl Codec for () {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
    const SIZE: usize = 0;
    fn encode(&self, out: &mut [u8]) {
        assert!(out.is_empty());
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() {
            Ok(())
        } else {
            Err(Error::Bounds)
        }
    }
}
// SAFETY: unit owns no stable resources.
unsafe impl HylixValue for () {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
impl<T: Codec> Codec for Option<T> {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
    const SIZE: usize = 1 + T::SIZE;
    fn encode(&self, out: &mut [u8]) {
        match self {
            Some(value) => {
                out[0] = 1;
                value.encode(&mut out[1..]);
            }
            None => out.fill(0),
        }
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Bounds);
        }
        match bytes[0] {
            0 => Ok(None),
            1 => T::decode(&bytes[1..]).map(Some),
            _ => Err(Error::Corrupt("Hylix option")),
        }
    }
}
// SAFETY: ownership is exactly the present value's ownership.
unsafe impl<T: HylixValue> HylixValue for Option<T> {
    fn retain(&self, storage: &mut dyn Storage) -> Result<()> {
        if let Some(value) = self {
            value.retain(storage)?;
        }
        Ok(())
    }
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        if let Some(value) = self {
            value.retire(storage)?;
        }
        Ok(())
    }
}
impl<T: Codec, const N: usize> Codec for [T; N] {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
    const SIZE: usize = T::SIZE * N;
    fn encode(&self, out: &mut [u8]) {
        assert_eq!(out.len(), Self::SIZE);
        for (i, value) in self.iter().enumerate() {
            value.encode(&mut out[i * T::SIZE..(i + 1) * T::SIZE]);
        }
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Bounds);
        }
        std::array::try_from_fn(|i| T::decode(&bytes[i * T::SIZE..(i + 1) * T::SIZE]))
    }
}
// SAFETY: every element's unique owning edge is retired exactly once.
unsafe impl<T: HylixValue, const N: usize> HylixValue for [T; N] {
    fn retain(&self, storage: &mut dyn Storage) -> Result<()> {
        for value in self {
            value.retain(storage)?;
        }
        Ok(())
    }
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        for value in self {
            value.retire(storage)?;
        }
        Ok(())
    }
}
macro_rules! tuples {
    ($(($($ty:ident:$index:tt),+)),+ $(,)?) => { $(
        impl<$($ty: Codec),+> Codec for ($($ty,)+) {
    const __CODEC_POLICY: [u8; 32] = CODEC_POLICY;
            const SIZE: usize = 0 $(+ $ty::SIZE)+;
            fn encode(&self, out: &mut [u8]) {
                assert_eq!(out.len(), Self::SIZE);
                let mut at = 0;
                $( self.$index.encode(&mut out[at..at + $ty::SIZE]); at += $ty::SIZE; )+
                let _ = at;
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
                if bytes.len() != Self::SIZE { return Err(Error::Bounds); }
                let mut at = 0;
                let value = ($( { let value = $ty::decode(&bytes[at..at + $ty::SIZE])?; at += $ty::SIZE; value }, )+);
                let _ = at;
                Ok(value)
            }
        }
        // SAFETY: tuple fields delegate their precise owning edges.
        unsafe impl<$($ty: HylixValue),+> HylixValue for ($($ty,)+) {
            fn retain(&self, storage: &mut dyn Storage) -> Result<()> { $(self.$index.retain(storage)?;)+ Ok(()) }
            fn retire(self, storage: &mut dyn Storage) -> Result<()> { $(self.$index.retire(storage)?;)+ Ok(()) }
        }
    )+ };
}
tuples!((A:0), (A:0,B:1), (A:0,B:1,C:2), (A:0,B:1,C:2,D:3), (A:0,B:1,C:2,D:3,E:4), (A:0,B:1,C:2,D:3,E:4,F:5));
