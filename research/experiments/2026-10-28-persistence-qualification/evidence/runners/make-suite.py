#!/usr/bin/env python3
"""Write this campaign's exact qualification suite after all fixtures complete.

This script reads and hashes existing artifacts/tools only. It does not build,
run gates, start PocketIC, or approve aliases. Existing suite files are immutable;
use --output with a fresh filename when deliberately replacing a suite.
"""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import shutil
import sys

PRIMARY = Path("/srv/shared/code/newstack")
DEFAULT_CAMPAIGN = Path("/dev/shm/newstack-compat-qualification-20261028")
DEFAULT_SERVER = Path("/dev/shm/newstack-schnorr-radix-r4-20261027/frozen/pocket-ic")
SERVER_SHA256 = "6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--campaign", type=Path, default=DEFAULT_CAMPAIGN)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--pocket-ic", type=Path, default=DEFAULT_SERVER)
    args = parser.parse_args()
    campaign = args.campaign.resolve(strict=True)
    output = (args.output or campaign / "suite.json").resolve()
    if output.exists():
        raise ValueError(f"suite already exists: {output}")
    if os.environ.get("RRT_PIC_SERVER_URL"):
        raise ValueError("unset RRT_PIC_SERVER_URL: qualification must run the pinned local server")

    tools = PRIMARY / "cdk-rsx/ver1/tools"
    sys.path.insert(0, str(tools))
    specification = importlib.util.spec_from_file_location("qualify_compat", tools / "qualify-compat.py")
    qualifier = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(qualifier)

    manifests = {role: campaign / "artifacts" / role / "composition.manifest.json"
                 for role in ("baseline", "unqualified", "layout", "meaning", "trap")}
    artifacts = {role: qualifier.artifact_manifest(path, candidate=role not in ("baseline", "unqualified"))
                 for role, path in manifests.items()}
    plan_path = campaign / "plan/plan.json"
    planned = qualifier.load_plan(plan_path)
    if planned["baseline"] != artifacts["baseline"] or planned["candidate"] != artifacts["unqualified"]:
        raise ValueError("plan does not bind this campaign's exact baseline and unqualified builds")

    python = Path(sys.executable).resolve(strict=True)
    node_name = shutil.which("node")
    if node_name is None:
        raise ValueError("Node executable unavailable")
    node = Path(node_name).resolve(strict=True)
    server = qualifier.record(args.pocket_ic)
    if server["sha256"] != SERVER_SHA256:
        raise ValueError("PocketIC binary differs from the frozen campaign server")

    pocketic = PRIMARY / "tests/pocketic"
    native_runner = pocketic / "compatibility-native.py"
    ic_runner = pocketic / "compatibility-lifecycle.mjs"
    sdks = {role: campaign / role / "cdk-rsx" for role in ("baseline", "candidate")}
    candidate_builder = sdks["candidate"] / "ver1/tools/build-app.py"
    candidate_helper = candidate_builder.with_name("compatibility.py")
    inputs = {Path(__file__).resolve(), python, node, Path(server["path"]),
              native_runner, ic_runner, pocketic / "verify-build.mjs", pocketic / "session.mjs",
              pocketic / "strict-tick.mjs", pocketic / "wire-client.mjs",
              pocketic / "package.json", pocketic / "package-lock.json",
              PRIMARY / "cdk-rsx/ver1/crates/cdk-rsx-ic-wire/src/typescript/runtime.mjs",
              candidate_builder, candidate_helper}
    # Pin the installed module/helper closure, not merely npm's lock metadata.
    modules = pocketic / "node_modules"
    if not (modules / "@dfinity/pic/package.json").is_file():
        raise ValueError("the recorded PocketIC client dependency installation is missing")
    inputs.update(path for path in modules.rglob("*") if path.is_file())
    for role, sdk_role in (("baseline", "baseline"), ("unqualified", "candidate")):
        receipt = qualifier.load_document(manifests[role])
        compiler = Path(receipt["canonicalBuild"]["compiler_path"]).resolve(strict=True)
        inputs.update((compiler, compiler.with_name("cargo"), compiler.with_name("rustdoc")))
        cargo_manifest = (sdks[sdk_role] / "ver1/Cargo.toml").resolve(strict=True)
        source_paths = {Path(row["path"]).resolve() for row in receipt["sources"]}
        if cargo_manifest not in source_paths:
            raise ValueError(f"native {role} gate SDK is outside its frozen source receipt")

    entries = {str(path.resolve(strict=True)): qualifier.record(path) for path in sorted(inputs)}
    native = [{"name": f"{role}-sdk-native-and-tooling", "role": role,
               "contract": "Use the build's recorded compiler and frozen SDK; run full SDK native tests, "
                           "compatibility helper tests and qualification coordinator tests.",
               "argv": [str(python), str(native_runner), "--build-manifest", "{" + role + "_manifest}",
                        "--cargo-manifest", str(sdks[role] / "ver1/Cargo.toml")]}
              for role in ("baseline", "candidate")]
    suite = {
        "format": "cdk-rsx-compat-suite-v1",
        "cwd": str(pocketic),
        "inputs": [entries[key] for key in sorted(entries)],
        "server": server,
        "candidate_build": [str(python), str(candidate_builder), "--manifest-path",
                            str(campaign / "candidate/tests/Cargo.toml"), "--package",
                            "engine-composition-probe-canister", "--name", "composition", "--out-dir",
                            "{output}/candidate", "--offline", "--locked", "--compatibility-candidate", "{aliases}"],
        "candidate_manifest": "{output}/candidate/composition.manifest.json",
        "native": native,
        "ic": [{"name": "mixed-engine-populated-old-new-old-keep-and-rollback",
                "contract": "Populate old Minima/Hylix/Store state; reject unqualified/layout/meaning changes; "
                            "KEEP into new code, make new writes, verify update/restoration trap rollback, "
                            "KEEP back into old code, make old writes and KEEP forward again. "
                            "Compare retained values and exact stable bytes with the pinned PocketIC binary.",
                "argv": [str(node), str(ic_runner), "--baseline={baseline_wasm}", "--candidate={candidate_wasm}",
                         *[f"--{role}={artifacts[role]['wasm']['path']}"
                           for role in ("layout", "meaning", "unqualified", "trap")],
                         "--result={result}", f"--pocket-ic={server['path']}"]}],
        "artifacts": {role: str(manifests[role]) for role in ("layout", "meaning", "unqualified", "trap")},
    }
    # Validate all obligations without executing commands or creating a run dir.
    qualifier.suite_gates(suite)
    qualifier.canonical_builder(suite["candidate_build"], list(entries.values()))
    for artifact in artifacts.values():
        qualifier.source_guard(artifact["sources"])
    for role in ("layout", "meaning", "trap"):
        if artifacts[role]["configuration"] != artifacts["baseline"]["configuration"]:
            raise ValueError(f"{role} fixture changed package, features, target or geometry")
        expected = {scope: row["identity"] for scope, row in qualifier.by_scope(artifacts["baseline"]["policies"]).items()}
        actual = {scope: row["identity"] for scope, row in qualifier.by_scope(artifacts[role]["policies"]).items()}
        if actual != expected:
            raise ValueError(f"{role} fixture must use the qualified baseline SDK identities")
    output.parent.mkdir(parents=True, exist_ok=True)
    # The coordinator additionally binds this final suite file in its own guard.
    qualifier.write_new(output, suite)
    print(json.dumps({"suite": str(output), "inputs": len(entries), "server_sha256": server["sha256"]}, sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError) as error:
        print(f"suite generation rejected: {error}", file=sys.stderr)
        sys.exit(1)
