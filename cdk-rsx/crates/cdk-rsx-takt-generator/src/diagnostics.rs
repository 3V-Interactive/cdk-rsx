//! Build-time locations for graph errors and rustc diagnostics from generated Rust.
use crate::{Error, SourceLine, pointer};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    pub line: usize,
    pub column: usize,
}

/// Index source tokens, without changing the graph parser or its validation.
/// Missing properties point at their nearest present parent.
pub struct SourceLocations<'a> {
    source: &'a str,
    offsets: BTreeMap<String, usize>,
}
impl<'a> SourceLocations<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut result = Self {
            source,
            offsets: BTreeMap::new(),
        };
        let mut offset = 0;
        result.value(&mut offset, "", 0);
        result
    }
    pub fn get(&self, path: &str) -> Location {
        let mut path = if path == "/" { "" } else { path };
        let offset = loop {
            if let Some(offset) = self.offsets.get(path) {
                break *offset;
            }
            let Some((parent, _)) = path.rsplit_once('/') else {
                break 0;
            };
            path = parent;
        };
        let prefix = &self.source[..offset];
        Location {
            line: prefix.bytes().filter(|byte| *byte == b'\n').count() + 1,
            column: prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1,
        }
    }
    fn whitespace(&self, at: &mut usize) {
        while self
            .source
            .as_bytes()
            .get(*at)
            .is_some_and(u8::is_ascii_whitespace)
        {
            *at += 1;
        }
    }
    fn string(&self, at: &mut usize) -> Option<String> {
        let start = *at;
        if self.source.as_bytes().get(*at) != Some(&b'"') {
            return None;
        }
        *at += 1;
        while let Some(byte) = self.source.as_bytes().get(*at) {
            *at += 1;
            match byte {
                b'\\' => *at = (*at + 1).min(self.source.len()),
                b'"' => return serde_json::from_str(&self.source[start..*at]).ok(),
                _ => (),
            }
        }
        None
    }
    fn value(&mut self, at: &mut usize, path: &str, depth: usize) -> bool {
        self.whitespace(at);
        self.offsets.insert(path.to_owned(), *at);
        // serde_json rejects deeper inputs; diagnostics must also stay bounded
        // when called for a malformed document.
        if depth > 128 {
            return false;
        }
        match self.source.as_bytes().get(*at) {
            Some(b'{') => {
                *at += 1;
                self.whitespace(at);
                if self.source.as_bytes().get(*at) == Some(&b'}') {
                    *at += 1;
                    return true;
                }
                loop {
                    self.whitespace(at);
                    let Some(key) = self.string(at) else {
                        return false;
                    };
                    self.whitespace(at);
                    if self.source.as_bytes().get(*at) != Some(&b':') {
                        return false;
                    }
                    *at += 1;
                    if !self.value(at, &format!("{path}/{}", pointer(&key)), depth + 1) {
                        return false;
                    }
                    self.whitespace(at);
                    match self.source.as_bytes().get(*at) {
                        Some(b',') => *at += 1,
                        Some(b'}') => {
                            *at += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            Some(b'[') => {
                *at += 1;
                self.whitespace(at);
                if self.source.as_bytes().get(*at) == Some(&b']') {
                    *at += 1;
                    return true;
                }
                for index in 0usize.. {
                    if !self.value(at, &format!("{path}/{index}"), depth + 1) {
                        return false;
                    }
                    self.whitespace(at);
                    match self.source.as_bytes().get(*at) {
                        Some(b',') => *at += 1,
                        Some(b']') => {
                            *at += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
                unreachable!()
            }
            Some(b'"') => self.string(at).is_some(),
            Some(_) => {
                let start = *at;
                while self
                    .source
                    .as_bytes()
                    .get(*at)
                    .is_some_and(|byte| !byte.is_ascii_whitespace() && !b",]}".contains(byte))
                {
                    *at += 1;
                }
                *at != start
            }
            None => false,
        }
    }
}

pub fn format_error(document: &Path, source: &str, error: &Error) -> String {
    let locations = SourceLocations::new(source);
    let syntax = serde_json::from_str::<Value>(source).err();
    error
        .0
        .iter()
        .map(|diagnostic| {
            let location = syntax
                .as_ref()
                .map(|error| Location {
                    line: error.line(),
                    column: error.column(),
                })
                .unwrap_or_else(|| locations.get(&diagnostic.path));
            let path = if diagnostic.path.is_empty() {
                "/"
            } else {
                &diagnostic.path
            };
            format!(
                "{}:{}:{}: {path}: {}",
                document.display(),
                location.line,
                location.column,
                diagnostic.message
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Serialize, Deserialize)]
pub(crate) struct SourceFile {
    document: PathBuf,
    source_hash: String,
    code_hash: String,
    map_hash: String,
}

/// Associate an OUT_DIR artifact with its original source. A hash prevents an
/// old map from being presented as a location in an edited document.
pub fn write_source(output: &Path, document: &Path, source: &str) -> std::io::Result<()> {
    write_descriptor(output, document, source).map(drop)
}

pub(crate) fn write_descriptor(
    output: &Path,
    document: &Path,
    source: &str,
) -> std::io::Result<SourceFile> {
    let descriptor = SourceFile {
        document: fs::canonicalize(document)?,
        source_hash: blake3::hash(source.as_bytes()).to_hex().to_string(),
        code_hash: blake3::hash(&fs::read(output)?).to_hex().to_string(),
        map_hash: blake3::hash(&fs::read(output.with_extension("rs.map.json"))?)
            .to_hex()
            .to_string(),
    };
    let destination = output.with_extension("rs.source.json");
    let staged = output.with_extension(format!("rs.source.{}.tmp", std::process::id()));
    fs::write(&staged, serde_json::to_vec_pretty(&descriptor)?)?;
    fs::rename(staged, destination)?;
    Ok(descriptor)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MappedSpan {
    pub document: PathBuf,
    pub location: Location,
    pub path: String,
}

/// Resolve rustc JSON spans, including spans inside include!/macro expansion.
/// Handwritten Rust diagnostics retain rustc's own source locations.
pub fn map_rustc(message: &Value, base: &Path) -> Vec<MappedSpan> {
    fn span(value: &Value, base: &Path, mapped: &mut Vec<MappedSpan>) {
        if let (Some(file), Some(line)) =
            (value["file_name"].as_str(), value["line_start"].as_u64())
        {
            let file = Path::new(file);
            let file = if file.is_absolute() {
                file.to_owned()
            } else {
                base.join(file)
            };
            let resolved = (|| -> Option<MappedSpan> {
                let descriptor: SourceFile =
                    serde_json::from_slice(&fs::read(file.with_extension("rs.source.json")).ok()?)
                        .ok()?;
                let source = fs::read_to_string(&descriptor.document).ok()?;
                if blake3::hash(source.as_bytes()).to_hex().as_str() != descriptor.source_hash {
                    return None;
                }
                let code = fs::read(&file).ok()?;
                let map = fs::read(file.with_extension("rs.map.json")).ok()?;
                if blake3::hash(&code).to_hex().as_str() != descriptor.code_hash
                    || blake3::hash(&map).to_hex().as_str() != descriptor.map_hash
                {
                    return None;
                }
                let entries: Vec<SourceLine> = serde_json::from_slice(&map).ok()?;
                let path = entries
                    .into_iter()
                    .find(|entry| entry.line == line as usize)?
                    .path;
                let location = SourceLocations::new(&source).get(&path);
                Some(MappedSpan {
                    document: descriptor.document,
                    location,
                    path,
                })
            })();
            if let Some(resolved) = resolved {
                if !mapped.contains(&resolved) {
                    mapped.push(resolved)
                }
            }
        }
        if let Some(expansion) = value.get("expansion").filter(|value| !value.is_null()) {
            span(&expansion["span"], base, mapped);
            span(&expansion["def_site_span"], base, mapped);
        }
    }
    fn diagnostic(message: &Value, base: &Path, mapped: &mut Vec<MappedSpan>) {
        if let Some(spans) = message["spans"].as_array() {
            // Put primary locations first while retaining useful edge/type notes.
            for primary in [true, false] {
                for value in spans
                    .iter()
                    .filter(|span| span["is_primary"].as_bool().unwrap_or(false) == primary)
                {
                    span(value, base, mapped);
                }
            }
        }
        if let Some(children) = message["children"].as_array() {
            for child in children {
                diagnostic(child, base, mapped)
            }
        }
    }
    let mut mapped = Vec::new();
    diagnostic(message, base, &mut mapped);
    mapped
}

/// Add original JSON locations while retaining all compiler notes and fixes.
pub fn format_rustc(message: &Value, base: &Path) -> String {
    let level = message["level"].as_str().unwrap_or("error");
    let code = message["code"]["code"]
        .as_str()
        .map(|code| format!("[{code}]"))
        .unwrap_or_default();
    let title = message["message"]
        .as_str()
        .unwrap_or("Rust compilation failed");
    let mut rendered = String::new();
    for mapped in map_rustc(message, base) {
        rendered.push_str(&format!(
            "{}:{}:{}: {}: {level}{code}: {title}\n",
            mapped.document.display(),
            mapped.location.line,
            mapped.location.column,
            mapped.path
        ));
    }
    if let Some(original) = message["rendered"].as_str() {
        rendered.push_str(original);
    } else {
        rendered.push_str(&format!("{level}{code}: {title}\n"));
    }
    rendered
}

/// Cargo runs rustc from each package directory, which can differ from the
/// project-check wrapper's working directory. OUT_DIR spans remain absolute.
pub fn format_cargo_message(event: &Value, fallback_base: &Path) -> String {
    let manifest = event["manifest_path"].as_str().map(|path| {
        let path = Path::new(path);
        if path.is_absolute() {
            path.to_owned()
        } else {
            fallback_base.join(path)
        }
    });
    let base = manifest
        .as_deref()
        .and_then(Path::parent)
        .unwrap_or(fallback_base);
    format_rustc(&event["message"], base)
}
