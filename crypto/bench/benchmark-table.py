#!/usr/bin/env python3
"""Render the maintained crypto table from explicit, immutable result inputs.

Only the explicit runner formats named by the CLI are accepted. Do not discover a
"latest" directory, pool different runs, substitute setup costs, or extrapolate
to 100 operations. Stdlib only; test with unittest discovery in crypto/bench.
"""
from __future__ import annotations

import argparse
import base64
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from decimal import Decimal, ROUND_HALF_UP
import hashlib
import json
from pathlib import Path
import re
import shlex
import sys


CATEGORIES = (
    "Signatures: ECDSA, Schnorr, Ed25519 and RSA",
    "Symmetric: AEAD, stream ciphers and MACs",
    "Hashes, HMAC and KDFs",
    "Curves, DHKEM, HPKE and ML-KEM",
    "Experimental formats and batch algorithms",
    "Post-quantum: LightSABER and SABER",
)


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def uint(value, name):
    if isinstance(value, bool) or not re.fullmatch(r"[0-9]+", str(value)):
        raise ValueError(f"{name}: expected a nonnegative integer, got {value!r}")
    return int(value)


def optional_uint(value, name):
    return None if value is None else uint(value, name)


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def category(case):
    if case.startswith(("lightsaber-", "saber-")):
        return CATEGORIES[5]
    if case.startswith(("batch.", "fourq.", "secp256k1.experimental.", "hss-positive-only/")):
        return CATEGORIES[4]
    if case.startswith(("secp256k1.", "ed25519.", "rsa3072.", "fresh-ecdsa/", "fresh-schnorr/", "hss-matched/")):
        return CATEGORIES[0]
    if case.startswith(("sha", "blake", "hmac-", "hkdf-", "user-key.", "ascon-hash", "ascon-xof", "ascon-cxof")):
        return CATEGORIES[2]
    if case.startswith(("x25519.", "dhkem.", "hpke.", "mlkem")):
        return CATEGORIES[3]
    if case.startswith(("aes", "chacha", "xchacha", "hchacha", "poly1305", "ghash", "polyval", "ascon-", "symmetric-", "fresh-symmetric/")):
        return CATEGORIES[1]
    raise ValueError(f"unclassified case {case!r}; add an explicit category")


def boundary(case, description):
    """Conservative reading of the recorded case contract, not context=warm."""
    # These descriptions name a prepared object or explicitly deny a cache;
    # their adapters nevertheless construct it from raw inputs inside run.
    if case in {"ghash-blocks-prepared64-fresh", "polyval-blocks-prepared64-fresh",
                "dhkem.x25519.recipient.import", "secp256k1.ecdsa.fresh-hint-direct-decode-once"}:
        return "STAGED / raw"
    if case.startswith(("hkdf-sha256-user-key-", "user-key.")):
        return "STAGED / in-call"
    if case.startswith(("fresh-ecdsa/", "fresh-schnorr/", "fresh-symmetric/")):
        return "FULL request"
    if case.startswith("hss-positive-only/"):
        return "FULL / research aggregate"
    if case.startswith("hss-matched/"):
        return "FULL / ordinary control"
    if re.search(r"fresh-call|within-call|same-call|in-call|bulk-key|bulk-prk|bulk-salt", case):
        return "STAGED / in-call"
    prior = {
        "poly1305-verify", "poly1305-wide-verify", "hpke.base.single.seal",
        "hpke.exported-aead.seal", "hpke.exported-aead.open",
        "x25519.dh.one-local-key.scalar-cohort", "x25519.dh.batch-inversion-experimental",
    }
    if case in prior or (case.endswith("-records") and category(case) == CATEGORIES[1]):
        return "PRIOR-CALL context"
    if case in {"dhkem.x25519.encap", "dhkem.x25519.decap.cold", "hpke.base.receiver.setup.cold", "hchacha20"}:
        return "STAGED / raw"
    text = description.lower()
    if (re.search(r"prepared|retained|staged|cached|established (?:sender|receiver|context)|setup excluded|prior-setup|reused.*validated", text)
            or re.search(r"\.prepared(?:\.|$)|\.cached|\.session\.|-prepared(?:-|$)|-reused$|\.verify-native", case)
            or case == "ed25519.verify.batch-prime-order"):
        return "PRIOR-CALL context"
    # Some older contracts stage recipient/info contexts without saying so in
    # the case name. Be explicit instead of calling these fully fresh setups.
    if case.startswith("hpke.") or case in {"dhkem.x25519.encap", "dhkem.x25519.decap.cached"}:
        return "STAGED / inspect"
    return "STAGED / raw"


@dataclass
class Evidence:
    kind: str
    directory: Path
    files: dict = field(default_factory=dict)
    artifact: dict = field(default_factory=dict)
    host: dict = field(default_factory=dict)
    descriptions: dict = field(default_factory=dict)
    planned: list = field(default_factory=list)
    captured: int = 0
    status: str = "rows-only; run incomplete"
    input_paths: set = field(default_factory=set)
    summary: dict = field(default_factory=dict)
    scope: str = ""

    @property
    def wasm(self):
        return self.artifact["wasmSha256"]


@dataclass
class Row:
    evidence: Evidence
    case: str
    params: dict
    status: str
    samples: list = field(default_factory=list)
    reason: str = ""
    role: str = "primary"

    def identity(self):
        # Path identifies an actual run. Never average separate result dirs.
        return (str(self.evidence.directory), self.case, canonical(self.params), self.role, self.status)

    def payload(self):
        return canonical((self.status, self.samples, self.reason))

    @property
    def count(self):
        return self.params["batch"]


def check_module(endpoint, evidence):
    if endpoint.get("moduleHash", evidence.wasm) != evidence.wasm:
        raise ValueError(f"{evidence.directory}: sample module hash differs from artifact")
    disposition = endpoint.get("disposition", {})
    if disposition and disposition.get("state") != "committed":
        raise ValueError("successful sample has no committed disposition")
    accounting = endpoint.get("executionAccounting", {})
    if accounting and uint(accounting["committedMessageInstructions"], "committed instructions") != uint(endpoint["instructions"], "instructions"):
        raise ValueError("endpoint and committed-message instruction totals differ")


def metrics(sample, endpoint, evidence):
    check_module(endpoint, evidence)
    return {
        "sample": uint(sample.get("sample", 0), "sample index"),
        "whole": uint(endpoint["instructions"], "whole instructions"),
        "body": optional_uint(sample.get("reply", {}).get("body_instructions"), "body instructions"),
        "pages": optional_uint(endpoint.get("heapPageInstructions"), "heap page instructions"),
        "request_bytes": optional_uint(sample.get("requestBytes", endpoint.get("requestBytes")), "request bytes"),
        "trace": endpoint.get("tracePath", ""),
    }


def distinct_samples(samples):
    result = {}
    for sample in samples:
        index = sample["sample"]
        if index in result and result[index] != sample:
            raise ValueError(f"conflicting duplicate sample index {index}")
        result.setdefault(index, sample)
    return [result[index] for index in sorted(result)]


