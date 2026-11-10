use cdk_rsx_takt_generator::{
    Diagnostic, Error, Generated, SourceLine,
    diagnostics::{self, Location, SourceLocations},
};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "takt-diagnostics-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn token_locations_decode_keys_arrays_and_unicode_columns() {
    let source = "{\n  \"状态\": {\"a/b~c\": [{\"na\\u006de\": \"ok\"}]}\n}";
    let locations = SourceLocations::new(source);
    let column = source
        .lines()
        .nth(1)
        .unwrap()
        .split("\"ok\"")
        .next()
        .unwrap()
        .chars()
        .count()
        + 1;
    assert_eq!(
        locations.get("/状态/a~1b~0c/0/name"),
        Location { line: 2, column }
    );
    // Missing schema fields point at the enclosing declaration, and a decoded
    // duplicate key identifies its second occurrence.
    assert_eq!(locations.get("/状态/missing"), locations.get("/状态"));
    assert_eq!(
        SourceLocations::new(r#"{"name":1,"na\u006de":2}"#).get("/name"),
        Location {
            line: 1,
            column: 23
        }
    );
}

#[test]
fn graph_errors_include_filename_pointer_and_source_location() {
    let source = "{\n  \"Types\": {\n    \"Operations\": \"O.Missing\"\n  }\n}";
    let error = Error(vec![Diagnostic {
        path: "/Types/Operations".into(),
        message: "unknown name".into(),
    }]);
    assert_eq!(
        diagnostics::format_error(Path::new("purchase.takt.json"), source, &error),
        "purchase.takt.json:3:19: /Types/Operations: unknown name"
    );
    let invalid = "{\n  \"Types\": ]\n}";
    let error = cdk_rsx_takt_generator::parse(invalid).unwrap_err();
    assert!(
        diagnostics::format_error(Path::new("purchase.takt.json"), invalid, &error)
            .starts_with("purchase.takt.json:2:12: /:")
    );
}

#[test]
fn rustc_primary_expansion_and_child_spans_map_without_losing_rustc_notes() {
    let directory = Directory::new();
    let source = "{\n  \"Types\": {\n    \"Operations\": \"O.Missing\"\n  }\n}";
    let document = directory.0.join("purchase.takt.json");
    let output = directory.0.join("purchase.rs");
    fs::write(&document, source).unwrap();
    cdk_rsx_takt_generator::write_generated(
        &output,
        &Generated {
            code: "// generated\nuse O::Missing;\n".into(),
            source_map: vec![
                SourceLine {
                    line: 1,
                    path: "/".into(),
                },
                SourceLine {
                    line: 2,
                    path: "/Types/Operations".into(),
                },
            ],
        },
    )
    .unwrap();
    diagnostics::write_source(&output, &document, source).unwrap();
    let message = json!({
        "level": "error", "code": {"code": "E0432"}, "message": "unresolved import O::Missing",
        "rendered": "error[E0432]: unresolved import\n  help: preserve this Rust compiler note\n",
        "spans": [{"file_name": "application.rs", "line_start": 1, "is_primary": true, "expansion": {
            "span": {"file_name": "purchase.rs", "line_start": 2}, "def_site_span": null
        }}],
        "children": [{"spans": [{"file_name": output, "line_start": 2, "is_primary": false}]}]
    });
    let spans = diagnostics::map_rustc(&message, &directory.0);
    assert_eq!(spans.len(), 1, "the same source pointer is not repeated");
    assert_eq!(
        spans[0].location,
        Location {
            line: 3,
            column: 19
        }
    );
    assert_eq!(spans[0].path, "/Types/Operations");
    let rendered = diagnostics::format_rustc(&message, &directory.0);
    assert!(rendered.contains(
        "purchase.takt.json:3:19: /Types/Operations: error[E0432]: unresolved import O::Missing"
    ));
    assert!(rendered.contains("help: preserve this Rust compiler note"));

    // Same-size source changes must not reuse old source locations, regardless
    // of filesystem mtime or Cargo's separate freshness decisions.
    fs::write(&document, source.replace("Missing", "Changed")).unwrap();
    assert!(diagnostics::map_rustc(&message, &directory.0).is_empty());
    fs::write(&document, source).unwrap();
    fs::write(&output, "// replaced generated artifact\n").unwrap();
    assert!(diagnostics::map_rustc(&message, &directory.0).is_empty());
    fs::write(&output, "// generated\nuse O::Missing;\n").unwrap();
    fs::write(output.with_extension("rs.map.json"), b"[]").unwrap();
    assert!(diagnostics::map_rustc(&message, &directory.0).is_empty());
}

#[test]
fn handwritten_rust_and_missing_maps_preserve_original_diagnostics() {
    let message = json!({"level":"error", "message":"wrong argument", "spans":[{"file_name":"not-generated.rs", "line_start":7}], "rendered":"original rustc diagnostic\n"});
    assert_eq!(
        diagnostics::format_rustc(&message, Path::new(".")),
        "original rustc diagnostic\n"
    );
}

#[test]
fn cargo_relative_spans_use_the_packages_manifest_directory() {
    let directory = Directory::new();
    let wrapper = directory.0.join("wrapper");
    let package = directory.0.join("package");
    fs::create_dir(&wrapper).unwrap();
    fs::create_dir_all(package.join("src")).unwrap();
    let document = package.join("relative.takt.json");
    let output = package.join("src/generated.rs");
    let source = r#"{"Types":{"Operations":"O.Missing"}}"#;
    fs::write(&document, source).unwrap();
    cdk_rsx_takt_generator::write_generated(
        &output,
        &Generated {
            code: "use O::Missing;\n".into(),
            source_map: vec![SourceLine {
                line: 1,
                path: "/Types/Operations".into(),
            }],
        },
    )
    .unwrap();
    diagnostics::write_source(&output, &document, source).unwrap();
    let mut event = json!({
        "reason": "compiler-message",
        "package_id": "path+file:///package#0.1.0",
        "manifest_path": package.join("Cargo.toml"),
        "target": {"kind": ["lib"], "src_path": package.join("src/lib.rs")},
        "message": {
            "level": "error", "message": "unresolved import", "code": {"code": "E0432"},
            "spans": [{"file_name": "src/generated.rs", "line_start": 1, "is_primary": true}],
            "rendered": "original rustc diagnostic\n"
        }
    });
    assert!(!diagnostics::format_rustc(&event["message"], &wrapper).contains("/Types/Operations"));
    assert!(diagnostics::format_cargo_message(&event, &wrapper).contains("/Types/Operations"));
    event["manifest_path"] = json!("../package/Cargo.toml");
    assert!(diagnostics::format_cargo_message(&event, &wrapper).contains("/Types/Operations"));
    event.as_object_mut().unwrap().remove("manifest_path");
    assert!(diagnostics::format_cargo_message(&event, &package).contains("/Types/Operations"));
}
