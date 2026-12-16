//! Convention-based workflow registration for Cargo build scripts.

use crate::{Diagnostic, Error, Generated, RustBindings, check, failure, pointer};
use std::{
    collections::BTreeMap,
    error::Error as StdError,
    fmt,
    path::{Component, Path, PathBuf},
};

/// Register one compiler-tracked workflow without repeating its JSON module map.
///
/// `src/workflows/purchase/purchase.takt.json` selects the Rust scope
/// `crate::workflows::purchase`. Relative JSON modules are resolved inside that
/// scope: `./memory/v1` selects `memory::v1`, and `./Rules` selects `rules`.
/// Explicit overrides bind shared or external modules; no registry is emitted.
#[derive(Clone, Debug)]
pub struct Workflow<'a> {
    document: PathBuf,
    source: &'a str,
    scope: Option<String>,
    overrides: RustBindings,
}

impl<'a> Workflow<'a> {
    /// Prefer [`workflow!`](crate::workflow) in build scripts so Cargo tracks
    /// the source contents through `include_str!`.
    pub fn new(document: impl Into<PathBuf>, source: &'a str) -> Self {
        Self {
            document: document.into(),
            source,
            scope: None,
            overrides: RustBindings::default(),
        }
    }

    /// Select an explicit crate-relative Rust workflow scope for other layouts.
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }

    /// Override one declared JSON module alias, for example a shared API.
    pub fn module(mut self, alias: impl Into<String>, path: impl Into<String>) -> Self {
        self.overrides.modules.insert(alias.into(), path.into());
        self
    }

    pub fn document(&self) -> &Path {
        &self.document
    }

    pub fn source(&self) -> &str {
        self.source
    }

    /// Resolve the graph's module paths without reading files or writing output.
    pub fn bindings(&self) -> Result<RustBindings, WorkflowError> {
        let document = check(self.source).map_err(|error| self.error(error))?;
        self.bindings_for(&document)
    }

    pub(crate) fn bindings_for(
        &self,
        document: &serde_json::Value,
    ) -> Result<RustBindings, WorkflowError> {
        let scope = self.rust_scope()?;
        let modules = document["Modules"].as_object().unwrap();
        let mut bindings = self.overrides.clone();
        let mut diagnostics = Vec::new();
        for (alias, module) in modules {
            let path = format!("/Modules/{}", pointer(alias));
            if let Some(rust) = self.overrides.modules.get(alias) {
                if !rust_path(rust) {
                    diagnostics.push(Diagnostic {
                        path,
                        message: format!("module override {rust:?} must be a Rust module path"),
                    });
                }
                continue;
            }
            match relative_module(&scope, module.as_str().unwrap()) {
                Ok(rust) => {
                    bindings.modules.insert(alias.clone(), rust);
                }
                Err(message) => diagnostics.push(Diagnostic { path, message }),
            }
        }
        for alias in self.overrides.modules.keys() {
            if !modules.contains_key(alias) {
                diagnostics.push(Diagnostic {
                    path: format!("/Modules/{}", pointer(alias)),
                    message: "module override does not name a declared JSON module".into(),
                });
            }
        }
        if diagnostics.is_empty() {
            Ok(bindings)
        } else {
            Err(self.error(Error(diagnostics)))
        }
    }

    /// Validate and emit a graph with conventional bindings, without file I/O.
    pub fn generate(&self) -> Result<Generated, WorkflowError> {
        crate::generate(self.source, &self.bindings()?).map_err(|error| self.error(error))
    }

    /// Generate this workflow into Cargo's `OUT_DIR`.
    pub fn build(&self) -> Result<PathBuf, Box<dyn StdError>> {
        Ok(build_workflows([self.clone()])?.remove(0))
    }

    pub(crate) fn error(&self, error: Error) -> WorkflowError {
        WorkflowError {
            document: self.document.clone(),
            source: self.source.to_owned(),
            error,
        }
    }

    pub(crate) fn rust_scope(&self) -> Result<String, WorkflowError> {
        if let Some(scope) = &self.scope {
            if scope.split("::").next() == Some("crate") && rust_path(scope) {
                return Ok(scope.clone());
            }
            return Err(self.error(failure(
                "/Modules",
                "workflow scope must be a crate-relative Rust module path, such as crate::workflows::purchase",
            )));
        }
        let mut components = self.document.components();
        if components.next() != Some(Component::Normal("src".as_ref())) {
            return Err(self.error(failure(
                "/Modules",
                "cannot infer Rust scope: workflow path must start with src/; select .scope(\"crate::...\") for another layout",
            )));
        }
        let mut scope = "crate".to_owned();
        let mut parents: Vec<_> = components.collect();
        parents.pop(); // The document names the graph, not another Rust module.
        for component in parents {
            let Component::Normal(segment) = component else {
                return Err(self.error(failure(
                    "/Modules",
                    "workflow path must not contain parent components; select an explicit .scope(...) instead",
                )));
            };
            let segment = segment.to_str().ok_or_else(|| {
                self.error(failure("/Modules", "workflow module names must be UTF-8"))
            })?;
            scope.push_str("::");
            scope.push_str(
                &module_segment(segment)
                    .map_err(|message| self.error(failure("/Modules", message)))?,
            );
        }
        Ok(scope)
    }
}

