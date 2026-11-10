//! Opt-in artifact instrumentation. The application owns the reservation; this
//! tool does not move memory, change allocator bounds, or instrument itself.
mod host;
mod rewrite;
mod runtime;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    convert::Infallible,
};
use wasm_encoder::{
    self as enc, Encode, Instruction as I, Section,
    reencode::{Reencode, RoundtripReencoder},
};
use wasmparser::{
    BinaryReader, DataKind, ElementItems, ElementKind, ExternalKind, FuncType, FunctionBody, Name,
    NameSectionReader, Operator as O, Parser, Payload, TypeRef, ValType, Validator,
};

pub const RESERVATION: &str = "cdk-rsx:page-reservation";
pub const TRANSFORMED: &str = "cdk-rsx:page-profile";
const BASE: &str = "__cdk_rsx_page_profile_scratch_base";
const LEN: &str = "__cdk_rsx_page_profile_scratch_len";
const ENTER: &str = "__cdk_rsx_page_profile_enter";
const EXIT: &str = "__cdk_rsx_page_profile_exit";

/// Reject a marker-enabled artifact that was never instrumented. This is a
/// packaging check, not a cryptographic attestation of a developer's Wasm.
pub fn check_final(raw: &[u8]) -> Result<()> {
    let mut parts = false;
    let mut transformed = None;
    let mut reservation = false;
    let mut memory32 = false;
    let mut exports = BTreeSet::new();
    for payload in Parser::new(0).parse_all(raw) {
        match payload? {
            Payload::MemorySection(reader) => {
                for memory in reader {
                    memory32 |= !memory?.memory64;
                }
            }
            Payload::CustomSection(s) if s.name() == TRANSFORMED => {
                ensure!(transformed.is_none(), "duplicate page-profile metadata");
                transformed = Some(
                    serde_json::from_slice::<Value>(s.data())
                        .context("malformed page-profile metadata")?,
                );
            }
            Payload::CustomSection(s) if s.name() == RESERVATION => {
                ensure!(
                    !reservation && s.data() == b"v1\t2162688\n",
                    "invalid/duplicate page-profile reservation"
                );
                reservation = true;
                parts = true;
            }
            Payload::CustomSection(s) if s.name() == "cdk-rsx:page-scopes" => parts = true,
            Payload::ExportSection(section) => {
                for export in section {
                    let e = export?;
                    if e.name.starts_with("__cdk_rsx_page_profile_") || e.name == runtime::QUERY {
                        parts = true;
                        ensure!(
                            e.kind == ExternalKind::Func,
                            "page-profile export is not a function"
                        );
                        exports.insert(e.name.to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    ensure!(
        !(memory32 && (parts || transformed.is_some())),
        "SDK page-profile instrumentation requires memory64"
    );
    let Some(marker) = transformed else {
        ensure!(
            !parts,
            "page-profile markers require explicit profile-pages instrumentation"
        );
        return Ok(());
    };
    ensure!(
        reservation
            && marker["version"] == 1
            && marker["query"] == runtime::QUERY
            && marker["successful_replicated_only"] == true
            && marker["init_queries_traps_excluded"] == true,
        "incomplete page-profile artifact metadata"
    );
    let region = marker["reservation"]
        .as_array()
        .context("missing profile reservation")?;
    ensure!(
        region.len() == 2
            && region[0].as_u64().is_some_and(|base| base % 65536 == 0)
            && region[1] == 2162688u64,
        "invalid profile reservation geometry"
    );
    for name in [BASE, LEN, ENTER, EXIT, runtime::QUERY] {
        ensure!(exports.contains(name), "missing page-profile export {name}");
    }
    ensure!(
        crate::raw_methods(raw)?
            .get("__cdk_rsx_page_profile")
            .map(String::as_str)
            == Some("query"),
        "missing raw page-profile query declaration"
    );
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn section_payload(s: &impl Section) -> Result<Vec<u8>> {
    let mut b = Vec::new();
    s.encode(&mut b);
    let mut r = BinaryReader::new(&b, 0);
    let n = r.read_var_u32()? as usize;
    let p = &b[r.original_position() as usize..];
    ensure!(n == p.len(), "section length");
    Ok(p.to_vec())
}
fn vector(b: &[u8]) -> Result<(u32, &[u8])> {
    let mut r = BinaryReader::new(b, 0);
    let n = r.read_var_u32()?;
    Ok((n, &b[r.original_position() as usize..]))
}
fn append(old: Option<&[u8]>, new: &impl Section) -> Result<Vec<u8>> {
    let b = section_payload(new)?;
    let (n, t) = vector(&b)?;
    let (o, p) = old.map(vector).transpose()?.unwrap_or((0, &[]));
    let mut b = Vec::new();
    o.checked_add(n)
        .context("section count overflow")?
        .encode(&mut b);
    b.extend_from_slice(p);
    b.extend_from_slice(t);
    Ok(b)
}
fn vt(t: ValType) -> Result<&'static str> {
    Ok(match t {
        ValType::I32 => "i32",
        ValType::I64 => "i64",
        ValType::F32 => "f32",
        ValType::F64 => "f64",
        ValType::V128 => "v128",
        _ => bail!("reference parameters unsupported for diagnostic helper assembly"),
    })
}
fn sig(ty: &FuncType, named: bool) -> Result<String> {
    let mut s = String::new();
    for (i, &t) in ty.params().iter().enumerate() {
        s += &if named {
            format!(" (param $a{i} {})", vt(t)?)
        } else {
            format!(" (param {})", vt(t)?)
        };
    }
    for &t in ty.results() {
        s += &format!(" (result {})", vt(t)?);
    }
    Ok(s)
}
#[derive(Clone)]
struct Entry {
    label: String,
}
#[derive(Clone)]
struct Wrapper {
    original: u32,
    ty: u32,
    entry: Option<usize>,
    callback: bool,
}
struct Redirect<'a> {
    map: &'a BTreeMap<u32, u32>,
}
impl Reencode for Redirect<'_> {
    type Error = Infallible;
    fn function_index(
        &mut self,
        x: u32,
    ) -> std::result::Result<u32, enc::reencode::Error<Infallible>> {
        Ok(*self.map.get(&x).unwrap_or(&x))
    }
}
struct TypeShift(u32);
impl Reencode for TypeShift {
    type Error = Infallible;
    fn type_index(&mut self, x: u32) -> std::result::Result<u32, enc::reencode::Error<Infallible>> {
        Ok(x + self.0)
    }
}

pub fn instrument(raw: &[u8]) -> Result<(Vec<u8>, Value)> {
    Validator::new_with_features(crate::features())
        .validate_all(raw)
        .context("input exceeds supported IC Wasm features")?;
    let mut sections = Vec::new();
    let mut types = Vec::new();
    let mut imports = Vec::new();
    let mut funcs = Vec::new();
    let mut exports = Vec::new();
    let mut bodies = Vec::new();
    let mut names = BTreeMap::new();
    let mut globals = 0;
    let mut memory = None;
    let mut elements = None;
    let mut start = None;
    let mut reservation = false;
    let mut scopes = None;
    let mut active_data = Vec::new();
    for p in Parser::new(0).parse_all(raw) {
        let p = p?;
        if let Some(s) = p.as_section() {
            sections.push(s);
        }
        match p {
            Payload::TypeSection(r) => types.extend(
                r.into_iter_err_on_gc_types()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::ImportSection(r) => {
                for i in r.into_imports() {
                    let i = i?;
                    ensure!(i.module == "ic0", "only explicit ic0 imports supported");
                    let TypeRef::Func(t) = i.ty else {
                        bail!("only function imports supported")
                    };
                    host::effects(i.name)?;
                    // This diagnostic rewriter accepts only memory64 below;
                    // validate against that explicit ABI, never the host target.
                    crate::check_import(
                        i.name,
                        &types[t as usize],
                        cdk_rsx_platform::profile::MemoryProfile::Wasm64,
                    )?;
                    imports.push((i.name.to_string(), t));
                }
            }
            Payload::FunctionSection(r) => {
                funcs.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?)
            }
            Payload::GlobalSection(r) => {
                globals = r.count();
                for g in r {
                    let g = g?;
                    let mut o = g.init_expr.get_operators_reader();
                    while !o.eof() {
                        if let O::RefFunc { function_index } = o.read()? {
                            ensure!(
                                function_index >= imports.len() as u32,
                                "imported ref.func global bypasses host instrumentation"
                            );
                        }
                    }
                }
            }
            Payload::MemorySection(r) => {
                ensure!(r.count() == 1, "one defined memory required");
                let m = r.into_iter().next().unwrap()?;
                ensure!(
                    m.memory64 && !m.shared && m.page_size_log2.is_none(),
                    "ordinary nonshared wasm64 memory required"
                );
                memory = Some(m);
            }
            Payload::ExportSection(r) => {
                exports.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?)
            }
            Payload::TableSection(r) => {
                ensure!(r.count() <= 1, "one immutable callback table supported");
                for t in r {
                    let t = t?;
                    ensure!(
                        matches!(t.init, wasmparser::TableInit::RefNull),
                        "table default function initializer is not qualified for callback roots"
                    );
                }
            }
            Payload::ElementSection(r) => elements = Some(r),
            Payload::StartSection { func, .. } => start = Some(func),
            Payload::CodeSectionEntry(b) => bodies.push(b.range()),
            Payload::DataSection(r) => {
                for d in r {
                    let d = d?;
                    if let DataKind::Active {
                        memory_index,
                        offset_expr,
                    } = d.kind
                    {
                        ensure!(memory_index == 0, "multiple memories");
                        let mut r = offset_expr.get_operators_reader();
                        let O::I64Const { value } = r.read()? else {
                            bail!("constant memory64 data offset required")
                        };
                        ensure!(
                            matches!(r.read()?, O::End) && r.eof(),
                            "data offset expression"
                        );
                        active_data.push((value as u64, d.data.len() as u64));
                    }
                }
            }
            Payload::CustomSection(s) if s.name() == RESERVATION => {
                ensure!(
                    !reservation && s.data() == b"v1\t2162688\n",
                    "invalid/duplicate reservation metadata"
                );
                reservation = true;
            }
            Payload::CustomSection(s) if s.name() == TRANSFORMED => {
                bail!("already page-instrumented")
            }
            Payload::CustomSection(s) if s.name() == "cdk-rsx:page-scopes" => {
                ensure!(scopes.is_none(), "duplicate scope metadata");
                scopes = Some(String::from_utf8(s.data().to_vec()).context("scope metadata UTF8")?);
            }
            Payload::CustomSection(s) if s.name() == "name" => {
                for n in NameSectionReader::new(BinaryReader::new(s.data(), s.data_offset())) {
                    if let Name::Function(r) = n? {
                        for n in r {
                            let n = n?;
                            names.insert(n.index, n.name.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    ensure!(
        reservation,
        "missing explicit allocator-owned diagnostic reservation"
    );
    let memory = memory.context("missing memory")?;
    let heap_regions = memory
        .maximum
        .context("explicit IC heap maximum required")?;
    ensure!(
        memory.initial <= heap_regions && heap_regions <= 98304,
        "heap must stay within6GiB IC profile"
    );
    let original_functions = imports.len() + funcs.len();
    let all_types: Vec<_> = imports
        .iter()
        .map(|x| x.1)
        .chain(funcs.iter().copied())
        .collect();
    let type_of =
        |f: u32| -> Result<u32> { all_types.get(f as usize).copied().context("function index") };
    let accessor = |name: &str| -> Result<u64> {
        let e = exports
            .iter()
            .find(|x| x.name == name && x.kind == ExternalKind::Func)
            .with_context(|| format!("missing {name}"))?;
        let t = &types[type_of(e.index)? as usize];
        ensure!(
            t.params().is_empty() && t.results() == [ValType::I64],
            "constant accessor signature"
        );
        let i = e.index as usize;
        ensure!(i >= imports.len(), "defined accessor");
        let r = &bodies[i - imports.len()];
        let b = FunctionBody::new(BinaryReader::new(
            &raw[r.start as usize..r.end as usize],
            r.start,
        ));
        ensure!(
            b.get_locals_reader()?.get_count() == 0,
            "constant accessor locals"
        );
        let mut o = b.get_operators_reader()?;
        let O::I64Const { value } = o.read()? else {
            bail!("{name} must return a literal constant")
        };
        ensure!(
            matches!(o.read()?, O::End) && o.eof(),
            "constant accessor body"
        );
        Ok(value as u64)
    };
    let base = accessor(BASE)?;
    let len = accessor(LEN)?;
    let end = base.checked_add(len).context("reservation overflow")?;
    ensure!(
        end <= memory
            .initial
            .checked_mul(65536)
            .context("initial memory overflow")?,
        "reservation outside initial memory"
    );
    for (a, n) in active_data {
        let e = a.checked_add(n).context("data overflow")?;
        ensure!(
            n == 0 || e <= base || a >= end,
            "active data overlaps profiler scratch"
        );
    }
    ensure!(
        !exports.iter().any(|x| x.name == runtime::QUERY),
        "snapshot export collision"
    );
    let mut entries = Vec::<Entry>::new();
    let mut wrappers = Vec::<Wrapper>::new();
    let mut export_wrappers = BTreeMap::new();
    for e in &exports {
        if e.name.starts_with("canister_") {
            ensure!(
                e.kind == ExternalKind::Func,
                "canister entry is not function"
            );
            let ty = type_of(e.index)?;
            ensure!(
                types[ty as usize].params().is_empty() && types[ty as usize].results().is_empty(),
                "canister entry signature"
            );
            let counted = e.name.starts_with("canister_update ")
                || [
                    "canister_global_timer",
                    "canister_heartbeat",
                    "canister_on_low_wasm_memory",
                ]
                .contains(&e.name);
            let excluded = e.name.starts_with("canister_query ")
                || e.name.starts_with("canister_composite_query ")
                || [
                    "canister_init",
                    "canister_pre_upgrade",
                    "canister_post_upgrade",
                    "canister_inspect_message",
                ]
                .contains(&e.name);
            ensure!(counted || excluded, "unknown execution export {}", e.name);
            let entry = if counted {
                let i = entries.len();
                entries.push(Entry {
                    label: e.name.into(),
                });
                Some(i)
            } else {
                None
            };
            export_wrappers.insert(e.name.to_string(), wrappers.len());
            wrappers.push(Wrapper {
                original: e.index,
                ty,
                entry,
                callback: false,
            });
        }
    }
    let mut callback_targets = BTreeSet::new();
    if let Some(elements) = &elements {
        for e in elements.clone() {
            let e = e?;
            ensure!(
                matches!(e.kind, ElementKind::Active { .. }),
                "only immutable active table targets supported"
            );
            match e.items {
                ElementItems::Functions(r) => {
                    for f in r {
                        let f = f?;
                        ensure!(
                            f >= imports.len() as u32,
                            "imported function table target bypasses host instrumentation"
                        );
                        let t = &types[type_of(f)? as usize];
                        if t.params() == [ValType::I64] && t.results().is_empty() {
                            callback_targets.insert(f);
                        }
                    }
                }
                ElementItems::Expressions(_, r) => {
                    for e in r {
                        let mut o = e?.get_operators_reader();
                        match o.read()? {
                            O::RefFunc { function_index: f } => {
                                ensure!(
                                    f >= imports.len() as u32,
                                    "imported ref.func target bypasses host instrumentation"
                                );
                                let t = &types[type_of(f)? as usize];
                                if t.params() == [ValType::I64] && t.results().is_empty() {
                                    callback_targets.insert(f);
                                }
                            }
                            O::RefNull { .. } => {}
                            _ => bail!("unsupported callback table initializer"),
                        }
                    }
                }
            }
        }
    }
    let mut callback_wrappers = BTreeMap::new();
    let mut callback_categories = BTreeMap::new();
    for f in callback_targets {
        let name = names.get(&f).map(String::as_str).unwrap_or("");
        let label = if name.contains("global_timer20timer_scope_callback") {
            "timer_scope_reply_or_reject"
        } else if name.contains("global_timer19timer_scope_cleanup") {
            "timer_scope_cleanup"
        } else if name.contains("4call8callback") {
            "cdk_reply_or_reject"
        } else if name.contains("4call7cleanup") {
            "cdk_cleanup"
        } else {
            "callback.other"
        };
        let id = *callback_categories.entry(label).or_insert_with(|| {
            let id = entries.len();
            entries.push(Entry {
                label: label.into(),
            });
            id
        });
        callback_wrappers.insert(f, wrappers.len());
        wrappers.push(Wrapper {
            original: f,
            ty: type_of(f)?,
            entry: Some(id),
            callback: true,
        });
    }
    let start_wrapper = start.map(|f| {
        let i = wrappers.len();
        wrappers.push(Wrapper {
            original: f,
            ty: type_of(f).unwrap(),
            entry: None,
            callback: false,
        });
        i
    });
    let mut scope_names = BTreeMap::<u32, String>::new();
    if let Some(text) = &scopes {
        for line in text.lines() {
            let (id, name) = line
                .split_once('\t')
                .context("scope record requires ID\tname")?;
            let id: u32 = id.parse().context("scope ID")?;
            ensure!(
                (1..64).contains(&id) && !name.is_empty() && !name.contains('\t'),
                "scope ID/name invalid"
            );
            if let Some(old) = scope_names.insert(id, name.into()) {
                ensure!(old == name, "conflicting names for scope{id}");
            }
        }
    }
    let known_labels = scope_names
        .keys()
        .fold(0u64, |bits, id| bits | (1u64 << id));
    for (name, params, results) in [
        (ENTER, &[ValType::I32][..], &[ValType::I32][..]),
        (EXIT, &[ValType::I32][..], &[][..]),
    ] {
        let e = exports
            .iter()
            .find(|e| e.name == name)
            .with_context(|| format!("missing scope marker{name}"))?;
        ensure!(
            e.kind == ExternalKind::Func && e.index >= imports.len() as u32,
            "defined function marker required"
        );
        let t = &types[type_of(e.index)? as usize];
        ensure!(
            t.params() == params && t.results() == results,
            "scope marker signature{name}"
        );
    }
    let layout = runtime::Layout::new(base, len, entries.len() as u64, heap_regions)?;
    let mut helper = String::from("(module\n");
    for (f, &t) in all_types.iter().enumerate() {
        helper += &format!(
            "(import \"original\" \"f{f}\" (func $f{f}{}))\n",
            sig(&types[t as usize], false)?
        );
    }
    helper += &format!("(memory i64 {})\n", memory.initial);
    for _ in 0..globals {
        helper += "(global (mut i64) (i64.const 0))\n";
    }
    let import_id = |name: &str| -> Result<usize> {
        imports
            .iter()
            .position(|x| x.0 == name)
            .with_context(|| format!("snapshot needs ic0.{name}"))
    };
    let runtime = layout
        .emit(known_labels)
        .replace(
            "$reply_append",
            &format!("$f{}", import_id("msg_reply_data_append")?),
        )
        .replace("$reply)", &format!("$f{})", import_id("msg_reply")?));
    helper += &runtime;
    for (i, w) in wrappers.iter().enumerate() {
        let t = &types[w.ty as usize];
        ensure!(t.results().is_empty(), "wrapper result unsupported");
        helper += &format!(
            "(func $wrap{i} (export \"__pp_wrap{i}\"){} (local $root i32)\n",
            sig(t, true)?
        );
        if w.callback {
            helper += "(local.set $root (i32.eqz (global.get $active)))\n";
            helper += &format!(
                "(if (local.get $root) (then (call $begin (i32.const {}))))\n",
                w.entry.unwrap()
            );
        } else if let Some(id) = w.entry {
            helper += &format!("(call $begin (i32.const {id}))\n");
        } else {
            helper += "(global.set $active (i32.const 2))\n";
        }
        helper += &format!("(call $f{}", w.original);
        for p in 0..t.params().len() {
            helper += &format!(" (local.get $a{p})");
        }
        helper += ")\n";
        if w.callback {
            helper += "(if (local.get $root) (then (call $finish)))\n";
        } else if w.entry.is_some() {
            helper += "(call $finish)\n";
        } else {
            helper += "(global.set $active (i32.const 0))\n";
        }
        if export_wrappers.get("canister_post_upgrade") == Some(&i) {
            helper += "(call $invalid (i64.const 128))\n";
        }
        helper += ")\n";
    }
    let mut wrapped_hosts = Vec::new();
    for (i, (name, t)) in imports.iter().enumerate() {
        let effects = host::effects(name)?;
        if effects.is_empty() {
            continue;
        }
        let t = &types[*t as usize];
        ensure!(t.results().len() <= 1, "host multivalue unsupported");
        helper += &format!("(func $host{i} (export \"__pp_host{i}\"){}", sig(t, true)?);
        if let Some(&r) = t.results().first() {
            helper += &format!(" (local $result {})", vt(r)?);
        }
        helper += "\n";
        let touches = effects
            .iter()
            .map(|e| {
                let n = match e.len {
                    host::Length::Arg(a) => format!("(local.get $a{a})"),
                    host::Length::Fixed(n) => format!("(i64.const {n})"),
                };
                let touch = format!(
                    "(call $touch (i32.const {}) (local.get $a{}) {n} (i32.const {}))\n",
                    e.space, e.ptr, e.write
                );
                if e.write != 0
                    && [
                        "cost_sign_with_ecdsa",
                        "cost_sign_with_schnorr",
                        "cost_vetkd_derive_key",
                    ]
                    .contains(&name.as_str())
                {
                    format!("(if (i32.eqz (local.get $result)) (then {touch}))\n")
                } else {
                    touch
                }
            })
            .collect::<String>();
        if name == "trap" {
            helper += &touches;
        }
        // The replica may truncate/omit debug log reads, even on normal return.
        // Keep application behavior; invalidate exact coverage if it is used.
        if name == "debug_print" {
            helper += "(if (i32.eq (global.get $active) (i32.const 1)) (then (call $invalid (i64.const 64))))\n";
        }
        if !t.results().is_empty() {
            helper += "(local.set $result ";
        }
        helper += &format!("(call $f{i}");
        for p in 0..t.params().len() {
            helper += &format!(" (local.get $a{p})");
        }
        helper += ")";
        if !t.results().is_empty() {
            helper += ")";
        }
        helper += "\n";
        if name == "stable64_read" {
            helper += "(call $stable_read_model (local.get $a1) (local.get $a2))\n";
        }
        if name == "stable64_write" {
            helper += "(call $touch (i32.const 2) (local.get $a0) (local.get $a2) (i32.const 1))\n";
        }
        if name != "trap" && name != "debug_print" {
            helper += &touches;
        }
        if !t.results().is_empty() {
            helper += "(local.get $result)\n";
        }
        helper += ")\n";
        wrapped_hosts.push(i as u32);
    }
    helper += ")";
    let helpers = wat::parse_str(&helper).context("compile private profiler helpers")?;
    let mut added_types = enc::TypeSection::new();
    let mut added_funcs = enc::FunctionSection::new();
    let mut added_globals = enc::GlobalSection::new();
    let mut helper_bodies = Vec::new();
    let mut helper_exports = BTreeMap::new();
    for p in Parser::new(0).parse_all(&helpers) {
        match p? {
            Payload::TypeSection(r) => {
                RoundtripReencoder.parse_type_section(&mut added_types, r)?
            }
            Payload::FunctionSection(r) => {
                for t in r {
                    added_funcs.function(t? + types.len() as u32);
                }
            }
            Payload::GlobalSection(r) => {
                for (i, g) in r.into_iter().enumerate() {
                    let g = g?;
                    if i >= globals as usize {
                        added_globals.global(
                            RoundtripReencoder.global_type(g.ty)?,
                            &RoundtripReencoder.const_expr(g.init_expr)?,
                        );
                    }
                }
            }
            Payload::CodeSectionEntry(b) => helper_bodies.push(b),
            Payload::ExportSection(r) => {
                for e in r {
                    let e = e?;
                    helper_exports.insert(e.name.to_string(), e.index);
                }
            }
            _ => {}
        }
    }
    let mut hosts = BTreeMap::new();
    for i in wrapped_hosts {
        hosts.insert(i, helper_exports[&format!("__pp_host{i}")]);
    }
    let mut new_code = enc::CodeSection::new();
    let mut counts = BTreeMap::new();
    let marker = |name: &str| exports.iter().find(|e| e.name == name).map(|e| e.index);
    for (i, r) in bodies.iter().enumerate() {
        let f = imports.len() as u32 + i as u32;
        let body = FunctionBody::new(BinaryReader::new(
            &raw[r.start as usize..r.end as usize],
            r.start,
        ));
        if Some(f) == marker(ENTER) || Some(f) == marker(EXIT) {
            let enter = Some(f) == marker(ENTER);
            let mut f = enc::Function::new([]);
            f.instruction(&I::LocalGet(0))
                .instruction(&I::Call(
                    helper_exports[if enter {
                        "__pp_scope_enter"
                    } else {
                        "__pp_scope_exit"
                    }],
                ))
                .instruction(&I::End);
            new_code.function(&f);
        } else {
            new_code.function(&rewrite::body(
                body,
                types[funcs[i] as usize].params().len(),
                helper_exports["__pp_touch"],
                imports.len() as u32,
                &hosts,
                &mut counts,
            )?);
        }
    }
    let mut shift = TypeShift(types.len() as u32);
    for b in helper_bodies {
        shift.parse_function_body(&mut new_code, b)?;
    }
    let wrap_id = |i: usize| helper_exports[&format!("__pp_wrap{i}")];
    let callback_map: BTreeMap<_, _> = callback_wrappers
        .iter()
        .map(|(f, i)| (*f, wrap_id(*i)))
        .collect();
    let mut new_elements = enc::ElementSection::new();
    if let Some(e) = elements {
        Redirect { map: &callback_map }.parse_element_section(&mut new_elements, e)?;
    }
    let mut new_exports = enc::ExportSection::new();
    for e in &exports {
        let index = if e.kind == ExternalKind::Func {
            export_wrappers.get(e.name).map_or(e.index, |i| wrap_id(*i))
        } else {
            e.index
        };
        new_exports.export(e.name, RoundtripReencoder.export_kind(e.kind)?, index);
    }
    new_exports.export(
        runtime::QUERY,
        enc::ExportKind::Func,
        helper_exports["__pp_query"],
    );
    if !export_wrappers.contains_key("canister_post_upgrade") {
        new_exports.export(
            "canister_post_upgrade",
            enc::ExportKind::Func,
            helper_exports["__pp_unsupported_upgrade"],
        );
    }
    let mut new_names = enc::NameSection::new();
    let mut fn_names = enc::NameMap::new();
    let mut sorted_names = names.clone();
    for (f, to) in &callback_map {
        if let Some(name) = names.get(f) {
            sorted_names.insert(*f, format!("page_profile_original_{f}"));
            sorted_names.insert(*to, name.clone());
        }
    }
    for (f, name) in sorted_names {
        fn_names.append(f, &name);
    }
    new_names.functions(&fn_names);
    let mut module = enc::Module::new();
    let mut globals_emitted = false;
    for (id, r) in &sections {
        if !globals_emitted && *id > 6 {
            let b = append(None, &added_globals)?;
            module.section(&enc::RawSection { id: 6, data: &b });
            globals_emitted = true;
        }
        let old = &raw[r.start as usize..r.end as usize];
        match *id {
            1 => {
                let b = append(Some(old), &added_types)?;
                module.section(&enc::RawSection { id: 1, data: &b });
            }
            3 => {
                let b = append(Some(old), &added_funcs)?;
                module.section(&enc::RawSection { id: 3, data: &b });
            }
            6 => {
                let b = append(Some(old), &added_globals)?;
                module.section(&enc::RawSection { id: 6, data: &b });
                globals_emitted = true;
            }
            7 => {
                module.section(&new_exports);
            }
            8 => {
                module.section(&enc::StartSection {
                    function_index: wrap_id(start_wrapper.unwrap()),
                });
            }
            9 => {
                module.section(&new_elements);
            }
            10 => {
                module.section(&new_code);
            }
            0 => {
                let s = wasmparser::CustomSectionReader::new(BinaryReader::new(old, r.start))?;
                if s.name() == "name" {
                    module.section(&new_names);
                } else {
                    module.section(&enc::RawSection { id: 0, data: old });
                }
            }
            _ => {
                module.section(&enc::RawSection { id: *id, data: old });
            }
        }
    }
    module.section(&enc::CustomSection {
        name: "cdk-rsx:raw-methods".into(),
        data: (&b"query\t__cdk_rsx_page_profile\n"[..]).into(),
    });
    let marker = json!({"version":1,"query":runtime::QUERY,"reservation":[base,len],"successful_replicated_only":true,"init_queries_traps_excluded":true});
    let marker_bytes = serde_json::to_vec(&marker)?;
    module.section(&enc::CustomSection {
        name: TRANSFORMED.into(),
        data: marker_bytes.into(),
    });
    let out = module.finish();
    Validator::new_with_features(crate::features())
        .validate_all(&out)
        .context("rewritten profiler Wasm invalid")?;
    let receipt = json!({"format":"cdk-rsx-page-profile-v1","input_sha256":sha(raw),"output_sha256":sha(&out),"input_bytes":raw.len(),"output_bytes":out.len(),"original_functions":original_functions,"app_memory_geometry_unchanged":true,"original_imports_unchanged":true,"helpers_not_instrumented":true,"scratch":{"base":base,"len":len,"table":layout.table,"heap_table":layout.heap_table,"heap_regions":layout.heap_regions,"capacity":layout.capacity},"query":runtime::QUERY,"schema":"ver1/crates/cdk-rsx-wasm/PAGE_PROFILE.md","metric_count":14,"record_words":1835,"metrics":["heap4_read","heap4_accessed","heap4_dirty","heap64_read","heap64_accessed","heap64_dirty","stable4_read","stable4_accessed","stable4_dirty","stable64_read","stable64_accessed","stable64_dirty","modeled_stable64_accessed","modeled_stable64_dirty"],"entries":entries.iter().enumerate().map(|(id,e)|json!({"id":id,"label":e.label})).collect::<Vec<_>>(),"callback_table_redirects":callback_map,"scope_metadata":scopes,"scopes":scope_names.iter().map(|(id,label)|json!({"id":id,"label":label})).collect::<Vec<_>>(),"opcode_sites":counts,"host_buffer_imports":hosts.keys().map(|i|imports[*i as usize].0.clone()).collect::<Vec<_>>(),"fresh_install_only":true,"scope_stack":"current top/depth/mask in globals; saved parent frames in private scratch","cost_model":{"policy":"IC-fc218-64KiB-80k-access-80k-dirty","heap":"80000*(heap64_accessed+heap64_dirty); logical identical-address copy can overestimate","stable":"80000*(modeled_stable64_accessed+modeled_stable64_dirty); all-new logical4K accessed range helper-exempt","excludes":"private profiler charges, scheduler dirty-copy costs, fixed cycles, instruction-to-cycle conversion"},"coverage":"committed successful replicated executions; init/start/query/trapped attempts excluded; stable64 coverage is logical; separate modeled stable columns follow pinned helper exemption","counter_semantics":"global first events, exclusive innermost owner, ancestor attribution; no independent per-scope unions","perturbation":"profile reservation, helper instructions and private memory tracking remain in actual IC execution; no unperturbed throughput claim"});
    Ok((out, receipt))
}
