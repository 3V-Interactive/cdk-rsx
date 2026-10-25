use std::collections::HashSet;
use std::path::{Path, PathBuf};

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use sha2::{Digest, Sha256};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Token, Type, bracketed};

const DOMAIN: &[u8] = b"icrustmem.upgrade-plan.sources.sha256.v2\0";

pub(crate) struct Input {
    source: Type,
    target: Type,
    converter: Expr,
    sources: Vec<LitStr>,
    revision: Option<LitStr>,
}

impl Parse for Input {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let source = input.parse()?;
        input.parse::<Token![=>]>()?;
        let target = input.parse()?;
        input.parse::<Token![,]>()?;
        let converter = input.parse()?;
        input.parse::<Token![,]>()?;
        let option: Ident = input.parse()?;
        if option != "sources" {
            return Err(syn::Error::new_spanned(option, "expected sources = [...]"));
        }
        input.parse::<Token![=]>()?;
        let content;
        bracketed!(content in input);
        let sources: Vec<_> = Punctuated::<LitStr, Token![,]>::parse_terminated(&content)?
            .into_iter()
            .collect();
        if sources.is_empty() {
            return Err(syn::Error::new_spanned(
                option,
                "upgrade plan requires at least one source file",
            ));
        }
        let mut revision = None;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            if !input.is_empty() {
                let option: Ident = input.parse()?;
                if option != "revision" {
                    return Err(syn::Error::new_spanned(
                        option,
                        "expected optional revision = \"...\"",
                    ));
                }
                input.parse::<Token![=]>()?;
                revision = Some(input.parse()?);
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                }
            }
        }
        if !input.is_empty() {
            return Err(input.error("unexpected upgrade plan argument"));
        }
        Ok(Self {
            source,
            target,
            converter,
            sources,
            revision,
        })
    }
}

struct Source {
    path: LitStr,
    bytes: Vec<u8>,
}

fn read_sources(base: &Path, manifest: &[LitStr]) -> syn::Result<Vec<Source>> {
    let mut seen = HashSet::new();
    manifest
        .iter()
        .map(|entry| {
            let spelling = entry.value();
            let relative = Path::new(&spelling);
            if relative.is_absolute() {
                return Err(syn::Error::new_spanned(
                    entry,
                    "upgrade source paths must be relative to CARGO_MANIFEST_DIR",
                ));
            }
            let path = base.join(relative).canonicalize().map_err(|error| {
                syn::Error::new_spanned(
                    entry,
                    format!("cannot read upgrade source `{spelling}`: {error}"),
                )
            })?;
            if !seen.insert(path.clone()) {
                return Err(syn::Error::new_spanned(
                    entry,
                    format!("duplicate upgrade source `{spelling}`"),
                ));
            }
            let bytes = std::fs::read(&path).map_err(|error| {
                syn::Error::new_spanned(
                    entry,
                    format!("cannot read upgrade source `{spelling}`: {error}"),
                )
            })?;
            // Keep the declared path for compiler dependency tracking. Resolving
            // only its canonical target would fail to track a retargeted symlink.
            let tracked_path = base.join(relative);
            let tracked_path = tracked_path.to_str().ok_or_else(|| {
                syn::Error::new_spanned(entry, "upgrade source path is not valid UTF-8")
            })?;
            Ok(Source {
                path: LitStr::new(tracked_path, entry.span()),
                bytes,
            })
        })
        .collect()
}

fn identity<'a>(
    revision: &str,
    declarations: [&str; 3],
    sources: impl ExactSizeIterator<Item = &'a [u8]>,
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(DOMAIN);
    for text in [revision, declarations[0], declarations[1], declarations[2]] {
        hash.update((text.len() as u64).to_le_bytes());
        hash.update(text.as_bytes());
    }
    hash.update((sources.len() as u64).to_le_bytes());
    for bytes in sources {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    hash.finalize().into()
}