/// Source diagnostics retain the original workflow and JSON pointer. Generated
/// Rust type errors are mapped separately by the project compiler driver.
#[derive(Clone, Debug)]
pub struct WorkflowError {
    pub document: PathBuf,
    pub error: Error,
    source: String,
}

impl fmt::Display for WorkflowError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&crate::diagnostics::format_error(
            &self.document,
            &self.source,
            &self.error,
        ))
    }
}

impl StdError for WorkflowError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.error)
    }
}

/// Generate a set of workflows into Cargo's `OUT_DIR`. Every graph, binding and
/// output-name collision is checked before any generated file is replaced.
pub fn build_workflows<'a>(
    workflows: impl IntoIterator<Item = Workflow<'a>>,
) -> Result<Vec<PathBuf>, Box<dyn StdError>> {
    let output = std::env::var_os("OUT_DIR").ok_or("OUT_DIR is set only in Cargo build scripts")?;
    write_workflows(output, workflows)
}

/// The file-output form of [`build_workflows`], also useful to authoring tools.
/// Sources are supplied by the caller; this never substitutes a runtime read
/// for Cargo's compiler-tracked `include_str!` input.
pub fn write_workflows<'a>(
    output: impl AsRef<Path>,
    workflows: impl IntoIterator<Item = Workflow<'a>>,
) -> Result<Vec<PathBuf>, Box<dyn StdError>> {
    let mut names = BTreeMap::new();
    let mut scopes = BTreeMap::new();
    let mut prepared = Vec::new();
    for workflow in workflows {
        let name =
            crate::generated_name(workflow.document()).map_err(|error| workflow.error(error))?;
        if let Some(prior) = names.insert(name.clone(), workflow.document.clone()) {
            return Err(workflow.error(failure(
                "/Workflow",
                format!(
                    "generated filename {name}.rs is already registered by {}; choose distinct document names",
                    prior.display()
                ),
            )).into());
        }
        let scope = workflow.rust_scope()?;
        if let Some(prior) = scopes.insert(scope.clone(), workflow.document.clone()) {
            return Err(workflow
                .error(failure(
                    "/Modules",
                    format!(
                        "Rust workflow scope {scope} is already registered by {}",
                        prior.display()
                    ),
                ))
                .into());
        }
        let bindings = workflow.bindings()?;
        let generated =
            crate::generate(workflow.source(), &bindings).map_err(|error| workflow.error(error))?;
        prepared.push((workflow, scope, name, bindings, generated));
    }
    let mut outputs = Vec::with_capacity(prepared.len());
    for (workflow, scope, name, bindings, generated) in prepared {
        let path = output.as_ref().join(format!("{name}.rs"));
        println!("cargo::rerun-if-changed={}", workflow.document.display());
        crate::write_generated(&path, &generated)?;
        let descriptor =
            crate::diagnostics::write_descriptor(&path, workflow.document(), workflow.source())?;
        // Cargo replays this exact registration in build-script-executed even on
        // cache hits. OUT_DIR may also contain abandoned registrations.
        let mut registration = serde_json::to_value(descriptor)?;
        registration["scope"] = scope.into();
        registration["bindings"] = serde_json::to_value(bindings.modules)?;
        let key = name
            .replace('%', "%25")
            .replace('=', "%3D")
            .replace('\r', "%0D")
            .replace('\n', "%0A");
        println!("cargo::rustc-env=CDK_RSX_TAKT_REGISTRATION_{key}={registration}");
        outputs.push(path);
    }
    Ok(outputs)
}