def staged_rows(raw, evidence):
    p = dict(raw["row"])
    p.pop("label", None)
    case = p.pop("case_id")
    p["batch"] = uint(p["batch"], "batch")
    p["message_len"] = uint(p["message_len"], "message length")
    if not p["batch"]:
        raise ValueError("batch must be positive")
    category(case)
    status = raw["status"]
    if status != "measured":
        setup = raw.get("setup", {})
        error = raw.get("error") or setup.get("error") or setup.get("reply", {}).get("error") or status
        # Setup rejection charges are not algorithm execution costs.
        return [Row(evidence, case, p, status, reason=str(error))]
    samples = raw.get("samples", [])
    if not samples:
        raise ValueError(f"{case}: measured row has no samples")
    normalized = []
    for sample in samples:
        reply = sample.get("reply", {})
        if not sample.get("ok") or not reply.get("ok"):
            raise ValueError(f"{case}: measured row contains a failed sample")
        count = uint(reply["batch"], "reply batch")
        group = uint(reply["group_len"], "group length")
        iterations = uint(reply["iterations"], "iterations")
        if count != p["batch"] or not group or iterations * group != count:
            raise ValueError(f"{case}: logical operation count does not match actual grouped work")
        if "checksums" in reply and len(reply["checksums"]) != iterations:
            raise ValueError(f"{case}: checksum invocation count differs")
        value = metrics(sample, sample["endpoint"], evidence)
        fraction = sample.get("endpointPerOperation")
        if fraction and (uint(fraction["denominator"], "per-op denominator") != count
                         or uint(fraction["numerator"], "per-op numerator") != value["whole"]):
            raise ValueError(f"{case}: recorded per-operation fraction is inconsistent")
        normalized.append(value)
    return [Row(evidence, case, p, "measured", distinct_samples(normalized))]


def fresh_rows(raw, evidence):
    count = uint(raw["logicalOperations"], "logical operations")
    if not count:
        raise ValueError("logical operation count must be positive")
    case = "fresh-ecdsa/" + raw["backend"]
    base = {k: v for k, v in raw.items() if k in ("population", "encoding", "hintMode", "backendId")}
    base.update(batch=count, digest_bytes=32, corpus=evidence.host.get("corpusSha256", "not recorded"))
    result = []
    patterns = defaultdict(list)
    for sample in raw.get("samples", []):
        reply = sample.get("reply", {})
        if not reply.get("ok"):
            p = dict(base, pattern=sample.get("pattern", "unknown"))
            result.append(Row(evidence, case, p, "measurement-failed", reason=str(reply.get("error", "failed reply"))))
            continue
        if uint(reply["logical_operations"], "reply logical operations") != count:
            raise ValueError("full-request ECDSA operation count mismatch")
        if "verified" in reply and len(reply["verified"]) != count:
            raise ValueError("full-request ECDSA verdict count mismatch")
        request_bytes = optional_uint(sample.get("requestBytes", raw.get("requestBytes")), "request bytes")
        patterns[(sample["pattern"], request_bytes)].append(metrics(sample, sample, evidence))
    for (pattern, request_bytes), samples in patterns.items():
        result.append(Row(evidence, case, dict(base, pattern=pattern, request_bytes=request_bytes), "measured", distinct_samples(samples)))
    for key, role in (("control", "control"), ("wrongHints", "wrong-hint diagnostic")):
        sample = raw.get(key)
        if sample:
            p = dict(base, pattern=role, request_bytes=optional_uint(sample.get("requestBytes"), "request bytes"))
            if not sample.get("reply", {}).get("ok"):
                result.append(Row(evidence, case, p, "measurement-failed", reason=str(sample.get("reply", {}).get("error", "failed reply")), role=role))
            else:
                result.append(Row(evidence, case, p, "measured", [metrics(sample, sample, evidence)], role=role))
    return result


def required(obj, fields, label):
    missing = set(fields) - obj.keys()
    if missing:
        raise ValueError(f"{label}: missing required fields {sorted(missing)}")


def byte_values(value, count, label):
    # The runners serialize Uint8Array as indexed JSON objects; ordinary byte
    # arrays also occur in test/native receipts. Neither is an opaque blob.
    if isinstance(value, dict) and set(value) == {str(i) for i in range(count)}:
        value = [value[str(i)] for i in range(count)]
    if not isinstance(value, list) or len(value) != count or any(uint(v, label) > 255 for v in value):
        raise ValueError(f"{label}: byte count mismatch")
    return value


def full_metrics(sample, body, count, fraction_name, evidence):
    required(sample, ("instructions", "heapPageInstructions", "requestBytes", "requestSha256"), "full-request sample")
    value = metrics(sample, sample, evidence)
    value["body"] = uint(body, "body instructions")
    for source, target in (("requestSha256", "request_sha256"), ("responseSha256", "response_sha256")):
        if source in sample:
            if not re.fullmatch(r"[0-9a-f]{64}", sample[source]):
                raise ValueError(f"invalid {source}")
            value[target] = sample[source]
    for source, target in (("requestPath", "request_path"), ("responsePath", "response_path")):
        if source in sample:
            value[target] = sample[source]
    if "responseBytes" in sample:
        value["response_bytes"] = uint(sample["responseBytes"], "response bytes")
    fraction = sample.get(fraction_name)
    if fraction and (uint(fraction["denominator"], "per-record denominator") != count
                     or uint(fraction["numerator"], "per-record numerator") != value["whole"]):
        raise ValueError("full-request per-record fraction mismatch")
    return value


def request_rows(raw, evidence, case, base, entries, validate):
    """Group an explicitly selected runner schema, never infer one from keys."""
    grouped, result = defaultdict(list), []
    for sample, pattern, control, role in entries:
        body, work = validate(sample["reply"], pattern, control)
        params = dict(base, pattern="control" if control else pattern, reportedCryptoWork=work)
        if body is None:
            result.append(Row(evidence, case, params, "measurement-failed", reason=work["error"], role=role))
            continue
        metric = full_metrics(sample, body, base["batch"],
                              "perActualSignature" if evidence.kind == "fresh-schnorr" else "perActualRecord", evidence)
        params.update(request_bytes=metric["request_bytes"])
        if "response_bytes" in metric:
            params["responseBytes"] = metric["response_bytes"]
        grouped[(canonical(params), role)].append(metric)
    for (params, role), samples in grouped.items():
        result.append(Row(evidence, case, json.loads(params), "measured", distinct_samples(samples), role=role))
    return result


