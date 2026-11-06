//! Execute the exact SDK macro generator; select actual emitted functions.
use quote::{quote,ToTokens};
use std::{env,fs,path::Path};
#[path = "../../../../cdk-rsx/ver1/crates/cdk-rsx-macros/src/root.rs"]
mod root;
mod wrappers;
fn main() {
    let out=env::args().nth(1).expect("output directory");let out=Path::new(&out);
    fs::create_dir_all(out).unwrap();
    let memory=syn::parse_str::<syn::ItemMod>(include_str!("memory.rs")).unwrap();
    let generated=root::expand(quote!(state=App,error=Error,init=install,restore=reopen,previous=[memory::v1::Memory]),memory.into_token_stream()).unwrap();
    fs::write(out.join("root.rs"),generated.to_string()).unwrap();
    let parsed=syn::parse2::<syn::File>(generated).unwrap();
    let mut selected=String::new();
    for item in parsed.items {
        match &item {
            syn::Item::Fn(f) if f.sig.ident=="__cdk_rsx_admit_digest" => selected.push_str(&item.to_token_stream().to_string()),
            syn::Item::Macro(m) if m.mac.path.segments.last().unwrap().ident=="thread_local" && m.mac.tokens.to_string().contains("__CDK_RSX_ADMITTED") => selected.push_str(&item.to_token_stream().to_string()),
            _=>{},
        }
    }
    fs::write(out.join("admission.rs"),selected).unwrap();
    wrappers::emit(out);
    println!("STARTUP_GENERATED_OK");
}