/// Declare a graph once in a build script. The literal is both its source path
/// and compiler-tracked input; module scope and JSON bindings are inferred.
#[macro_export]
macro_rules! workflow {
    ($document:literal) => {
        $crate::Workflow::new(
            $document,
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $document)),
        )
    };
}

fn relative_module(scope: &str, module: &str) -> Result<String, String> {
    if !module.starts_with("./") && !module.starts_with("../") {
        return Err(format!(
            "module {module:?} is not relative to the workflow; bind this alias explicitly with .module(alias, \"crate::...\")"
        ));
    }
    let mut path: Vec<_> = scope.split("::").map(str::to_owned).collect();
    for segment in module.split('/') {
        match segment {
            "." => (),
            ".." if path.len() > 1 => {
                path.pop();
            }
            ".." => return Err(format!("relative module {module:?} escapes the Rust crate")),
            segment => path.push(module_segment(segment)?),
        }
    }
    Ok(path.join("::"))
}

fn module_segment(segment: &str) -> Result<String, String> {
    if !identifier(segment) || ["_", "Self", "self", "super", "crate"].contains(&segment) {
        return Err(format!(
            "module segment {segment:?} must be a Rust module name; use an explicit .module(...) override for another layout"
        ));
    }
    // Preserve acronym words: HTTPRules -> http_rules, not h_t_t_p_rules.
    let bytes = segment.as_bytes();
    let mut snake = String::new();
    for (index, &byte) in bytes.iter().enumerate() {
        if byte.is_ascii_uppercase()
            && index > 0
            && bytes[index - 1] != b'_'
            && (bytes[index - 1].is_ascii_lowercase()
                || bytes[index - 1].is_ascii_digit()
                || bytes.get(index + 1).is_some_and(u8::is_ascii_lowercase))
        {
            snake.push('_');
        }
        snake.push(byte.to_ascii_lowercase() as char);
    }
    Ok(rust_ident(&snake))
}

pub(crate) fn rust_ident(value: &str) -> String {
    if keyword(value) {
        format!("r#{value}")
    } else {
        value.to_owned()
    }
}

fn rust_path(path: &str) -> bool {
    !path.is_empty()
        && path.split("::").enumerate().all(|(index, segment)| {
            if let Some(raw) = segment.strip_prefix("r#") {
                identifier(raw) && !["_", "Self", "self", "super", "crate"].contains(&raw)
            } else {
                identifier(segment)
                    && segment != "_"
                    && !keyword(segment)
                    && segment != "Self"
                    && (!["crate", "self", "super"].contains(&segment) || index == 0)
            }
        })
}

fn identifier(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn keyword(value: &str) -> bool {
    [
        "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern",
        "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
        "pub", "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use",
        "where", "while", "yield", "try", "gen", "abstract", "become", "box", "do", "final",
        "macro", "override", "priv", "typeof", "unsized", "virtual",
    ]
    .contains(&value)
}
