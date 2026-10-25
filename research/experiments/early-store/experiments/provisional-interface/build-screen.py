#!/usr/bin/env python3
"""Build an unqualified Wasm performance screen using a reviewed frozen interface."""
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess

SDK = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("screen_build_app", SDK / "tools/build-app.py")
builder = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(builder)
SUFFIXES = ("wasm", "did", "memory.json", "inspect.json", "toolchain.txt", "build.json")
SERIALIZER_INPUTS = (
    "crates/cdk-rsx-macros/src/export.rs",
    "crates/cdk-rsx-macros/src/root.rs",
    "crates/cdk-rsx/src/interface.rs",
)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


class FrozenInterface:
    """A reviewed file list, never an inferred proof of Candid type equality."""

    def __init__(self, manifest, source_root):
        self.path = Path(manifest).resolve(strict=True)
        self.manifest_sha = sha(self.path)
        self.source_root = Path(source_root).resolve(strict=True)
        self.data = json.loads(self.path.read_text())
        if self.data.get("format") != 1:
            raise ValueError("frozen interface manifest format must be 1")
        control = self.data["control"]
        self.control = (self.path.parent / control["directory"]).resolve(strict=True)
        self.name = control["name"]
        if not self.name or Path(self.name).name != self.name or self.name in (".", ".."):
            raise ValueError("control name must be a filename stem")
        self.control_hashes = {self.control / f"{self.name}.{suffix}": digest
                               for suffix, digest in control["hashes"].items()}
        required = {self.control / f"{self.name}.{suffix}" for suffix in (*SUFFIXES, "SHA256SUMS")}
        if set(self.control_hashes) != required:
            raise ValueError("control requires all six canonical artifacts and SHA256SUMS hashes")
        self.inputs = {}
        for relative, digest in self.data["inputs"].items():
            path = (self.source_root / relative).resolve(strict=True)
            if Path(relative).is_absolute() or not path.is_relative_to(self.source_root):
                raise ValueError("frozen inputs must remain inside source root")
            self.inputs[path] = digest
        self._verify_files()
        self.control_build = json.loads((self.control / f"{self.name}.build.json").read_text())
        if self.control_build.get("candid_source") != "root::candid() from the application's native rlib":
            raise ValueError("control must come from a canonical native interface build")
        expected_sums = "".join(f"{self.control_hashes[self.control / f'{self.name}.{suffix}']}  {self.name}.{suffix}\n"
                                for suffix in SUFFIXES)
        if (self.control / f"{self.name}.SHA256SUMS").read_text() != expected_sums:
            raise ValueError("control canonical completion marker does not match artifact set")
        self.did = (self.control / f"{self.name}.did").read_bytes()

    def _verify_files(self):
        if sha(self.path) != self.manifest_sha:
            raise ValueError("frozen interface manifest changed during build")
        for files in (self.control_hashes, self.inputs):
            for path, digest in files.items():
                if sha(path) != digest:
                    raise ValueError(f"frozen interface input changed: {path}")

    def validate(self, package, library, metadata, feature_options, args):
        self._verify_files()
        if not args.locked:
            raise ValueError("provisional screens require --locked")
        if Path(args.out_dir).resolve() == self.control:
            raise ValueError("screen output must not overwrite the qualified control")
        if (package["name"], library["name"]) != (self.control_build["package"], self.control_build["library"]):
            raise ValueError("candidate package/library differs from frozen control")
        if feature_options != self.control_build["feature_options"]:
            raise ValueError("candidate feature selection differs from frozen control")
        required = {
            Path(args.manifest_path).resolve(), Path(package["manifest_path"]).resolve(),
            Path(metadata["workspace_root"]).resolve() / "Cargo.lock",
            *(builder.SDK / relative for relative in SERIALIZER_INPUTS),
        }
        missing = required - self.inputs.keys()
        if missing:
            raise ValueError(f"manifest omits required Cargo/serializer input: {sorted(map(str, missing))}")

    def verify(self, features):
        self._verify_files()
        if features != self.control_build["features"]:
            raise ValueError("resolved Wasm features differ from frozen control")

    def receipt(self):
        return {"manifest": str(self.path), "manifest_sha256": self.manifest_sha,
                "source_root": str(self.source_root), "inputs": self.data["inputs"],
                "control": self.data["control"],
                "scope": "Reviewed frozen inputs; export names/modes do not prove Candid type equality."}


def main():
    parser = builder.argument_parser()
    parser.description = __doc__
    parser.add_argument("--frozen-interface", required=True, help="reviewed control artifact and frozen source hashes")
    parser.add_argument("--source-root", required=True, help="candidate root for the reviewed relative input paths")
    args = parser.parse_args()
    try:
        frozen = FrozenInterface(args.frozen_interface, args.source_root)
        builder.build(args, _screen_interface=frozen)
    except (ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"provisional-screen: {error}\n")
    except KeyboardInterrupt:
        parser.exit(130, "provisional-screen: interrupted\n")


if __name__ == "__main__":
    main()
