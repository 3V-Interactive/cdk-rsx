//! Generate the real root lifecycle and select its actual commit boundary.
use quote::{quote, ToTokens};
use std::{env, fs, path::Path};
#[path = "../../../../cdk-rsx/ver1/crates/cdk-rsx-macros/src/root.rs"]
mod root;
fn main() {
    let output = env::args().nth(1).unwrap();
    let output = Path::new(&output);
    fs::create_dir(output).unwrap();
    let module = syn::parse_quote! { pub mod memory { pub mod current {} } };
    let emitted = root::expand(quote!(state=App,error=Error,init=install,restore=reopen), module).unwrap();
    fs::write(output.join("root.rs"), emitted.to_string()).unwrap();
    let parsed = syn::parse2::<syn::File>(emitted).unwrap();
    let mut selected = String::new();
    let mut names = Vec::new();
    for item in parsed.items {
        if let syn::Item::Fn(function) = &item {
            let name = function.sig.ident.to_string();
            if ["__cdk_rsx_initialize_root", "__cdk_rsx_restore_root", "__cdk_rsx_publish_root"].contains(&name.as_str()) {
                names.push(name);
                selected.push_str(&item.to_token_stream().to_string());
                selected.push('\n');
            }
        }
    }
    assert_eq!(names, ["__cdk_rsx_publish_root", "__cdk_rsx_initialize_root", "__cdk_rsx_restore_root"]);
    // Select the Wasm-only publication leaf on the native verifier. Exactly one
    // target conditional is removed; no executable expression is rewritten.
    let cfg = "# [cfg (target_family = \"wasm\")]";
    assert_eq!(selected.matches(cfg).count(), 1);
    fs::write(output.join("lifecycle.rs"), selected.replace(cfg, "")).unwrap();
    println!("MIGRATION_GENERATED_OK");
}
