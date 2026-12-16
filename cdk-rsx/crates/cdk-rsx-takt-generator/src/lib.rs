//! Build-time Takt format-1 validation and typed Rust generation.
//!
//! Workflow JSON owns the graph. Versioned application memory modules own the payload types.
//! No JSON parser, schema validator or symbol registry is linked into a canister.

pub mod diagnostics;
mod emit;
mod parse;
mod registration;
mod scaffold;
mod validate;

pub use emit::{Generated, Proof, RustBindings, SourceLine, generate, write_proof};
pub use parse::parse;
pub use registration::{Workflow, WorkflowError, build_workflows, write_workflows};
pub use scaffold::{Scaffold, ScaffoldReport};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fmt, path::Path};
pub use validate::validate;

pub const SCHEMA: &str = include_str!("../schema/workflow-v1.schema.json");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub path: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub Vec<Diagnostic>);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, d) in self.0.iter().enumerate() {
            if i != 0 {
                writeln!(f)?;
            }
            write!(
                f,
                "{}: {}",
                if d.path.is_empty() { "/" } else { &d.path },
                d.message
            )?;
        }
        Ok(())
    }
}
impl std::error::Error for Error {}

pub(crate) fn failure(path: impl Into<String>, message: impl Into<String>) -> Error {
    Error(vec![Diagnostic {
        path: path.into(),
        message: message.into(),
    }])
}
pub(crate) fn pointer(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

/// Parse and validate the whole language, independently of target support.
pub fn check(source: &str) -> Result<Value, Error> {
    let document = parse(source)?;
    validate(&document)?;
    Ok(document)
}

pub fn generated_name(document: &Path) -> Result<String, Error> {
    let name = document
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| failure("/", "workflow filename must be UTF-8"))?;
    let name = name
        .strip_suffix(".takt.json")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            failure(
                "/",
                "workflow filename must have a nonempty name and .takt.json suffix",
            )
        })?;
    Ok(name.to_owned())
}

/// Write only after parse/validation/emission succeeds. The application compiler
/// owns type-checking; Cargo never publishes an executable whose generated
/// connections do not type-check.
pub fn write_generated(output: &Path, generated: &Generated) -> std::io::Result<()> {
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let staged = output.with_extension(format!("rs.{}.tmp", std::process::id()));
    std::fs::write(&staged, &generated.code)?;
    std::fs::rename(&staged, output)?;
    std::fs::write(
        output.with_extension("rs.map.json"),
        serde_json::to_vec_pretty(&generated.source_map)?,
    )?;
    Ok(())
}
