fn main() -> Result<(), Box<dyn std::error::Error>> {
    use cdk_rsx_takt_generator::{RustBindings, build};
    build(
        "src/workflows/send/send.takt.json",
        include_str!("src/workflows/send/send.takt.json"),
        &RustBindings {
            modules: [
                ("M".into(), "crate::workflows::send::memory".into()),
                ("R".into(), "crate::workflows::send::rules".into()),
                ("O".into(), "crate::workflows::send::operations".into()),
            ]
            .into(),
            ..Default::default()
        },
    )?;
    Ok(())
}
