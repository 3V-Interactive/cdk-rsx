//! Native build-time interface descriptions. No registry is linked into Wasm.
use candid::{
    CandidType,
    types::{Function, Type, TypeInner, internal::TypeContainer},
};
#[doc(hidden)]
pub use inventory;

#[doc(hidden)]
pub struct Method {
    pub package: &'static str,
    pub name: &'static str,
    pub signature: fn(&mut TypeContainer) -> Function,
}
inventory::collect!(Method);

/// A Candid argument tuple, including the empty tuple.
pub trait Arguments {
    fn types(env: &mut TypeContainer) -> Vec<Type>;
}
impl Arguments for () {
    fn types(_: &mut TypeContainer) -> Vec<Type> {
        Vec::new()
    }
}
macro_rules! arguments {
    ($($name:ident),+) => {
        impl<$($name: CandidType),+> Arguments for ($($name,)+) {
            fn types(env: &mut TypeContainer) -> Vec<Type> { vec![$(env.add::<$name>()),+] }
        }
    };
}
arguments!(A);
arguments!(A, B);
arguments!(A, B, C);
arguments!(A, B, C, D);
arguments!(A, B, C, D, E);
arguments!(A, B, C, D, E, F);
arguments!(A, B, C, D, E, F, G);
arguments!(A, B, C, D, E, F, G, H);
arguments!(A, B, C, D, E, F, G, H, I);
arguments!(A, B, C, D, E, F, G, H, I, J);
arguments!(A, B, C, D, E, F, G, H, I, J, K);
arguments!(A, B, C, D, E, F, G, H, I, J, K, L);
arguments!(A, B, C, D, E, F, G, H, I, J, K, L, M);
arguments!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
arguments!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
arguments!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

/// Generate exactly the methods and constructor of one compiled canister package.
pub fn export<A: Arguments>(package: &str) -> Result<String, String> {
    let mut env = TypeContainer::new();
    let mut methods: Vec<_> = inventory::iter::<Method>
        .into_iter()
        .filter(|m| m.package == package)
        .collect();
    methods.sort_unstable_by_key(|m| m.name);
    for [a, b] in methods.array_windows::<2>() {
        if a.name == b.name {
            return Err(format!("duplicate Candid method: {}", a.name));
        }
    }
    let service = methods
        .into_iter()
        .map(|m| {
            (
                m.name.to_owned(),
                TypeInner::Func((m.signature)(&mut env)).into(),
            )
        })
        .collect();
    let actor = TypeInner::Class(A::types(&mut env), TypeInner::Service(service).into()).into();
    Ok(candid::pretty::candid::compile(&env.env, &Some(actor)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn query(env: &mut TypeContainer) -> Function {
        Function {
            args: vec![env.add::<u64>()],
            rets: vec![env.add::<bool>()],
            modes: vec![candid::types::FuncMode::Query],
        }
    }
    inventory::submit! {Method{package:"interface-a",name:"shared",signature:query}}
    inventory::submit! {Method{package:"interface-b",name:"shared",signature:query}}
    inventory::submit! {Method{package:"interface-duplicate",name:"same",signature:query}}
    inventory::submit! {Method{package:"interface-duplicate",name:"same",signature:query}}
    #[test]
    fn packages_are_isolated_and_duplicates_rejected() {
        for package in ["interface-a", "interface-b"] {
            let did = export::<()>(package).unwrap();
            assert_eq!(did.matches("shared").count(), 1);
            assert!(did.contains("query"));
        }
        assert!(
            export::<()>("interface-duplicate")
                .unwrap_err()
                .contains("duplicate")
        );
    }
    #[test]
    fn constructor_tuples_flatten() {
        assert!(export::<()>("empty").unwrap().contains("() ->"));
        assert!(export::<(u64,)>("empty").unwrap().contains("(nat64) ->"));
        assert!(
            export::<(u64, bool)>("empty")
                .unwrap()
                .contains("(nat64, bool) ->")
        );
    }
}
