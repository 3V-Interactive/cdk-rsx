fn main() -> anyhow::Result<()> {
    cdk_rsx_wasm::command(&std::env::args().skip(1).collect::<Vec<_>>())
}