fn fingerprint(input: &Input, sources: &[Source]) -> [u8; 32] {
    let revision = input
        .revision
        .as_ref()
        .map(LitStr::value)
        .unwrap_or_default();
    // Normalize parsed token spacing while preserving the actual selection of
    // entrypoint and contract types. These spellings do not resolve Rust aliases
    // or imports; the manifest must still include their semantic definitions.
    let source = input.source.to_token_stream().to_string();
    let target = input.target.to_token_stream().to_string();
    let converter = input.converter.to_token_stream().to_string();
    identity(
        &revision,
        [&source, &target, &converter],
        sources.iter().map(|source| source.bytes.as_slice()),
    )
}

pub(crate) fn expand(input: Input) -> syn::Result<TokenStream> {
    let base = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| {
            syn::Error::new_spanned(
                &input.source,
                "upgrade_plan! requires Cargo's CARGO_MANIFEST_DIR",
            )
        })?;
    expand_at(input, &base)
}

fn expand_at(input: Input, base: &Path) -> syn::Result<TokenStream> {
    let sources = read_sources(base, &input.sources)?;
    let digest = fingerprint(&input, &sources);
    let paths = sources.iter().map(|source| &source.path);
    let Input {
        source,
        target,
        converter,
        ..
    } = input;
    Ok(quote! {{
        // Expanding these expressions records rustc/Cargo file dependencies.
        // Unused anonymous constants create no runtime source-byte storage.
        #(const _: &[u8] = include_bytes!(#paths);)*
        ::cdk_rsx_store::module::UpgradePlan::<#source, #target>::new([#(#digest),*], #converter)
    }})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(revision: &str, sources: &[&[u8]]) -> [u8; 32] {
        identity(revision, ["A", "B", "upgrade"], sources.iter().copied())
    }

    #[test]
    fn identity_tracks_bytes_order_revision_and_file_boundaries() {
        let original = digest("", &[b"ab", b"c"]);
        // Frozen protocol fixture, independently calculated with hashlib.
        assert_eq!(
            original,
            [
                0x28, 0x95, 0x72, 0xf6, 0x6b, 0xe5, 0x2d, 0x22, 0x07, 0x3d, 0x47, 0xce, 0x6e, 0x71,
                0xc9, 0x0c, 0xfd, 0xbf, 0x7c, 0x40, 0xff, 0x0b, 0xb9, 0xd0, 0xfe, 0x0b, 0x9a, 0x23,
                0xb7, 0xc3, 0x4b, 0xca,
            ]
        );
        assert_eq!(original, digest("", &[b"ab", b"c"]));
        for changed in [
            digest("", &[b"aB", b"c"]),
            digest("", &[b"c", b"ab"]),
            digest("revision 2", &[b"ab", b"c"]),
            digest("", &[b"a", b"bc"]),
            digest("", &[b"abc"]),
            digest("", &[b"ab", b"c", b""]),
        ] {
            assert_ne!(original, changed);
        }
    }

    #[test]
    fn selected_entrypoint_and_contract_types_change_identity() {
        let sources = [Source {
            path: LitStr::new("same-file.rs", proc_macro2::Span::call_site()),
            bytes: b"fn upgrade_a() {} fn upgrade_b() {}".to_vec(),
        }];
        let digest = |invocation: &str| fingerprint(&syn::parse_str(invocation).unwrap(), &sources);
        let original = digest("A => B, upgrade_a, sources = [\"same-file.rs\"]");
        for selected in [
            "A => B, upgrade_b, sources = [\"same-file.rs\"]",
            "OtherA => B, upgrade_a, sources = [\"same-file.rs\"]",
            "A => OtherB, upgrade_a, sources = [\"same-file.rs\"]",
        ] {
            assert_ne!(original, digest(selected));
        }
        assert_ne!(
            identity("", ["A", "BC", "upgrade"], [].into_iter()),
            identity("", ["AB", "C", "upgrade"], [].into_iter())
        );
    }

    #[test]
    fn selected_tokens_normalize_spacing_but_preserve_paths() {
        let digest = |invocation: &str| fingerprint(&syn::parse_str(invocation).unwrap(), &[]);
        let original = digest("old::A<u64> => new::B, crate::upgrade, sources = [\"a.rs\"]");
        assert_eq!(
            original,
            digest("old :: A < u64 > => new :: B, crate :: upgrade, sources=[\"a.rs\"]")
        );
        assert_ne!(
            original,
            digest("old::A<u64> => new::B, other::upgrade, sources = [\"a.rs\"]")
        );
    }

    #[test]
    fn manifest_parser_accepts_types_converter_and_optional_revision() {
        for source in [
            "old::Memory => new::Memory, upgrade, sources = [\"src/lib.rs\"]",
            "A<u64> => B<u32>, crate::upgrade, sources = [\"src/lib.rs\",],",
            "A => B, upgrade, sources = [\"src/lib.rs\"], revision = \"cfg 2\",",
        ] {
            syn::parse_str::<Input>(source).unwrap();
        }
    }

    #[test]
    fn malformed_manifests_are_rejected() {
        for (source, expected) in [
            (
                "A => B, upgrade, sources = []",
                "requires at least one source file",
            ),
            (
                "A => B, upgrade, files = [\"src/lib.rs\"]",
                "expected sources",
            ),
            (
                "A => B, upgrade, sources = [\"src/lib.rs\"], config = \"a\"",
                "expected optional revision",
            ),
            (
                "A => B, upgrade, sources = [\"src/lib.rs\"], revision = \"a\", revision = \"b\"",
                "unexpected upgrade plan argument",
            ),
        ] {
            let error = match syn::parse_str::<Input>(source) {
                Ok(_) => panic!("accepted invalid manifest: {source}"),
                Err(error) => error,
            };
            assert!(error.to_string().contains(expected), "{error}");
        }
    }

    #[test]
    fn missing_duplicate_and_absolute_files_have_clear_diagnostics() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        for (files, expected) in [
            (
                vec!["src/not-a-real-upgrade-source.rs"],
                "cannot read upgrade source `src/not-a-real-upgrade-source.rs`",
            ),
            (
                vec!["src/lib.rs", "src/../src/lib.rs"],
                "duplicate upgrade source",
            ),
            (vec!["/src/lib.rs"], "must be relative"),
        ] {
            let entries: Vec<_> = files
                .iter()
                .map(|file| LitStr::new(file, proc_macro2::Span::call_site()))
                .collect();
            let error = match read_sources(base, &entries) {
                Ok(_) => panic!("accepted invalid source files: {files:?}"),
                Err(error) => error,
            };
            assert!(error.to_string().contains(expected), "{error}");
        }
    }

    #[test]
    fn expansion_has_literal_digest_and_dependencies_without_runtime_hashing() {
        let input =
            syn::parse_str("A => B, upgrade, sources = [\"src/lib.rs\", \"src/upgrade_plan.rs\"]")
                .unwrap();
        let output = expand_at(input, Path::new(env!("CARGO_MANIFEST_DIR")))
            .unwrap()
            .to_string();
        assert_eq!(output.matches("const _ : & [u8]").count(), 2);
        assert_eq!(output.matches("include_bytes !").count(), 2);
        assert!(output.contains("UpgradePlan :: < A , B > :: new (["));
        assert!(!output.contains("Sha256"));
        assert!(!output.contains("hash"));
        assert!(!output.contains("revision"));
        assert!(!output.contains("Derive a name-identified storage contract"));
    }

    #[test]
    fn path_spellings_do_not_enter_identity() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        let read = |path| {
            read_sources(base, &[LitStr::new(path, proc_macro2::Span::call_site())]).unwrap()
        };
        let first = read("src/lib.rs");
        let second = read("src/../src/lib.rs");
        assert_eq!(
            identity(
                "",
                ["A", "B", "upgrade"],
                first.iter().map(|source| source.bytes.as_slice())
            ),
            identity(
                "",
                ["A", "B", "upgrade"],
                second.iter().map(|source| source.bytes.as_slice())
            )
        );
    }
}
