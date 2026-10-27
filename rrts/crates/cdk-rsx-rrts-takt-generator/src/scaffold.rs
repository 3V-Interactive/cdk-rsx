//! Create-only authoring drafts. Persisted schemas are always handwritten.

use crate::{Workflow, WorkflowError, check, failure, generated_name};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

/// A reviewable set of initial source files. Existing files are never changed.
#[derive(Clone, Debug)]
pub struct Scaffold {
    pub files: BTreeMap<PathBuf, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScaffoldReport {
    pub created: Vec<PathBuf>,
    pub existing: Vec<PathBuf>,
}

impl Scaffold {
    /// Write each missing file with `create_new`, preserving existing authored
    /// code even if another process creates a file after this plan was built.
    pub fn write_to(&self, directory: impl AsRef<Path>) -> io::Result<ScaffoldReport> {
        let mut report = ScaffoldReport::default();
        for (relative, source) in &self.files {
            let path = directory.as_ref().join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    file.write_all(source.as_bytes())?;
                    report.created.push(path);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    report.existing.push(path);
                }
                Err(error) => return Err(error),
            }
        }
        Ok(report)
    }
}

impl Workflow<'_> {
    /// Draft conventional module files and typed Operations methods. This does
    /// not invent persisted fields, carriers, contracts or operation adapters.
    /// The selected `memory/vN.rs` starts with a compile-time authoring TODO.
    pub fn scaffold(&self) -> Result<Scaffold, WorkflowError> {
        let document = check(self.source()).map_err(|error| self.error(error))?;
        let bindings = self.bindings()?;
        let generated = self.generate()?;
        let name = generated_name(self.document()).map_err(|error| self.error(error))?;
        let scope = format!("{}::", self.rust_scope()?);
        let data_alias = document["Types"]["Data"]
            .as_str()
            .unwrap()
            .split('.')
            .next()
            .unwrap();
        let memory = bindings.modules[data_alias]
            .strip_prefix(&scope)
            .ok_or_else(|| {
                self.error(failure(
                    "/Types/Data",
                    "scaffolding requires workflow-owned memory inside the workflow scope",
                ))
            })?;
        let version = memory.strip_prefix("memory::").filter(|version| {
            version.strip_prefix('v').is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
        }).ok_or_else(|| {
            self.error(failure("/Types/Data", "scaffolding requires a concrete local ./memory/vN module; the complete version remains handwritten"))
        })?;

        let mut files = BTreeMap::new();
        files.insert(
            PathBuf::from("memory/mod.rs"),
            format!("pub mod {version};\npub use {version} as current;\n"),
        );
        files.insert(
            PathBuf::from(format!("memory/{version}.rs")),
            "//! Own the complete persisted payloads, Error, Progress and Memory here.\n//! Derive cdk_rsx_takt::Progress on the handwritten Progress enum.\n//! Keep this contract independent of handlers and generated wiring.\n\ncompile_error!(\"Author the workflow's complete memory contract before compiling\");\n".into(),
        );

        let imports = format!(
            "#[allow(unused_imports)]\nuse cdk_rsx_takt as flow;\n#[allow(unused_imports)]\nuse super::generated::{{self, Progress, Error}};\n{}",
            bindings
                .modules
                .iter()
                .map(|(alias, path)| format!("#[allow(unused_imports)]\nuse {path} as {alias};\n"))
                .collect::<String>(),
        );
        let operations = document["Types"]["Operations"].as_str().unwrap();
        let (operations_alias, operations_name) = operations.split_once('.').unwrap();
        let operations_module = bindings.modules[operations_alias].strip_prefix(&scope);
        let mut declarations = BTreeSet::from(["memory".to_owned()]);
        for (alias, module) in &bindings.modules {
            let Some(local) = module.strip_prefix(&scope) else {
                continue;
            };
            if local == memory {
                continue;
            }
            let filename = local.strip_prefix("r#").unwrap_or(local);
            if local.contains("::") || ["mod", "memory", "generated"].contains(&filename) {
                return Err(self.error(failure(
                    format!("/Modules/{alias}"),
                    "scaffolding reserves mod, memory and generated, and supports other immediate workflow modules; create other layouts by hand",
                )));
            }
            declarations.insert(local.to_owned());
            let source = if Some(local) == operations_module {
                if operations_name.contains('.') {
                    return Err(self.error(failure(
                        "/Types/Operations",
                        "scaffolding requires an immediate Operations type",
                    )));
                }
                let stubs = binding_stubs(&generated.code)
                    .map_err(|message| self.error(failure("/Types/Operations", message)))?;
                let operations_name = crate::registration::rust_ident(operations_name);
                format!(
                    "//! Implement individual operations; sequencing stays in JSON.\n{imports}\npub struct {operations_name};\n\nimpl generated::Bindings for {operations_name} {{\n{stubs}\n}}\n"
                )
            } else {
                format!(
                    "//! Implement the pure symbols referenced through JSON module {alias}.\n//! Pass all inputs explicitly; effects belong in Operations.\n{imports}"
                )
            };
            files.insert(PathBuf::from(format!("{filename}.rs")), source);
        }
        files.insert(
            PathBuf::from("mod.rs"),
            format!(
                "{}\ncdk_rsx_takt::workflow!({name:?});\n",
                declarations
                    .iter()
                    .map(|module| format!("pub mod {module};\n"))
                    .collect::<String>()
            ),
        );
        Ok(Scaffold { files })
    }
}

fn binding_stubs(generated: &str) -> Result<String, String> {
    // The emitter writes one complete declaration per line. Use its exact
    // signatures, including projected carrier payloads, rather than maintaining
    // another table of handler types in the scaffolder.
    let mut declarations = generated
        .lines()
        .skip_while(|line| !line.contains("pub trait Bindings {"));
    declarations
        .next()
        .ok_or("generated Operations trait was not found")?;
    declarations.take_while(|line| *line != "}").map(|line| {
        let line = line.trim();
        if let Some(signature) = line.strip_prefix("type ") {
            Ok(format!("    // TODO: choose the typed adapter for this required binding:\n    // type {signature}\n"))
        } else if let Some(signature) = line.strip_suffix(';').filter(|line| line.starts_with("fn ")) {
            let body = if signature.contains("-> impl std::future::Future") {
                "async move { todo!(\"Implement this operation\") }"
            } else {
                "todo!(\"Implement this operation\")"
            };
            Ok(format!("    {signature} {{ {body} }}\n"))
        } else {
            Err(format!("cannot draft this generated Operations declaration: {line}"))
        }
    }).collect()
}
