#!/usr/bin/env python3
"""Independent package-policy audit from a canonical source archive or checkout."""
import argparse
import base64
import gzip
import hashlib
import json
from pathlib import Path

DOMAIN = b"cdk-rsx-package-source-policy-v1\0"
PACKAGE = "ver1/crates/cdk-rsx-graph-nyxus/"
MACRO = "ver1/crates/cdk-rsx-source-policy/"
SDK = Path(__file__).resolve().parents[2] / "cdk-rsx"

def inputs(root, archive):
    package, macro = PACKAGE, MACRO
    if archive:
        payload = json.loads(gzip.decompress(archive.read_bytes()))
        assert payload["format"] == "cdk-rsx-exact-source-v1"
        records = {row["path"]: row for row in payload["files"]}
        manifests = [name for name in records
                     if Path(name).parts[-4:] == ("ver1", "crates", "cdk-rsx-graph-nyxus", "Cargo.toml")]
        assert len(manifests) == 1, "Expected one archived package source root"
        prefix = manifests[0][:-len(PACKAGE+"Cargo.toml")]
        package, macro = prefix+PACKAGE, prefix+MACRO
        selected = {name: base64.b64decode(row["contents_base64"], validate=True)
                    for name, row in records.items()
                    if (name.startswith(package+"src/") and name.endswith(".rs"))
                    or name in (package+"Cargo.toml", macro+"Cargo.toml", macro+"src/lib.rs")}
        for name, raw in selected.items():
            assert records[name]["sha256"] == hashlib.sha256(raw).hexdigest()
            assert records[name]["bytes"] == len(raw)
    else:
        names = [PACKAGE+"Cargo.toml", MACRO+"Cargo.toml", MACRO+"src/lib.rs"]
        names += [str(path.relative_to(root)) for path in (root/PACKAGE/"src").rglob("*.rs")]
        selected = {name: (root/name).read_bytes() for name in names}
    return {("package/"+name[len(package):] if name.startswith(package)
             else "implementation/"+name[len(macro):]): raw
            for name, raw in selected.items()}

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--root",type=Path,default=SDK)
    parser.add_argument("--archive",type=Path)
    parser.add_argument("--out",type=Path)
    parser.add_argument("--result",type=Path)
    args=parser.parse_args()
    values=inputs(args.root.resolve(),args.archive)
    assert "package/Cargo.toml" in values and "package/src/lib.rs" in values
    digest=hashlib.sha256(DOMAIN)
    for name,raw in sorted(values.items()):
        encoded=name.encode()
        digest.update(len(encoded).to_bytes(8,"little")); digest.update(encoded)
        digest.update(len(raw).to_bytes(8,"little")); digest.update(raw)
    expected=digest.hexdigest()
    if args.result:
        result=json.loads(args.result.read_text()); assert result["policy"]==expected
    record={"independent_digest_hex":expected,"archive":str(args.archive) if args.archive else None,
            "files":{name:{"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()} for name,raw in sorted(values.items())},
            "guest_checked":bool(args.result),"scope":"Complete recursive package src/**/*.rs, package manifest, and policy macro manifest/source; length-framed independent SHA256. Actual guest bytes checked separately by runner."}
    if args.out: args.out.write_text(json.dumps(record,indent=2)+"\n")
    print(expected)

if __name__=="__main__": main()
