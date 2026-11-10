use super::*;
use crate::api::{Action, Error};
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx_rechain::{DispatchError, TransactionRange};
fn principal() -> Principal {
    Principal::from_slice(&[255, 255, 255, 255, 255, 255, 255, 255, 1, 1])
}
#[test]
fn source_rejections_independent_owners_canonical_actions_and_reopen() -> Result<()> {
    let app = Root::new(principal())?;
    let store = app.store().clone();
    let first = app.with(|app| {
        assert_eq!(
            app.commands().add(0u8.into(), 1)?,
            Err(DispatchError::App(Error::ZeroIncrement))
        );
        assert_eq!(
            app.commands().create(String::new(), 1)?,
            Err(DispatchError::App(Error::EmptyName))
        );
        assert_eq!(app.commands().add(5u8.into(), 2)?, Ok(0u8.into()));
        let first = app.commands().create("first".into(), 3)?.unwrap();
        assert_eq!(
            first.id,
            cdk_rsx_dcid::encode_with_id(&principal(), &1u8.into()).unwrap()
        );
        assert_eq!(first.block_id, Nat::from(1u8));
        assert_eq!(app.counter().value()?, Nat::from(5u8));
        assert_eq!(app.commands().add(7u8.into(), 4)?, Ok(2u8.into()));
        let second = app.commands().create("second".into(), 5)?.unwrap();
        assert_eq!(second.block_id, Nat::from(3u8));
        assert_eq!(app.objects().get_object(&first.id)?, Some(first.clone()));
        assert_eq!(
            app.objects()
                .get_object(&Nat::from_le_bytes([vec![0; 25], vec![1]].concat()).unwrap())?,
            None
        );
        let result = app
            .rechain()
            .get_blocks(
                0,
                &[TransactionRange {
                    start: 0,
                    length: 10,
                }],
                &cdk_rsx_rechain::ReadContext {
                    caller: cdk_rsx::Principal::anonymous(),
                    now_ns: 0,
                },
            )?
            .unwrap();
        assert_eq!(result.log_length, 4);
        assert_eq!(result.blocks.len(), 4);
        let decoded: Action = cdk_rsx_rechain::block::decode(
            &result.blocks[1]
                .block
                .clone()
                .into_original()
                .unwrap()
                .payload,
        )
        .unwrap();
        assert!(
            matches!(decoded, Action::Create {id,name} if id == first.id.clone() && name == "first")
        );
        Ok(first)
    })?;
    drop(app);
    let app = Root::reopen(&store)?;
    app.with(|app| {
        assert_eq!(app.counter().value()?, Nat::from(12u8));
        assert_eq!(app.objects().get_object(&first.id)?, Some(first));
        // Motoko Nat does not silently become a u64 counter in the port.
        let huge = Nat::from_le_bytes([vec![0; 20], vec![1]].concat()).unwrap();
        assert_eq!(app.commands().add(huge.clone(), 6)?, Ok(4u8.into()));
        assert_eq!(
            app.counter().value()?,
            Nat::from_le_bytes([vec![12], vec![0; 19], vec![1]].concat()).unwrap()
        );
        Ok(())
    })
}