def fresh_schnorr_rows(raw, evidence):
    required(raw, ("logicalOperations", "messageBytes", "population", "backend", "backendId", "hintMode", "samples"), "Schnorr row")
    backends = {"individual": 0, "pippenger-w5": 1, "jacobian-w6": 2, "jacobian-w7": 3,
                "jacobian-glv-w7": 4, "jacobian-glv-w8": 5,
                "simd-jacobian-glv-w7": 6, "simd-jacobian-glv-w8": 7,
                "simd-jacobian-w6": 8}
    count, backend = uint(raw["logicalOperations"], "Schnorr count"), uint(raw["backendId"], "Schnorr backend")
    if not 1 <= count <= 500 or backends.get(raw["backend"]) != backend or raw["messageBytes"] != 32:
        raise ValueError("unsupported full-request Schnorr count/backend/message width")
    if raw["population"] not in ("many-keys-distinct", "one-key-distinct", "same-tuple") or raw["hintMode"] not in ("none", "public-y", "public-and-nonce-y"):
        raise ValueError("unsupported Schnorr population/hints")
    base = dict(batch=count, message_len=32, encoding="BIP340 x-only32/signature64", population=raw["population"],
                hintMode=raw["hintMode"], backendId=backend, corpus=evidence.host["corpusSha256"],
                acceptance="individual" if backend == 0 else "transcript-weighted aggregate; full fallback")
    def validate(reply, pattern, control):
        required(reply, ("ok", "logical_operations", "body_instructions"), "Schnorr reply")
        if reply["ok"] is False:
            return None, {"error": str(reply.get("error", "failed reply"))}
        required(reply, ("backend", "control", "verified", "item_errors", "aggregate_attempts", "aggregate_accepted",
                         "individual_checks", "fallback_used", "prior_call_preparation", "supplied_public_hints",
                         "supplied_nonce_hints", "aggregate_error_code", "aggregate_error_index", "workspace_terms",
                         "workspace_encodings", "workspace_buckets", "workspace_bytes"), "Schnorr validation")
        if reply["ok"] is not True or uint(reply["logical_operations"], "reply count") != count:
            raise ValueError("full-request Schnorr operation count mismatch")
        patterns = ("valid", "invalid", "mixed", "invalid-s", "wrong-public-y", "wrong-nonce-y",
                    "odd-public-y", "odd-nonce-y", "noncanonical-public-y", "noncanonical-nonce-y")
        if pattern not in patterns:
            raise ValueError("unknown Schnorr pattern")
        expected = [not control and (pattern == "valid" or pattern == "mixed" and i % 2 == 0) for i in range(count)]
        if (reply["control"] is not control or uint(reply["backend"], "reply backend") != backend
                or not isinstance(reply["verified"], list) or any(type(v) is not bool for v in reply["verified"])
                or reply["verified"] != expected or reply["prior_call_preparation"] is not False):
            raise ValueError("Schnorr verdict/scope validation mismatch")
        accepted = all(expected)
        option = reply["aggregate_accepted"]
        if option is not None and (not isinstance(option, dict) or set(option) != {"some"} or type(option["some"]) is not bool):
            raise ValueError("Schnorr aggregate acceptance is not a typed bool option")
        singles = 0 if control else count if backend == 0 or not accepted else 0
        admission = not control and backend != 0 and pattern not in ("valid", "invalid", "mixed")
        error = 0 if control or pattern in ("valid", "invalid", "mixed") else 2 if pattern == "invalid-s" else 1
        if (byte_values(reply["item_errors"], count, "Schnorr item errors") != [error] * count
                or uint(reply["individual_checks"], "single checks") != singles
                or uint(reply["aggregate_attempts"], "aggregate attempts") != int(not control and backend != 0)
                or reply["aggregate_accepted"] != (None if control or backend == 0 else {"some": accepted})
                or reply["fallback_used"] is not (not control and backend != 0 and not accepted)
                or uint(reply["supplied_public_hints"], "P hints") != (0 if raw["hintMode"] == "none" else count)
                or uint(reply["supplied_nonce_hints"], "R hints") != (count if raw["hintMode"] == "public-and-nonce-y" else 0)
                or uint(reply["aggregate_error_code"], "aggregate error") != (2 if pattern == "invalid-s" else 1) * int(admission)
                or reply["aggregate_error_index"] != ({"some": 0} if admission else None)):
            raise ValueError("Schnorr hint/aggregate/fallback validation mismatch")
        aggregate_work = not control and backend != 0
        terms = 2 * count + 1 if aggregate_work else 0
        workspace_bytes = uint(reply["workspace_bytes"], "workspace bytes")
        independent_scratch = (not control and backend == 0 and count >= 4
                               and raw["hintMode"] == "public-and-nonce-y")
        if (uint(reply["workspace_terms"], "workspace terms") != terms
                or uint(reply["workspace_encodings"], "workspace encodings") != terms * (2 if backend in (4, 5, 6, 7) else 1)
                or uint(reply["workspace_buckets"], "workspace buckets") != ({1: 31, 2: 32, 3: 64, 4: 64, 5: 128, 6: 64, 7: 128, 8: 32}[backend] if aggregate_work else 0)
                or (aggregate_work and workspace_bytes == 0)
                or (not aggregate_work and not independent_scratch and workspace_bytes != 0)):
            raise ValueError("Schnorr workspace validation mismatch")
        work = {k: v for k, v in reply.items() if k not in ("ok", "error", "verified", "item_errors", "body_instructions")}
        return reply["body_instructions"], work
    if not raw["samples"]:
        raise ValueError("Schnorr measured row has no samples")
    entries = [(s, s["pattern"], False, "primary") for s in raw["samples"]]
    if raw.get("control"):
        entries.append((raw["control"], "valid", True, "control"))
    entries += [(s, s["pattern"], False, s["pattern"] + " diagnostic") for s in raw.get("diagnostics", [])]
    return request_rows(raw, evidence, "fresh-schnorr/" + raw["backend"], base, entries, validate)


def encoded_bytes(value, label):
    if not isinstance(value, dict) or value.get("encoding") != "base64":
        raise ValueError(f"{label}: expected the symmetric runner base64 byte encoding")
    required(value, ("bytes", "base64"), label)
    try:
        decoded = base64.b64decode(value["base64"], validate=True)
    except (ValueError, TypeError) as error:
        raise ValueError(f"{label}: malformed base64") from error
    if len(decoded) != uint(value["bytes"], label + " byte count"):
        raise ValueError(f"{label}: byte length mismatch")
    return decoded


