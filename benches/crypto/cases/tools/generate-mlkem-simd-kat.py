#!/usr/bin/env python3
"""Freeze compact official NIST ML-KEM inputs and full-output SHA-256 commitments.

No candidate Rust arithmetic is used. Every commitment comes directly from the
pinned published vector output. Python SHAKE256 independently verifies that each
selected corrupt ciphertext's published output is exactly FIPS203 J(z || c).
"""
from pathlib import Path
import argparse
import hashlib
import json

ROOT = Path(__file__).resolve().parents[4]
VECTORS = ROOT / "cdk-rsx/ver1/crates/crypto/mlkem/tests/vectors"
DEST = Path(__file__).resolve().parents[1] / "src/mlkem_simd"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    documents = {name: json.loads((VECTORS / f"{name}.json").read_text())
                 for name in ("keygen", "encap-decap")}
    provenance = json.loads((ROOT / "cdk-rsx/ver1/crates/crypto/mlkem/PROVENANCE.json").read_text())
    all_bytes = bytearray()
    selected = []
    for parameter, public_len, secret_len, ciphertext_len in [(512, 800, 1632, 768), (768, 1184, 2400, 1088)]:
        name = f"ML-KEM-{parameter}"
        kg_group = next(g for g in documents["keygen"]["testGroups"] if g["parameterSet"] == name)
        enc_group = next(g for g in documents["encap-decap"]["testGroups"] if g["parameterSet"] == name and g["function"] == "encapsulation")
        dec_group = next(g for g in documents["encap-decap"]["testGroups"] if g["parameterSet"] == name and g["function"] == "decapsulation")
        kg = kg_group["tests"][0]
        enc = enc_group["tests"][0]
        valid = next(t for t in dec_group["tests"] if t["reason"] == "no modification")
        invalid = next(t for t in dec_group["tests"] if t["reason"] == "modify ciphertext")
        decode = lambda record, key: bytes.fromhex(record[key])
        dk = decode(dec_group, "dk")
        assert len(dk) == secret_len
        assert hashlib.sha3_256(dk[384 * (parameter // 256): -64]).digest() == dk[-64:-32]
        assert hashlib.shake_256(dk[-32:] + decode(invalid, "c")).digest(32) == decode(invalid, "k")
        assert hashlib.shake_256(dk[-32:] + decode(valid, "c")).digest(32) != decode(valid, "k")
        fields = [
            ("keygen.d", decode(kg, "d")),
            ("keygen.z", decode(kg, "z")),
            ("keygen.public.sha256", hashlib.sha256(decode(kg, "ek")).digest()),
            ("keygen.secret.sha256", hashlib.sha256(decode(kg, "dk")).digest()),
            ("encapsulation.public", decode(enc, "ek")),
            ("encapsulation.m", decode(enc, "m")),
            ("encapsulation.ciphertext.sha256", hashlib.sha256(decode(enc, "c")).digest()),
            ("encapsulation.shared.sha256", hashlib.sha256(decode(enc, "k")).digest()),
            ("decapsulation.secret", dk),
            ("decapsulation.valid.ciphertext", decode(valid, "c")),
            ("decapsulation.valid.shared.sha256", hashlib.sha256(decode(valid, "k")).digest()),
            ("decapsulation.invalid.ciphertext", decode(invalid, "c")),
            ("decapsulation.invalid.shared.sha256", hashlib.sha256(decode(invalid, "k")).digest()),
        ]
        assert len(decode(kg, "ek")) == len(decode(enc, "ek")) == public_len
        assert len(decode(kg, "dk")) == secret_len
        assert all(len(decode(x, "c")) == ciphertext_len for x in (enc, valid, invalid))
        start = len(all_bytes)
        segments = []
        for label, value in fields:
            segment = {"field": label, "offset": len(all_bytes), "bytes": len(value), "segment_sha256": hashlib.sha256(value).hexdigest()}
            if label.endswith(".sha256"):
                segment["expected_output_sha256"] = value.hex()
            segments.append(segment)
            all_bytes.extend(value)
        assert len(all_bytes) - start == public_len + secret_len + 2 * ciphertext_len + 288
        selected.append({"parameter": name, "offset": start, "bytes": len(all_bytes) - start,
                         "cases": {"keygen": {"tgId": kg_group["tgId"], "tcId": kg["tcId"]},
                                   "encapsulation": {"tgId": enc_group["tgId"], "tcId": enc["tcId"]},
                                   "valid_decapsulation": {"tgId": dec_group["tgId"], "tcId": valid["tcId"], "reason": valid["reason"]},
                                   "implicit_rejection": {"tgId": dec_group["tgId"], "tcId": invalid["tcId"], "reason": invalid["reason"]}},
                         "rejection_independent_check": "Python hashlib.shake_256(dk[-32:] || c).digest(32) equals every published rejection-key byte",
                         "segments": segments})
    assert len(all_bytes) == 10304
    metadata = {"format": "official ML-KEM input slices and full-output SHA256 commitments",
                "static_payload_bytes": len(all_bytes), "payload_sha256": hashlib.sha256(all_bytes).hexdigest(),
                "generator": "benches/crypto/cases/tools/generate-mlkem-simd-kat.py",
                "generation_uses_candidate_arithmetic": False,
                "upstream_sources": {name: {"local_file": f"cdk-rsx/ver1/crates/crypto/mlkem/tests/vectors/{name}.json",
                                            "local_sha256": hashlib.sha256((VECTORS / f"{name}.json").read_bytes()).hexdigest(),
                                            "vector_metadata": {key: documents[name][key] for key in ("algorithm", "mode", "revision", "vsId", "isSample")},
                                            "published_provenance": provenance["files"][f"tests/vectors/{name}.json"]} for name in documents},
                "parameters": selected,
                "runtime_scope": "before ordinary fixture preparation; raw and expanded complete outputs; no measured run, client or public wire changes",
                "commitment_semantics": "SHA256 covers every byte of each complete public key, secret key, ciphertext and shared key; equality compares all32 digest bytes. This is cryptographic full-output commitment verification, not a stored byte-for-byte expected-output array."}
    outputs = {DEST / "kat.bin": bytes(all_bytes),
               DEST / "KAT-PROVENANCE.json": (json.dumps(metadata, indent=2) + "\n").encode()}
    for path, output in outputs.items():
        if args.check:
            assert path.read_bytes() == output, f"stale generated KAT: {path}"
        else:
            path.write_bytes(output)
    print(json.dumps({"result": "PASS", "static_payload_bytes": len(all_bytes), "payload_sha256": metadata["payload_sha256"],
                      "cases": {x["parameter"]: x["cases"] for x in selected}}))


if __name__ == "__main__":
    main()
