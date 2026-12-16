//! Native-only reflection for the actual Serde/Postcard representation.
use ic_wire::typescript::{GenerationError, SchemaContext};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
pub type Schema = serde_json::Value;

/// Metadata for a transport type. It must describe its actual Serde encoding.
/// The derive rejects representation-changing Serde options it cannot model.
/// Public integer fields use fixed widths so host descriptors describe either
/// Wasm target. Pointer-sized integers have no implementation, including aliases.
///
/// ```compile_fail,E0277
/// #[derive(cdk_rsx_wire::WireType)]
/// struct Request { count: usize }
/// ```
///
/// ```compile_fail,E0277
/// type Position = isize;
/// #[derive(cdk_rsx_wire::WireType)]
/// struct Response { positions: Vec<Position> }
/// ```
pub trait WireType {
    fn wire_type(registry: &mut Registry) -> Schema;
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Definition {
    Fixed(&'static str),
    Evolving(&'static str),
}

type Projection = fn(&mut SchemaContext) -> Result<Schema, GenerationError>;

/// A build-time type registry. Reserving names before fields permits recursive DTOs.
#[derive(Default)]
pub struct Registry {
    pub types: BTreeMap<String, Schema>,
    names: BTreeMap<Definition, String>,
    next: usize,
    pub(crate) recursive: BTreeMap<String, Projection>,
}
impl Registry {
    pub fn define<T: ?Sized>(&mut self, build: impl FnOnce(&mut Self) -> Schema) -> Schema {
        self.define_as(Definition::Fixed(std::any::type_name::<T>()), |r, _| {
            build(r)
        })
    }

    /// Like `define`, with a typed projection for recursive fields in `Fixed<T>`.
    pub fn define_wire_type<T: WireType + ?Sized>(
        &mut self,
        build: impl FnOnce(&mut Self) -> Schema,
    ) -> Schema {
        let key = Definition::Fixed(std::any::type_name::<T>());
        if let Some(name) = self.names.get(&key)
            && !self.types.contains_key(name)
        {
            // A reference to a definition still being built closes a cycle.
            // Box is transparent to WireType and lets T be unsized.
            self.recursive.insert(
                name.clone(),
                SchemaContext::describe::<crate::evolve::Fixed<Box<T>>>,
            );
        }
        self.define_as(key, |r, _| build(r))
    }

    fn next_name(&mut self) -> String {
        let name = format!("Type{}", self.next);
        self.next += 1;
        name
    }

    fn define_as(
        &mut self,
        key: Definition,
        build: impl FnOnce(&mut Self, &str) -> Schema,
    ) -> Schema {
        if let Some(name) = self.names.get(&key) {
            return json!({"k":"ref", "name":name});
        }
        let name = self.next_name();
        self.names.insert(key, name.clone());
        let schema = build(self, &name);
        self.types.insert(name.clone(), schema);
        json!({"k":"ref", "name":name})
    }

    pub(crate) fn define_evolving<T>(
        &mut self,
        build: impl FnOnce() -> BTreeMap<String, Schema>,
    ) -> Schema {
        self.define_as(
            Definition::Evolving(std::any::type_name::<T>()),
            |r, name| {
                let mut types = build();
                let mut root = types.remove("Value").expect("evolving Wire schema root");
                if types.is_empty() {
                    return root;
                }
                // The upstream named collector gives Value an alias. Reserve every
                // local name before rewriting references, including back edges.
                let target = root["name"]
                    .as_str()
                    .expect("named Wire schema root")
                    .to_owned();
                root = types.remove(&target).expect("named Wire schema definition");
                let mut names: BTreeMap<_, _> =
                    types.keys().map(|k| (k.clone(), r.next_name())).collect();
                names.insert(target, name.to_owned());
                rewrite_refs(&mut root, &names);
                for (key, mut value) in types {
                    rewrite_refs(&mut value, &names);
                    r.types.insert(names[&key].clone(), value);
                }
                root
            },
        )
    }

    /// Share exactly equal generated definitions after collecting all schemas.
    /// Explicit payload aliases remain named. This does not expand references or
    /// identify recursive graphs; every property and existing reference matters.
    pub fn deduplicate<'a>(&mut self, roots: impl IntoIterator<Item = &'a mut Schema>) {
        let mut definitions: BTreeMap<String, String> = BTreeMap::new();
        let mut aliases = BTreeMap::new();
        // Registration order preserves established names when payloads are added.
        for index in 0..self.next {
            let name = format!("Type{index}");
            let Some(schema) = self.types.get(&name) else {
                continue;
            };
            let key = serde_json::to_string(schema).expect("JSON schema serialization");
            if let Some(canonical) = definitions.get(&key) {
                aliases.insert(name, canonical.clone());
            } else {
                definitions.insert(key, name);
            }
        }
        if aliases.is_empty() {
            return;
        }
        self.types.retain(|name, _| !aliases.contains_key(name));
        for schema in self.types.values_mut() {
            rewrite_refs(schema, &aliases);
        }
        for schema in roots {
            rewrite_refs(schema, &aliases);
        }
        for name in self.names.values_mut() {
            if let Some(canonical) = aliases.get(name) {
                *name = canonical.clone();
            }
        }
    }
}

fn rewrite_refs(schema: &mut Schema, aliases: &BTreeMap<String, String>) {
    match schema["k"].as_str() {
        Some("ref") => {
            if let Some(canonical) = schema["name"].as_str().and_then(|name| aliases.get(name)) {
                schema["name"] = canonical.clone().into();
            }
        }
        Some("newtype" | "list" | "array" | "option" | "recover") => {
            rewrite_refs(&mut schema["item"], aliases);
        }
        Some("result") => {
            rewrite_refs(&mut schema["ok"], aliases);
            rewrite_refs(&mut schema["err"], aliases);
        }
        Some("tuple" | "extension-tuple") => {
            if let Some(items) = schema["items"].as_array_mut() {
                for item in items {
                    rewrite_refs(item, aliases);
                }
            }
        }
        Some("record" | "extension-record" | "enum" | "open-variant") => {
            let key = if matches!(schema["k"].as_str(), Some("record" | "extension-record")) {
                "fields"
            } else {
                "variants"
            };
            if let Some(fields) = schema[key].as_array_mut() {
                for field in fields {
                    rewrite_refs(&mut field["value"], aliases);
                }
            }
        }
        _ => {}
    }
    if let Some(extensions) = schema.get_mut("extensions").and_then(Schema::as_array_mut) {
        for extension in extensions {
            rewrite_refs(&mut extension["value"], aliases);
        }
    }
}
macro_rules! scalar {
    ($t:ty, $kind:literal) => { impl WireType for $t { fn wire_type(_: &mut Registry)->Schema { json!({"k":$kind}) } } };
    ($t:ty, $kind:literal, $bits:expr) => { impl WireType for $t { fn wire_type(_: &mut Registry)->Schema { json!({"k":$kind,"bits":$bits}) } } };
}
scalar!((), "unit");
scalar!(bool, "bool");
scalar!(str, "text");
scalar!(String, "text");
scalar!(u8, "u", 8);
scalar!(u16, "u", 16);
scalar!(u32, "u", 32);
scalar!(u64, "u", 64);
scalar!(u128, "u", 128);
scalar!(i8, "i", 8);
scalar!(i16, "i", 16);
scalar!(i32, "i", 32);
scalar!(i64, "i", 64);
scalar!(i128, "i", 128);
impl WireType for f32 {
    fn wire_type(_: &mut Registry) -> Schema {
        json!({"k":"float","bits":32,"allowNonFinite":true})
    }
}
impl WireType for f64 {
    fn wire_type(_: &mut Registry) -> Schema {
        json!({"k":"float","bits":64,"allowNonFinite":true})
    }
}
impl WireType for ic_principal::Principal {
    fn wire_type(_: &mut Registry) -> Schema {
        json!({"k":"principal"})
    }
}
impl WireType for crate::Nat {
    fn wire_type(_: &mut Registry) -> Schema {
        json!({"k":"nat"})
    }
}
impl WireType for crate::Int {
    fn wire_type(_: &mut Registry) -> Schema {
        json!({"k":"int"})
    }
}
impl WireType for serde_bytes::ByteBuf {
    fn wire_type(_: &mut Registry) -> Schema {
        json!({"k":"bytes"})
    }
}
impl WireType for serde_bytes::Bytes {
    fn wire_type(_: &mut Registry) -> Schema {
        json!({"k":"bytes"})
    }
}
impl<T: WireType + ?Sized> WireType for &T {
    fn wire_type(r: &mut Registry) -> Schema {
        T::wire_type(r)
    }
}
impl<T: WireType + ?Sized> WireType for Box<T> {
    fn wire_type(r: &mut Registry) -> Schema {
        T::wire_type(r)
    }
}
impl<T: WireType> WireType for Vec<T> {
    fn wire_type(r: &mut Registry) -> Schema {
        json!({"k":"list","item":T::wire_type(r)})
    }
}
impl<T: WireType> WireType for [T] {
    fn wire_type(r: &mut Registry) -> Schema {
        json!({"k":"list","item":T::wire_type(r)})
    }
}
impl<T: WireType, const N: usize> WireType for [T; N] {
    fn wire_type(r: &mut Registry) -> Schema {
        json!({"k":"array","max":N,"item":T::wire_type(r)})
    }
}
impl<T: WireType> WireType for Option<T> {
    fn wire_type(r: &mut Registry) -> Schema {
        json!({"k":"option","item":T::wire_type(r)})
    }
}
impl<T: WireType, E: WireType> WireType for Result<T, E> {
    fn wire_type(r: &mut Registry) -> Schema {
        json!({"k":"result","ok":T::wire_type(r),"err":E::wire_type(r)})
    }
}
impl<K: WireType, V: WireType> WireType for BTreeMap<K, V> {
    fn wire_type(r: &mut Registry) -> Schema {
        json!({"k":"list","item":<(K,V)>::wire_type(r)})
    }
}
impl<T: WireType> WireType for BTreeSet<T> {
    fn wire_type(r: &mut Registry) -> Schema {
        Vec::<T>::wire_type(r)
    }
}
macro_rules! tuples { ($($t:ident),+) => { impl<$($t:WireType),+> WireType for ($($t,)+) { fn wire_type(r:&mut Registry)->Schema { json!({"k":"tuple","items":[$($t::wire_type(r)),+]}) } } }; }
tuples!(A);
tuples!(A, B);
tuples!(A, B, C);
tuples!(A, B, C, D);
tuples!(A, B, C, D, E);
tuples!(A, B, C, D, E, F);
tuples!(A, B, C, D, E, F, G);
tuples!(A, B, C, D, E, F, G, H);
tuples!(A, B, C, D, E, F, G, H, I);
tuples!(A, B, C, D, E, F, G, H, I, J);
tuples!(A, B, C, D, E, F, G, H, I, J, K);
tuples!(A, B, C, D, E, F, G, H, I, J, K, L);
tuples!(A, B, C, D, E, F, G, H, I, J, K, L, M);
tuples!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
tuples!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
tuples!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

/// Metadata for types passed through serde_bytes, including its Option wrapper.
/// Kept distinct from ordinary Vec<u8>, whose Serde representation is a sequence.
pub trait WireBytesType {
    fn wire_bytes_type(registry: &mut Registry) -> Schema;
}
/// Used by WireType derive for serde_bytes fields; aliases retain their real shape.
pub fn bytes_schema<T: WireBytesType + ?Sized>(registry: &mut Registry) -> Schema {
    T::wire_bytes_type(registry)
}
macro_rules! byte_leaf { ($($ty:ty),*) => { $(impl WireBytesType for $ty {
    fn wire_bytes_type(_: &mut Registry) -> Schema { json!({"k":"bytes"}) }
})* }; }
byte_leaf!([u8], Vec<u8>, serde_bytes::Bytes, serde_bytes::ByteBuf);
impl<const N: usize> WireBytesType for [u8; N] {
    fn wire_bytes_type(_: &mut Registry) -> Schema {
        json!({"k":"bytes","min":N,"max":N})
    }
}
impl<T: WireBytesType + ?Sized> WireBytesType for &T {
    fn wire_bytes_type(r: &mut Registry) -> Schema {
        T::wire_bytes_type(r)
    }
}
impl<T: WireBytesType + ?Sized> WireBytesType for Box<T> {
    fn wire_bytes_type(r: &mut Registry) -> Schema {
        T::wire_bytes_type(r)
    }
}
impl<T: WireBytesType> WireBytesType for Option<T> {
    fn wire_bytes_type(r: &mut Registry) -> Schema {
        json!({"k":"option","item":T::wire_bytes_type(r)})
    }
}
impl<T: WireBytesType + std::borrow::ToOwned + ?Sized> WireBytesType for std::borrow::Cow<'_, T> {
    fn wire_bytes_type(r: &mut Registry) -> Schema {
        T::wire_bytes_type(r)
    }
}