def fresh_symmetric_rows(raw, evidence):
    required(raw, ("algorithm", "logicalOperations", "messageBytes", "population", "backend", "backendId", "layout", "buffer", "samples"), "symmetric row")
    algorithms = {"chachapoly": 0, "xchachapoly": 1, "aes128gcm": 2, "aes256gcm": 3, "aes128gcmsiv": 4, "aes256gcmsiv": 5, "ascon": 6}
    backends, buffers = {"reference": 0, "optimized": 1, "cohort": 2, "cohort-poly2": 3}, {"inplace": 0, "record-copy": 1, "shared-scratch": 2}
    count, size, backend = uint(raw["logicalOperations"], "symmetric count"), uint(raw["messageBytes"], "message bytes"), uint(raw["backendId"], "backend")
    if (not 1 <= count <= 500 or raw["algorithm"] not in algorithms or backends.get(raw["backend"]) != backend
            or raw["buffer"] not in buffers or raw["layout"] not in ("records", "packed") or raw["population"] not in ("distinct-keys", "one-key")):
        raise ValueError("unsupported full-request symmetric configuration")
    base = dict(batch=count, message_len=size, population=raw["population"], layout=raw["layout"], buffer=raw["buffer"],
                backendId=backend, encoding="Wire " + raw["layout"], corpus=evidence.host["corpusSha256"], operation="authenticated open")
    def validate(reply, pattern, control):
        required(reply, ("stats",), "symmetric reply"); stats = reply["stats"]
        required(stats, ("ok", "logical_operations", "body_instructions"), "symmetric stats")
        if stats["ok"] is False:
            return None, {"error": str(stats.get("error", "failed reply"))}
        required(stats, ("config", "key_contexts_built", "key_contexts_dropped", "within_call_key_reuses", "cohort_calls",
                         "cohort_key_inputs", "cohort_workspace_allocations", "cohort_workspace_bytes", "cohort_uniform_groups",
                         "scratch_allocations", "scratch_bytes", "copied_body_bytes", "ciphertext_bytes", "aad_bytes"), "symmetric validation")
        if stats["ok"] is not True or uint(stats["logical_operations"], "reply count") != count:
            raise ValueError("full-request symmetric operation count mismatch")
        if pattern not in ("valid", "invalid", "mixed"):
            raise ValueError("unknown symmetric pattern")
        cfg = stats["config"]
        required(cfg, ("algorithm", "backend", "buffer_mode", "control"), "symmetric config")
        if (uint(cfg["algorithm"], "algorithm ID") != algorithms[raw["algorithm"]]
                or uint(cfg["backend"], "backend ID") != backend or uint(cfg["buffer_mode"], "buffer mode") != buffers[raw["buffer"]]
                or cfg["control"] is not control):
            raise ValueError("symmetric config/control mismatch")
        contexts = 0 if control else 1 if raw["population"] == "one-key" else count
        if (uint(stats["key_contexts_built"], "contexts built") != (0 if backend >= 2 else contexts)
                or uint(stats["key_contexts_dropped"], "contexts dropped") != (0 if backend >= 2 else contexts)
                or uint(stats["within_call_key_reuses"], "key reuse") != (0 if control else count - contexts)
                or uint(stats["cohort_calls"], "cohort calls") != int(not control and backend >= 2)
                or uint(stats["cohort_key_inputs"], "cohort inputs") != (contexts if backend >= 2 else 0)
                or uint(stats["cohort_workspace_allocations"], "workspace allocations") != (2 if not control and backend >= 2 else 0)
                or bool(uint(stats["cohort_workspace_bytes"], "workspace bytes")) != (not control and backend >= 2)
                or uint(stats["ciphertext_bytes"], "ciphertext bytes") != count * size
                or uint(stats["copied_body_bytes"], "copied bytes") != (0 if control or raw["buffer"] == "inplace" else 2 * count * size)
                or uint(stats["scratch_allocations"], "scratch allocations") != (0 if control or raw["buffer"] == "inplace" else count if raw["buffer"] == "record-copy" else int(size > 0))):
            raise ValueError("symmetric in-call key/work validation mismatch")
        uint(stats["aad_bytes"], "AAD bytes"); uint(stats["scratch_bytes"], "scratch bytes")
        groups = uint(stats["cohort_uniform_groups"], "cohort groups")
        if groups > (count // 4 if not control and backend >= 2 else 0):
            raise ValueError("symmetric cohort group count mismatch")
        if raw["layout"] == "packed":
            required(reply, ("authenticated", "body_lengths", "plaintext"), "packed symmetric outputs")
            authenticated = list(encoded_bytes(reply["authenticated"], "authenticated"))
            plaintext = encoded_bytes(reply["plaintext"], "plaintext")
            if reply["body_lengths"] != [size] * count or len(plaintext) != count * size:
                raise ValueError("packed symmetric output count/length mismatch")
            bodies = [plaintext[i * size:(i + 1) * size] for i in range(count)]
        else:
            required(reply, ("outputs",), "symmetric outputs")
            if len(reply["outputs"]) != count or any(type(o.get("authenticated")) is not bool for o in reply["outputs"]):
                raise ValueError("symmetric output count/verdict mismatch")
            authenticated = [int(o["authenticated"]) for o in reply["outputs"]]
            bodies = [encoded_bytes(o["body"], "output body") for o in reply["outputs"]]
        expected = [int(not control and (pattern == "valid" or pattern == "mixed" and i % 2 == 0)) for i in range(count)]
        if authenticated != expected or any(len(b) != size or not ok and any(b) for ok, b in zip(expected, bodies)):
            raise ValueError("symmetric authentication/plaintext-wipe validation mismatch")
        work = {k: v for k, v in stats.items() if k not in ("ok", "error", "body_instructions")}
        return stats["body_instructions"], work
    if not raw["samples"]:
        raise ValueError("symmetric measured row has no samples")
    entries = [(s, s["pattern"], False, "primary") for s in raw["samples"]]
    for sample in raw["samples"]:
        required(sample, ("responseBytes", "responseSha256", "responsePath"), "symmetric output identity")
    if raw.get("control"):
        entries.append((raw["control"], "valid", True, "control"))
    return request_rows(raw, evidence, "fresh-symmetric/" + raw["algorithm"] + "/" + raw["backend"], base, entries, validate)


def hss_rows(raw, evidence):
    """Exact normalized positive-input schema; aggregate truth is not N verdicts."""
    count = uint(raw["count"], "HSS actual input count")
    if not count or count != uint(evidence.summary["primaryCount"], "HSS primary count"):
        raise ValueError("HSS row count differs from the declared primary population")
    method, scheme = raw["method"], raw["scheme"]
    ordinary = method == "ordinary_ecdsa"
    if ordinary:
        if (scheme != "ordinary-compact64+hint" or raw["signatureFormat"] != "ordinary-compact64"
                or raw["individualTrueVerdicts"] != count or raw["aggregateEquationHolds"] is not None
                or raw["profile"] is not None or raw["halfImplementation"] is not None):
            raise ValueError("ordinary HSS matched control must preserve its compact64 individual-verdict contract")
        case = "hss-matched/ordinary-compact64/" + raw["ordinaryBackend"]
    else:
        if method != "research_equation" or scheme not in ("hss", "nmvr"):
            raise ValueError("unknown HSS positive-only research method or scheme")
        if raw["signatureFormat"] not in ("ast96", "rec65"):
            raise ValueError("HSS/NMVR research formats must retain explicit ast96 or rec65 nonce information")
        if raw["aggregateEquationHolds"] is not True or raw["individualTrueVerdicts"] is not None:
            raise ValueError("HSS/NMVR positive equation is not a set of individual true verdicts")
        if scheme == "hss" and raw["profile"] not in ("paper", "author"):
            raise ValueError("unknown HSS paper/author stopping profile")
        work = raw["reportedCryptoWork"]
        if uint(work["publicKeyParses"], "public key parses") != count or uint(work["nonceParses"], "nonce parses") != count:
            raise ValueError("research operation did not parse every incoming key and nonce")
        case = "hss-positive-only/" + scheme
    if raw["inverse"] not in ("computed", "hinted"):
        raise ValueError("unknown computed/hinted inverse mode")
    if not ordinary:
        if uint(work["checkedHints"], "checked hints") != (count if raw["inverse"] == "hinted" else 0):
            raise ValueError("HSS/NMVR checked-hint count differs from its inverse mode")
        if uint(work["halfCalls"], "half calls") != (count if scheme == "hss" else 0):
            raise ValueError("HSS/NMVR half-relation count differs from its scheme")
    fields = ("method", "scheme", "signatureFormat", "profile", "halfImplementation", "inverse",
              "ordinaryBackend", "msm", "population", "keyEncoding", "responseBytes",
              "callerBackingBytes", "descriptorBytes", "transcriptHash", "benchmarkU", "reportedCryptoWork")
    params = {key: raw[key] for key in fields}
    params.update(batch=count, corpus=evidence.summary["corpusSha256"],
                  request_bytes=uint(raw["requestBytes"], "HSS request bytes"),
                  outcome="individual true verdicts" if ordinary else "one positive aggregate equation")
    whole = [uint(v, "HSS whole instructions") for v in raw["wholeInstructions"]["samples"]]
    if not whole:
        raise ValueError("HSS measured row has no instruction samples")
    arrays = {"whole": whole}
    for key, field_name in (("body", "bodyInstructions"), ("pages", "pageInstructions")):
        values = [uint(v, f"HSS {key} instructions") for v in raw[field_name]["samples"]]
        if len(values) != len(whole):
            raise ValueError("HSS summary sample arrays have different lengths")
        arrays[key] = values
    proofs = raw["evidence"]
    if len(proofs) != len(whole):
        raise ValueError("HSS trace evidence count differs from instruction samples")
    samples = []
    for i, proof in enumerate(proofs):
        if (uint(proof["instructions"], "HSS trace instructions") != whole[i]
                or uint(proof["pageInstructions"], "HSS trace page instructions") != arrays["pages"][i]):
            raise ValueError("HSS normalized totals differ from their trace evidence")
        for field_name in ("traceSha256", "requestSha256"):
            if not re.fullmatch(r"[0-9a-f]{64}", proof[field_name]):
                raise ValueError(f"HSS {field_name} is not an exact SHA256 identity")
        samples.append(dict(sample=i, whole=whole[i], body=arrays["body"][i], pages=arrays["pages"][i],
                            request_bytes=params["request_bytes"], trace=proof["tracePath"],
                            trace_sha256=proof["traceSha256"], request_sha256=proof["requestSha256"],
                            execution_id=str(proof["logicalExecutionId"])))
    if len({sample["request_sha256"] for sample in samples}) != 1:
        raise ValueError("positive-only summary calls must replay the same recorded request per configuration")
    return [Row(evidence, case, params, "measured", samples)]


def load_hss(path):
    if path.is_dir():
        path = path / "measurement-summary.json"
    snapshot = path.read_bytes()
    summary = json.loads(snapshot)
    if summary.get("format") != "hss2026-positive-ic-summary-v1":
        raise ValueError("unsupported HSS normalized summary format")
    if summary.get("status") != "PASS":
        raise ValueError("HSS positive-only adapter requires an audited PASS summary")
    artifact = summary["artifact"]
    if not re.fullmatch(r"[0-9a-f]{64}", artifact.get("wasmSha256", "")):
        raise ValueError("HSS summary is missing its canonical Wasm SHA256")
    evidence = Evidence("hss-research", path.parent, artifact=artifact, summary=summary,
                        status=summary["status"], input_paths={path})
    evidence.files[path] = hashlib.sha256(snapshot).hexdigest()
    for name in ("artifact.json", "host-receipt.json"):
        receipt = path.parent / name
        if receipt.is_file():
            blob = receipt.read_bytes()
            value = json.loads(blob)
            evidence.files[receipt] = hashlib.sha256(blob).hexdigest()
            if name == "host-receipt.json":
                evidence.host = value
            elif any(value.get(k) != artifact.get(k) for k in ("wasmSha256", "manifestSha256")):
                raise ValueError("HSS embedded and external artifact identities differ")
    rows = [row for raw in summary["rows"] for row in hss_rows(raw, evidence)]
    calls = sum(len(row.samples) for row in rows)
    audit = summary["audit"]
    if (calls != uint(summary["calls"], "HSS calls")
            or calls != uint(audit["committedTraceExecutions"], "HSS committed executions")
            or uint(audit["distinctIncomingKeysPerCall"], "HSS distinct incoming keys") != uint(summary["primaryCount"], "HSS primary count")):
        raise ValueError("HSS audited call/population counts differ from measured samples")
    if any(value is False for key, value in audit.items() if key.startswith("all")):
        raise ValueError("HSS positive-input audit contains an unverified assertion")
    evidence.captured = len(summary["rows"])
    return evidence, rows


def load_input(path, kind):
    path = path.resolve()
    if kind == "hss-research":
        return load_hss(path)
    if path.is_dir():
        path = path / ("results.json" if (path / "results.json").is_file() else "rows.jsonl")
    directory = path.parent
    artifact_path, host_path = directory / "artifact.json", directory / "host-receipt.json"
    # Live JSONL runs can still append rows. Parse and hash one byte snapshot;
    # never hash one read and interpret a later, different read of the file.
    input_bytes = path.read_bytes()
    artifact_bytes = artifact_path.read_bytes()
    artifact = json.loads(artifact_bytes)
    if not re.fullmatch(r"[0-9a-f]{64}", artifact.get("wasmSha256", "")):
        raise ValueError(f"{artifact_path}: missing canonical Wasm SHA256")
    host_bytes = host_path.read_bytes() if host_path.is_file() else None
    evidence = Evidence(kind, directory, artifact=artifact, host=json.loads(host_bytes) if host_bytes is not None else {})
    evidence.input_paths.add(path)
    evidence.files = {path: hashlib.sha256(input_bytes).hexdigest(), artifact_path: hashlib.sha256(artifact_bytes).hexdigest()}
    if host_bytes is not None:
        evidence.files[host_path] = hashlib.sha256(host_bytes).hexdigest()
    if kind in ("fresh-schnorr", "fresh-symmetric"):
        if not re.fullmatch(r"[0-9a-f]{64}", evidence.host.get("corpusSha256", "")):
            raise ValueError("full-request evidence requires its recorded corpus SHA256")
        identities = evidence.host.get("sources")
        if not isinstance(identities, dict) or not identities or any(
                not isinstance(v, dict) or not re.fullmatch(r"[0-9a-f]{64}", v.get("sha256", "")) for v in identities.values()):
            raise ValueError("full-request evidence requires recorded host source identities")
    if path.suffix == ".jsonl":
        raw_rows = [json.loads(line) for line in input_bytes.splitlines() if line.strip()]
        document = {}
    else:
        document = json.loads(input_bytes)
        key = "results" if kind == "staged" else "rows"
        if not isinstance(document.get(key), list):
            raise ValueError(f"{path}: expected {key} list for {kind} runner")
        raw_rows = document[key]
        evidence.status = str(document.get("status", "not recorded"))
        evidence.scope = str(document.get("scope", "not recorded"))
    plan_path = directory / "plan.json"
    plan_bytes = plan_path.read_bytes() if plan_path.is_file() else None
    plan = json.loads(plan_bytes) if plan_bytes is not None else {}
    if plan_bytes is not None:
        evidence.files[plan_path] = hashlib.sha256(plan_bytes).hexdigest()
    evidence.planned = plan.get("selectedRows", [])
    evidence.descriptions = {c["id"]: c["description"] for c in document.get("registeredCases", plan.get("registeredCases", []))}
    evidence.captured = len(raw_rows)
    adapters = {"staged": staged_rows, "fresh-ecdsa": fresh_rows,
                "fresh-schnorr": fresh_schnorr_rows, "fresh-symmetric": fresh_symmetric_rows}
    if kind not in adapters:
        raise ValueError(f"unsupported runner kind {kind!r}")
    adapter = adapters[kind]
    rows = [row for raw in raw_rows for row in adapter(raw, evidence)]
    return evidence, rows


def collect(inputs):
    sources, rows = {}, {}
    for kind, path in inputs:
        evidence, loaded = load_input(path, kind)
        key = (kind, str(evidence.directory))
        if key in sources:
            existing = sources[key]
            if existing.wasm != evidence.wasm:
                raise ValueError("one evidence directory claims two different artifacts")
            existing.files.update(evidence.files)
            existing.input_paths.update(evidence.input_paths)
            existing.status = min(existing.status, evidence.status)
            existing.captured = max(existing.captured, evidence.captured)
            for row in loaded:
                row.evidence = existing
        else:
            sources[key] = evidence
        for row in loaded:
            identity = row.identity()
            if identity in rows and rows[identity].payload() != row.payload():
                raise ValueError(f"conflicting duplicate evidence for {row.case}: {evidence.directory}")
            rows.setdefault(identity, row)
    # Planned but uncaptured cells remain pending unless another explicitly
    # supplied run provides the same artifact and exact workload parameters.
    observed = {(r.evidence.wasm, r.case, canonical(r.params)) for r in rows.values()}
    for evidence in sources.values():
        if evidence.kind != "staged":
            continue
        for planned in evidence.planned:
            params = {k: v for k, v in planned.items() if k not in ("label", "case_id")}
            params["batch"] = uint(params["batch"], "planned batch")
            params["message_len"] = uint(params["message_len"], "planned message length")
            key = (evidence.wasm, planned["case_id"], canonical(params))
            if key not in observed:
                pending = Row(evidence, planned["case_id"], params, "pending", reason="planned; no completed row in supplied evidence")
                rows.setdefault(pending.identity(), pending)
    return sorted(sources.values(), key=lambda e: (e.kind, str(e.directory))), list(rows.values())


def mean(samples, key):
    values = [s[key] for s in samples]
    if not values or any(v is None for v in values):
        return None
    return Decimal(sum(values)) / len(values)


def number(value):
    if value is None:
        return "—"
    text = format(Decimal(value).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), ",.2f")
    return text.rstrip("0").rstrip(".")


