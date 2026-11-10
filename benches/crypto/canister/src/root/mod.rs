//! Declarative typed-root composition. Fixtures are intentionally transient.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::driver::{self, Bench};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    bench: Bench,
}
impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .bench
                .attach(scope, driver::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let bench = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .bench
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Ok(Bench::bind(reference, Default::default()))
        })?;
        Ok(Self::new(actor, bench))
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
        // SAFETY: generated admission has accepted this exact catalog first.
        let store = unsafe { Store::reopen() }?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}

#[cfg(test)]
mod tests {
    fn hex(value: &str) -> Vec<u8> {
        value
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }
    #[test]
    fn live_ingress_binds_one_key_and_rejects_untrusted_hints() {
        super::install(()).unwrap();
        let line = include_str!("../../../../../cdk-rsx/ver1/crates/crypto/secp256k1/tests/vectors/independent-ecdsa.csv")
            .lines()
            .nth(1)
            .unwrap();
        let fields: Vec<_> = line.split(',').collect();
        let key = hex(fields[1]);
        let digest: [u8; 32] = hex(fields[2]).try_into().unwrap();
        let signature = hex(fields[3]);
        let hint = cdk_rsx_crypto_secp256k1::Signature::from_bytes(&signature)
            .unwrap()
            .inverse_hint()
            .to_bytes();
        let prepared = super::with(|app| app.bench().live_prepare_ecdsa(&key));
        assert!(prepared.ok, "{}", prepared.error);
        assert!(
            !super::with(|app| app.bench().live_prepare_ecdsa(&key)).ok,
            "bounded cache cannot silently replace a prepared key"
        );
        let ordinary = super::with(|app| {
            app.bench()
                .live_verify_ecdsa(prepared.key_id, &digest, &signature, None)
        });
        assert!(ordinary.ok && ordinary.verified);
        let hinted = super::with(|app| {
            app.bench()
                .live_verify_ecdsa(prepared.key_id, &digest, &signature, Some(&hint))
        });
        assert!(hinted.ok && hinted.verified);
        let wrong = super::with(|app| {
            app.bench()
                .live_verify_ecdsa(prepared.key_id, &digest, &signature, Some(&[1; 32]))
        });
        assert!(!wrong.ok && !wrong.verified);
        let mut changed = digest;
        changed[0] ^= 1;
        let false_equation = super::with(|app| {
            app.bench()
                .live_verify_ecdsa(prepared.key_id, &changed, &signature, Some(&hint))
        });
        assert!(false_equation.ok && !false_equation.verified);
        assert_eq!(
            super::read(|app| app.bench().footprint()).active_live_keys,
            1
        );
        super::with(|app| app.bench().clear());
        assert_eq!(
            super::read(|app| app.bench().footprint()).active_live_keys,
            0
        );
        assert!(
            !super::with(|app| app.bench().live_verify_ecdsa(
                prepared.key_id,
                &digest,
                &signature,
                None
            ))
            .ok
        );
        let plan = super::with(|app| app.bench().live_prepare_ecdsa_keys(&[hex(fields[1])]));
        assert!(plan.ok, "{}", plan.error);
        let records = || {
            (0..100)
                .map(|_| crate::api::LiveItem {
                    key_index: 0,
                    digest,
                    signature: hex(fields[3]),
                    hint: Some(hint),
                })
                .collect::<Vec<_>>()
        };
        let all = super::with(|app| {
            app.bench()
                .live_verify_ecdsa_bulk(plan.key_id, &records(), false)
        });
        assert!(all.ok);
        assert_eq!(all.logical_operations, 100);
        assert!(all.verified.iter().all(|answer| *answer));
        let mut mixed = records();
        mixed[50].hint = Some([1; 32]);
        let checked = super::with(|app| {
            app.bench()
                .live_verify_ecdsa_bulk(plan.key_id, &mixed, false)
        });
        assert_eq!(checked.item_errors[50], 1);
        assert_eq!(
            checked.verified.iter().filter(|answer| **answer).count(),
            99
        );
        let control = super::with(|app| {
            app.bench()
                .live_verify_ecdsa_bulk(plan.key_id, &records(), true)
        });
        assert!(control.ok && control.control);
        assert_eq!(control.logical_operations, 100);
        assert_eq!(control.verified.len(), 100);
        assert!(
            !super::with(|app| app.bench().live_verify_ecdsa_bulk(
                plan.key_id + 1,
                &records(),
                false
            ))
            .ok
        );
        super::with(|app| app.bench().clear());
    }
}
