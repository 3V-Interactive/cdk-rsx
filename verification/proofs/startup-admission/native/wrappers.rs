//! Actual transform output, exercised with controlled operational callees.
use cdk_rsx_platform::profile::{self,MemoryProfile};
use std::{fs,path::Path,convert::Infallible};
use wasm_encoder::{self as enc,reencode::Reencode};
use wasmparser::{Parser,Payload,Operator};

struct Mutation { current:usize, target:usize, kind:&'static str, changed:usize }
impl Reencode for Mutation {
    type Error=Infallible;
    fn parse_function_body(&mut self,code:&mut enc::CodeSection,body:wasmparser::FunctionBody<'_>)->Result<(),enc::reencode::Error<Self::Error>> {
        let selected=self.current==self.target;self.current+=1;
        if !selected { return enc::reencode::utils::parse_function_body(self,code,body) }
        let mut function=self.new_function_with_parsed_locals(&body)?;
        let mut ops=body.get_operators_reader()?.into_iter().collect::<Result<Vec<_>,_>>()?;
        if self.kind=="guard" {
            for op in &mut ops { if matches!(op,Operator::I32Ne) { *op=Operator::I32Eq;self.changed+=1; } }
        } else {
            let calls=ops.iter().enumerate().filter_map(|(i,op)|match op {Operator::Call{function_index}=>Some((i,*function_index)),_=>None}).collect::<Vec<_>>();
            assert_eq!(calls.len(),3,"wrapper reset/admission/original call inventory");
            let (last,original)=calls[2];ops.remove(last);ops.insert(calls[0].0+1,Operator::Call{function_index:original});self.changed+=1;
        }
        for op in ops { function.instruction(&self.instruction(op)?); }
        code.function(&function);Ok(())
    }
}

pub fn emit(out:&Path) {
    let mut metadata=vec![];
    for width in [32,64] {
        let p=if width==32 {MemoryProfile::Wasm32}else{MemoryProfile::Wasm64};
        let pages=profile::INITIAL_MEMORY/profile::WASM_PAGE;
        let maximum=p.address_limit()/profile::WASM_PAGE as u64;
        let mem=if width==32 {"memory (export \"memory\")"}else{"memory (export \"memory\") i64"};
        let data=profile::STATIC_DATA_BASE;
        let trace=profile::CONTROL_BASE+profile::WASM_PAGE;
        let wat=format!(r#"(module
          ({mem} {pages} {maximum})
          (global (export "__stack_pointer") (mut i{width}) (i{width}.const {stack}))
          (global (export "__heap_base") i{width} (i{width}.const {end}))
          (global (export "__data_end") i{width} (i{width}.const {end}))
          (func $event (param i32)
            i{width}.const {trace} i{width}.const {trace} i32.load i32.const 10 i32.mul local.get 0 i32.add i32.store)
          (func (export "canister_init") i32.const 2 call $event call $publish)
          (func (export "canister_pre_upgrade"))
          (func (export "canister_post_upgrade")
            i32.const 3 call $event
            i{width}.const {fail} i32.load if unreachable end call $publish)
          (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32)
            i{width}.const {mode} local.get 0 i32.store
            i32.const 1 call $event
            i{width}.const {data} i32.load i32.const 1953719668 i32.ne if unreachable end
            i{width}.const {bss} i64.load i64.const 0 i64.ne if unreachable end
            i{width}.const {stack} i64.load i64.const 0 i64.ne if unreachable end
            i{width}.const {accept} i32.load)
          (func $publish
            i32.const 4 call $event i{width}.const {publication} i64.const 1234 i64.store)
          (data (i{width}.const {data}) "test"))"#,
            stack=profile::STACK_SIZE,end=data+16,fail=trace+8,mode=trace+12,bss=data+8,accept=trace+4,publication=trace+16);
        let raw=wat::parse_str(&wat).unwrap();
        let (emitted,manifest)=cdk_rsx_wasm::transform(&raw,None).unwrap();
        let prefix=format!("wrapper{width}");
        fs::write(out.join(format!("{prefix}.raw.wasm")),&raw).unwrap();
        fs::write(out.join(format!("{prefix}.wasm")),&emitted).unwrap();
        let target=Parser::new(0).parse_all(&emitted).find_map(|p|match p.unwrap() {
            Payload::ExportSection(exports)=>exports.into_iter().map(Result::unwrap).find(|e|e.name=="canister_post_upgrade").map(|e|e.index as usize),_=>None }).unwrap();
        for kind in ["guard","reorder"] {
            let mut mutation=Mutation{current:0,target,kind,changed:0};let mut module=enc::Module::new();
            mutation.parse_core_module(&mut module,Parser::new(0),&emitted).unwrap();assert_eq!(mutation.changed,1);
            let bytes=module.finish();wasmparser::Validator::new_with_features(cdk_rsx_wasm::features()).validate_all(&bytes).unwrap();
            fs::write(out.join(format!("{prefix}-{kind}.wasm")),bytes).unwrap();
        }
        let mut words=p.anchor_words().into_iter().map(|(o,v)|(profile::BOOTSTRAP_BASE+o,v.to_string())).collect::<Vec<_>>();
        words.extend(p.provider_words().into_iter().map(|(o,v)|(profile::PROVIDER_HEADER+o,v.to_string())));
        let committed=pages-profile::CONTROL_BASE/profile::WASM_PAGE;
        words.extend([
            (profile::BOOTSTRAP_BASE+16,profile::STORE_ROOT_BYTES as u64),
            (profile::BOOTSTRAP_BASE+24,!(profile::STORE_ROOT_BYTES as u64)),
            (profile::PROVIDER_HEADER,committed as u64),(profile::PROVIDER_HEADER+8,!(committed as u64)),
            (profile::PROVIDER_HEADER+16,1),(profile::PROVIDER_HEADER+24,!1),
            (profile::CONTROL_BASE+512,profile::BOOTSTRAP_PAGE as u64),(profile::CONTROL_BASE+520,1),
        ].map(|(a,v)|(a,v.to_string())));
        metadata.push(serde_json::json!({"width":width,"prefix":prefix,"manifest":manifest,"words":words,
            "trace":trace,"static":data,"stack":profile::STACK_SIZE,
            "marker":profile::BOOTSTRAP_BASE+profile::ROOT_CLEAN_MARKER_OFFSET,"magic":profile::ROOT_CLEAN_MARKER_MAGIC.to_string(),
            "format":profile::BOOTSTRAP_BASE+56}));
    }
    fs::write(out.join("wrappers.json"),serde_json::to_vec_pretty(&metadata).unwrap()).unwrap();
}