def cell(value):
    return str(value).replace("&", "&amp;").replace("<", "&lt;").replace("|", "&#124;").replace("\n", " ")


def params_text(params):
    ignored = {"batch", "corpus", "backendId", "request_bytes", "method", "scheme", "transcriptHash",
               "benchmarkU", "reportedCryptoWork", "callerBackingBytes", "descriptorBytes", "responseBytes", "outcome"}
    values = []
    order = ["message_len", "digest_bytes", "encoding", "hintMode", "population", "pattern", "distinct", "context", "mode", "seed"]
    for key in order + sorted(set(params) - set(order) - ignored):
        if key not in params or key in ignored:
            continue
        value = params[key]
        if key == "message_len":
            values.append(f"size {value} B")
        elif key == "digest_bytes":
            values.append(f"digest {value} B")
        elif key == "distinct":
            values.append(f"distinct={str(value).lower()}")
        elif key in ("mode", "seed"):
            values.append(f"{key} {value}")
        elif key in ("encoding", "hintMode", "population", "pattern", "context"):
            values.append(str(value))
        elif key in ("profile", "halfImplementation", "msm", "ordinaryBackend") and value is None:
            continue
        else:
            values.append(f"{key}={canonical(value)}")
    return "; ".join(values)


def relative(path, repo_root):
    try:
        return path.relative_to(repo_root / "crypto").as_posix()
    except ValueError:
        return str(path)


