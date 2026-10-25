//! Root attachments and startup only; admission derives from the actual Actor.
#[cfg_attr(all(feature = "v2", not(feature = "undeclared-source")),
    cdk_rsx::root(state = App, error = Error, init = install, restore = reopen,
        policies = [ROOT_POLICY], previous = [memory::v1::Memory]))]
#[cfg_attr(any(not(feature = "v2"), feature = "undeclared-source"),
    cdk_rsx::root(state = App, error = Error, init = install, restore = reopen,
        policies = [ROOT_POLICY]))]
pub mod memory;
use crate::scores::{self, Scores};
use cdk_rsx_store::{Access, Actor, Store};
use memory::current as Mem;

#[derive(Debug, PartialEq)]
pub(crate) enum Error {
    Memory(cdk_rsx_store::Error),
    IntentionalAfterSave,
}
impl From<cdk_rsx_store::Error> for Error {
    fn from(error: cdk_rsx_store::Error) -> Self {
        Self::Memory(error)
    }
}
type Result<T> = std::result::Result<T, Error>;
const ROOT_POLICY: [u8; 32] = if cfg!(feature = "bad-policy") {
    [0x72; 32]
} else {
    [0x71; 32]
};

// This alias exercises the generated ActorMemory type proof.
type AppActor = Actor<Mem::Memory>;
#[cdk_rsx::service(actor = actor, error = Error)]
pub(crate) struct App {
    actor: AppActor,
    #[service]
    scores: Scores,
}
impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, Mem::Data::default())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .scores
                .attach(scope, scores::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn open(store: &Store) -> Result<Self> {
        #[cfg(feature = "v2")]
        let actor = {
            use cdk_rsx_store::ModuleMemory;
            if store.root_contract()? == memory::v1::Memory::CONTRACT {
                memory::upgrade(store.open(&memory::v1::KEY)?)?
            } else {
                store.open(&Mem::KEY)?
            }
        };
        #[cfg(not(feature = "v2"))]
        let actor = store.open(&Mem::KEY)?;
        Self::bind(actor)
    }
    fn bind(actor: AppActor) -> Result<Self> {
        let scores = actor.read(|access, root| {
            Ok(Scores::bind(
                root.children(access, &Mem::KEY)?
                    .scores
                    .reference(access)?
                    .ok_or(cdk_rsx_store::Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, scores))
    }
}
impl<A: Access> AppView<'_, A> {
    pub fn generation(&self) -> Result<u64> {
        #[cfg(feature = "v2")]
        {
            Ok(self
                .service
                .actor
                .root()
                .read(self.access(), &Mem::KEY)?
                .revision)
        }
        #[cfg(not(feature = "v2"))]
        {
            Ok(1)
        }
    }
}
fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    save(App::install(&store)?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: generated admission checked the exact target/source catalog.
        let store = unsafe { Store::reopen() }?;
        save(App::open(&store)?);
        #[cfg(feature = "trap-after-save")]
        {
            with(|app| Ok(app.scores().put(999, 999)?));
            Err(Error::IntentionalAfterSave)
        }
        #[cfg(not(feature = "trap-after-save"))]
        {
            Ok(())
        }
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(cdk_rsx_store::Error::NotInstalled.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_catalog_uses_actor_alias_builtin_policy_and_explicit_sources() {
        let target = const { cdk_rsx_store::catalog::<Mem::Memory>() };
        assert_eq!(
            __cdk_rsx_catalog_digest(),
            target.digest(&[
                cdk_rsx_collections::COLLECTIONS_POLICY,
                cdk_rsx::wire::WIRE_POLICY,
                ROOT_POLICY
            ])
        );
        assert!(__cdk_rsx_admit_digest(1, __cdk_rsx_catalog_digest()));
        assert!(!__cdk_rsx_admit_digest(1, [0; 32]));
        assert!(!__cdk_rsx_admit_digest(7, __cdk_rsx_catalog_digest()));
        #[cfg(feature = "v2")]
        {
            let source = const { cdk_rsx_store::catalog::<memory::v1::Memory>() }.digest(&[
                cdk_rsx_collections::COLLECTIONS_POLICY,
                cdk_rsx::wire::WIRE_POLICY,
                ROOT_POLICY,
            ]);
            assert_eq!(
                __cdk_rsx_admit_digest(1, source),
                !cfg!(feature = "undeclared-source")
            );
        }
    }
    #[test]
    fn startup_requires_admission_and_successful_callback_must_install_app() {
        assert!(std::panic::catch_unwind(|| __cdk_rsx_initialize_root(())).is_err());
        assert!(cdk_rsx::transient::RootKey::is_empty(&APP));
        assert!(__cdk_rsx_admit_digest(0, [0; 32]));
        assert!(std::panic::catch_unwind(__cdk_rsx_publish_root).is_err());
        __cdk_rsx_initialize_root(()).unwrap();
        assert_eq!(
            read(|app| app.generation()),
            if cfg!(feature = "v2") { 2 } else { 1 }
        );
        __cdk_rsx_clear_app();
    }
    #[cfg(feature = "v2")]
    #[test]
    fn owner_conversion_preserves_the_existing_child() {
        let store = Store::default();
        let source = store
            .install(&memory::v1::KEY, |scope| {
                let root = scope.create(&memory::v1::KEY, ())?;
                root.reference()
                    .children(scope, &memory::v1::KEY)?
                    .scores
                    .attach(scope, scores::memory::new(scope)?)?;
                Ok(root)
            })
            .unwrap();
        let before = source
            .with(|scope, root| {
                let child = root
                    .children(scope, &memory::v1::KEY)?
                    .scores
                    .reference(scope)?
                    .unwrap();
                Scores::bind(child).view(scope).put(7, 91)?;
                Ok(child.identity())
            })
            .unwrap();
        let app = App::open(&store).unwrap();
        app.read(|view| {
            let after = app
                .actor
                .root()
                .children(view.access(), &Mem::KEY)?
                .scores
                .reference(view.access())?
                .unwrap();
            assert_eq!(after.identity(), before);
            assert_eq!(view.scores().get(7)?, Some(91));
            assert_eq!(view.generation()?, 2);
            Ok(())
        })
        .unwrap();
    }
}
