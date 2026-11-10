"""Synthetic tool settings for unit tests; no verifier is installed or executed."""

def synthetic_kani_environment(kani):
    """Supply the immutable installation boundary to component report fixtures.

    Kani's own environment and installation checks retain their independent
    positive/negative tests. Component tests exercise their real declarations,
    source admission and receipt checks with these deliberately synthetic inputs.
    """
    return {
        "KANI_HOME": str(kani.TEMP / kani.PIN["home_dir"]),
        "RUSTUP_HOME": str(kani.TEMP / "rustup"),
        "RUSTUP_AUTO_INSTALL": "0",
        "RUSTC": str(kani.KANI / "toolchain/bin/rustc"),
        "CARGO": str(kani.KANI / "toolchain/bin/cargo"),
        "RUSTUP_TOOLCHAIN": kani.PIN["rust_toolchain"],
        "PYTHONDONTWRITEBYTECODE": "1",
        "PATH": str(kani.KANI / "toolchain/bin") + ":/usr/bin:/bin",
    }