def render(sources, rows, repo_root):
    ids = {str(s.directory): f"E{i + 1}" for i, s in enumerate(sources)}
    output = [
        "# Crypto instruction benchmarks", "",
        "Generated by `python3 crypto/bench/benchmark-table.py` from the explicit inputs below. This is the maintained table; dated reports and raw receipts remain historical evidence.", "",
        "The separate [private 2D proximity benchmark](bench/private-proximity/README.md) measures R1/R2/R4 and generic Equality8 at actual N1/N100. Its [dated qualification](research/benchmarks/2026-10-31-private-proximity.md) retains circuit-stage costs outside these standard-algorithm tables; actual IC OT remains blocked.", "",
        "**FULL request** includes incoming public keys/signatures/hints, or symmetric keys/nonces/AAD/ciphertexts/tags, and actual Wire decoding in that update. **STAGED** uses bytes admitted in an earlier setup call; its whole-call cost excludes setup. **PRIOR-CALL context** also excludes recorded key/table/context preparation. **STAGED / in-call** prepares its named shared context during every measured call. **STAGED / inspect** needs the linked case contract to establish which setup state was retained. `fresh-message` means no same-message warmup, not an uncached incoming request.", "",
        "Each numeric row reports the mean of its actual successful calls with identical parameters in one run. N is the actual logical operation count; per-op is whole/N, with no extrapolation to 100. Body is raw Counter 0. Heap page fees are included in whole/body where charged and are never subtracted. `—` means unrecorded or unmeasured, never zero. Size is the runner's requested message-length parameter, not incoming request bytes; fixed-width keygen/DH/HChaCha primitives use their documented fixed inputs. `distinct` is the runner flag: record cases can vary payloads/AAD/nonces with a shared key even when it is false. Sample traces retain exact totals and variability.", "",
        "The separately measured IC N=500 capacity comparison is outside the N=100 ranking: it used a different corpus and one sample, where packing was slightly slower. It does not establish a general packing win. Native timings are separate from IC instruction costs. Shared-key/PRK rows must be compared with their matching shared-key/PRK fresh controls; prepared and session protocols are distinct workloads.", "",
    ]
    def table(selected, page_header="Heap page fees", unit_header="Per op"):
        lines = [f"| Algorithm / variant | Boundary | Parameters | N | Whole call | {unit_header} | Body | {page_header} | Request B | Samples | Evidence |",
                 "| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |"]
        def order(r):
            if r.evidence.kind == "hss-research":
                return (r.case, r.params["signatureFormat"], {"paper": 0, "author": 1}.get(r.params["profile"], 2),
                        r.params["inverse"], str(r.evidence.directory), canonical(r.params))
            return (r.case, canonical(r.params), str(r.evidence.directory), r.role)
        for r in sorted(selected, key=order):
            total = mean(r.samples, "whole")
            mode = boundary(r.case, r.evidence.descriptions.get(r.case, ""))
            if r.role != "primary":
                mode += " / " + r.role
            values = [f"`{r.case}`", mode, params_text(r.params), r.count, number(total),
                      number(total / r.count if total is not None else None), number(mean(r.samples, "body")),
                      number(mean(r.samples, "pages")), number(mean(r.samples, "request_bytes")), len(r.samples),
                      f"[{ids[str(r.evidence.directory)]}](#{ids[str(r.evidence.directory)].lower()})"]
            lines.append("| " + " | ".join(cell(v) for v in values) + " |")
        return lines

    full = [r for r in rows if r.status == "measured" and r.evidence.kind == "fresh-ecdsa" and r.params.get("pattern") == "valid" and r.role == "primary"]
    output += ["## Full incoming-request ECDSA", "", "Every primary row below receives and verifies the entire cohort in that call. No validated public-key cache from a previous call is used. Different encodings, hints, artifacts and populations remain separate.", ""]
    output += table(full) if full else ["Pending: no successful full-request ECDSA rows supplied."]
    schnorr = [r for r in rows if r.status == "measured" and r.evidence.kind == "fresh-schnorr" and r.params.get("pattern") == "valid" and r.role == "primary"]
    symmetric = [r for r in rows if r.status == "measured" and r.evidence.kind == "fresh-symmetric" and r.params.get("pattern") == "valid" and r.role == "primary"]
    if any(s.kind == "fresh-schnorr" for s in sources):
        output += ["", "## Full incoming-request Schnorr", "",
                   "Standard BIP340 x-only32 public keys, compact64 signatures and 32-byte messages arrive together, with optional checked even-Y hints. No prior point/key cache is used. Individual rows may use SIMD and shared within-call normalization while retaining a separate exact verdict for every record; their explicit scratch is reported. Individual verification and prototype transcript-weighted aggregate acceptance remain separate policies. Accepted aggregates do not claim N independent single equations; invalid/mixed aggregate failures include the full per-record fallback. Hint modes, populations and artifacts remain separate.", ""]
        output += table(schnorr) if schnorr else ["Pending: no successful valid full-request Schnorr rows supplied."]
    if any(s.kind == "fresh-symmetric" for s in sources):
        output += ["", "## Full incoming-request AEAD", "",
                   "Every key, nonce, AAD, ciphertext and tag arrives in the measured call. Key construction, within-call reuse, scratch/copies and destruction belong to the body; Wire decode and complete plaintext/zeroed failure replies belong to whole. Records/packed layouts, buffer strategies, distinct/shared key populations and algorithm backends remain separate.", ""]
        output += table(symmetric) if symmetric else ["Pending: no successful valid full-request AEAD rows supplied."]
    hss_sources = [s for s in sources if s.kind == "hss-research"]
    research = [r for r in rows if r.evidence.kind == "hss-research" and r.case.startswith("hss-positive-only/")]
    matched = [r for r in rows if r.evidence.kind == "hss-research" and r.case.startswith("hss-matched/")]
    if hss_sources:
        output += ["", "## HSS/NMVR positive-input research", "",
                   "**Modified research formats; general HSS authenticity/soundness remains unestablished.** Each HSS/NMVR row measures one positive aggregate equation over N known-valid inputs, not N individual acceptance verdicts. `ast96` and local `rec65` carry nonce information absent from ordinary compact64. Paper/Author stopping profiles, computed/checked-hint inverses and half implementations remain separate configured operations.", "",
                   "All keys and records arrive in the measured update; parsing, transcript/coefficient derivation, setup, allocation, MSM and temporary cleanup are included. Whole includes Wire/runtime/reply; page charges are already included and are not added or subtracted. Per input is whole/N. The calls per configuration replay the same archived cohort; they are not independent random corpora. These costs do not establish arbitrary-input authenticity, fresh-entropy coefficients or a general security reduction.", ""]
        output += table(research, page_header="Reported page fees", unit_header="Per input")
        output += ["", "The matched ordinary compact64 controls below use their separately encoded schema in this experiment and return N true individual verdicts. Their wrapper/corpus/artifact differs from the earlier full-request ECDSA table; do not merge the two costs or relabel an HSS aggregate as standard ECDSA.", ""]
        output += table(matched, page_header="Reported page fees")
        for source in hss_sources:
            output += ["", f"{ids[str(source.directory)]} recorded scope: {cell(source.summary['scope'])}", "",
                       f"Coefficient policy: {cell(source.summary['coefficients'])}"]
    for title in CATEGORIES:
        selected = [r for r in rows if r.status == "measured" and r.evidence.kind == "staged" and category(r.case) == title]
        output += ["", f"## {title}", "", "<details>", f"<summary>{len(selected)} measured staged configurations; expand all variants</summary>", ""]
        output += table(selected)
        output += ["", "</details>"]
    primary_full = full + schnorr + symmetric
    diagnostics = [r for r in rows if r.status == "measured" and r.evidence.kind in ("fresh-ecdsa", "fresh-schnorr", "fresh-symmetric") and r not in primary_full]
    output += ["", "## Invalid-input and control diagnostics", "", "Controls consume the matching payload but skip cryptographic verification. Wrong-hint relation rejections are early-failure diagnostics, not full point-equation throughput. Invalid and mixed rows retain their own actual outcomes and costs.", "", "<details>", f"<summary>{len(diagnostics)} full-request invalid/mixed/wrong-hint/control configurations</summary>", ""]
    output += table(diagnostics)
    output += ["", "</details>", "", "## Rejections and pending work", "",
               "Configuration rejections remain recorded even when another parameter set later succeeds. Their absent algorithm costs are not measurements of successful work.", "",
               "| Algorithm / variant | Parameters | Status | Reason | Evidence |", "| --- | --- | --- | --- | --- |"]
    failures = [r for r in rows if r.status != "measured"]
    for r in sorted(failures, key=lambda r: (r.case, canonical(r.params), str(r.evidence.directory))):
        values = [f"`{r.case}`", f"N={r.count}; {params_text(r.params)}", r.status, r.reason, ids[str(r.evidence.directory)]]
        output.append("| " + " | ".join(cell(v) for v in values) + " |")
    if research:
        output.append("| HSS general authenticity/soundness | — | unestablished | Positive-input aggregate equation timings above do not qualify general signature acceptance. | — |")
    else:
        output.append("| HSS-rand ECDSA | — | pending | No qualifying installed-Wasm evidence supplied; no instruction estimate. | — |")
    output += ["| Schnorr half-size hints | — | pending | No qualifying installed-Wasm evidence supplied; ordinary BIP340 and even-Y coordinate hints do not qualify a half-size-coefficient variant. | — |"]
    if not symmetric:
        output += ["| Full incoming-request AEAD | — | pending | No successful valid explicit live-AEAD rows supplied; staged AEAD rows remain separate. | — |"]
    output += ["", "## Evidence", "",
               "Input files and receipt hashes below pin the source of every row. Artifact hashes identify canonical uncompressed Wasm; installation transport compression has a separate identity. Build-reported HEAD is provenance metadata, not a clean-tree claim: the exact Wasm, manifest hash and archived source identify what was compiled. Raw benchmark results are gitignored; their paths below are local references in the measurement workspace, not files distributed with a clone.", "",
               "| ID | Run | Captured rows / planned | Run status | Measured configs | Failed/pending configs |", "| --- | --- | ---: | --- | ---: | ---: |"]
    for s in sources:
        mine = [r for r in rows if r.evidence is s]
        planned = str(len(s.planned)) if s.planned else "not recorded"
        output.append(f"| {ids[str(s.directory)]} | `{cell(relative(s.directory, repo_root))}` | {s.captured} / {planned} | {cell(s.status)} | {sum(r.status == 'measured' for r in mine)} | {sum(r.status != 'measured' for r in mine)} |")
    # Enrich only identical artifact identities from supplied evidence, never
    # infer an SDK/source revision from the generator's live checkout.
    sdk_by_wasm = {}
    for s in sources:
        sdk = (s.host.get("source", {}).get("sdkCommit") or s.artifact.get("sdkCommit")
               or s.summary.get("artifactSourcePins", {}).get("SDKRevisionFromArchivedNativeReceipt"))
        if sdk:
            if s.wasm in sdk_by_wasm and sdk_by_wasm[s.wasm] != sdk:
                raise ValueError("identical artifact claimed with conflicting SDK revisions")
            sdk_by_wasm[s.wasm] = sdk
    for s in sources:
        eid = ids[str(s.directory)]
        output += ["", f'<a id="{eid.lower()}"></a>', "", f"<details><summary>{eid}: artifact, source and file pins</summary>", "",
                   f"- Canonical Wasm SHA256: `{s.wasm}`.",
                   f"- Manifest SHA256: `{s.artifact.get('manifestSha256', 'not recorded')}`.",
                   f"- Build-reported HEAD (factory): `{s.artifact.get('factoryCommit', 'not recorded')}`; SDK revision from receipts: `{sdk_by_wasm.get(s.wasm, 'not recorded in supplied receipts')}`.",
                   f"- Target/toolchain: `{s.artifact.get('canonicalBuild', {}).get('target', 'not recorded')}` / `{s.artifact.get('canonicalBuild', {}).get('toolchain', 'not recorded')}`; archived source files: {s.artifact.get('archivedSourceFiles', 'not recorded')}."]
        corpus = s.summary.get("corpusSha256") or s.host.get("corpusSha256")
        if corpus:
            output.append(f"- Corpus SHA256: `{corpus}`.")
        if s.kind in ("fresh-schnorr", "fresh-symmetric"):
            output += [f"- Interface SHA256: `{s.artifact.get('interfaceSha256', 'not recorded')}`.",
                       f"- Archived-source verification: {cell(s.artifact.get('sourceVerification', 'not recorded'))}.",
                       f"- Recorded full-request scope: {cell(s.scope)}"]
            for name, identity in sorted(s.host["sources"].items()):
                output.append(f"- Host source `{cell(name)}`: SHA256 `{identity['sha256']}`.")
            payloads = [{"case": r.case, "params": r.params, "role": r.role, "samples": r.samples}
                        for r in sorted((r for r in rows if r.evidence is s), key=lambda r: (r.case, canonical(r.params), r.role))]
            output.append(f"- Normalized sample/request/response/trace identities SHA256: `{hashlib.sha256(canonical(payloads).encode()).hexdigest()}`; exact packet/output hashes and paths remain in the pinned input.")
        if s.summary:
            output += [f"- Frozen research source commit from summary: `{s.summary['artifactSourcePins']['privateCommit']}`.",
                       f"- Summary format: `{s.summary['format']}`; actual calls: {s.summary['calls']}; reported audit: `{cell(canonical({k: v for k, v in s.summary['audit'].items() if k != 'traceIdentities'}))}`."]
        for path, digest in sorted(s.files.items()):
            reference = relative(path, repo_root)
            output.append(f"- Local evidence `{cell(reference)}`: SHA256 `{digest}`.")
        output += ["", "</details>"]
    output += ["", "Regenerate from the repository root (repeat either input flag to add another explicit run):", "", "```sh", "python3 crypto/bench/benchmark-table.py \\"]
    for s in sources:
        result_files = sorted(s.input_paths)
        # Directory mode would choose a future results.json instead of an
        # archived partial JSONL input, so retain the exact chosen file(s).
        for path in result_files:
            argument = "crypto/" + relative(path, repo_root) if path.is_relative_to(repo_root / "crypto") else str(path)
            output.append(f"  --{s.kind} {shlex.quote(argument)} \\")
    output += ["  --output crypto/BENCHMARKS.md", "```", ""]
    return "\n".join(output)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--staged", action="append", default=[], type=Path, help="explicit staged results.json/rows.jsonl or result directory")
    parser.add_argument("--fresh-ecdsa", action="append", default=[], type=Path, help="explicit fresh-wire ECDSA result file or directory")
    parser.add_argument("--fresh-schnorr", action="append", default=[], type=Path, help="explicit fresh Schnorr Wire result file or directory")
    parser.add_argument("--fresh-symmetric", action="append", default=[], type=Path, help="explicit fresh symmetric Wire result file or directory")
    parser.add_argument("--hss-research", action="append", default=[], type=Path, help="explicit hss2026-positive-ic-summary-v1 file or directory; positive-only research")
    parser.add_argument("--repo-root", type=Path, default=Path(__file__).resolve().parents[2], help="root used for portable evidence links (no source inference)")
    parser.add_argument("--output", type=Path, default=Path("crypto/BENCHMARKS.md"))
    args = parser.parse_args(argv)
    if not any((args.staged, args.fresh_ecdsa, args.fresh_schnorr, args.fresh_symmetric, args.hss_research)):
        parser.error("supply an explicit --staged, --fresh-ecdsa, --fresh-schnorr, --fresh-symmetric or --hss-research input")
    inputs = ([("staged", p) for p in args.staged] + [("fresh-ecdsa", p) for p in args.fresh_ecdsa]
              + [("fresh-schnorr", p) for p in args.fresh_schnorr] + [("fresh-symmetric", p) for p in args.fresh_symmetric]
              + [("hss-research", p) for p in args.hss_research])
    try:
        sources, rows = collect(inputs)
        document = render(sources, rows, args.repo_root.resolve())
    except (OSError, KeyError, ValueError, TypeError) as error:
        parser.exit(2, f"benchmark-table: {error}\n")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(document)
    counts = Counter(r.status for r in rows)
    print(f"{args.output}: {len(sources)} runs, {dict(counts)}")


if __name__ == "__main__":
    main()
