"""Check the selected kernels retain the qualified field arithmetic."""
from pathlib import Path
import hashlib
import re

root = Path(__file__).resolve().parents[1]
source = root / "src/backend/serial/wasm_simd128/field.rs"
assert hashlib.sha256(source.read_bytes()).hexdigest() == "267e27b3aac6e61baacf81b2cda47634050d95deb8df636597e50476ec31cb6a"
reference = source.read_text()
candidate = (root / "src/montgomery/simd128/field.rs").read_text()

def body(text, name):
    start = text.index(name)
    start = text.index("{", start)
    level, end = 1, start + 1
    while level:
        level += (text[end] == "{") - (text[end] == "}")
        end += 1
    return text[start + 1:end - 1]

def normalize(text):
    return re.sub(r"\s+", "", text)

for name in ["mul", "square"]:
    original = body(reference, "pub fn " + name + "(")
    original = original.replace("self.0", "a.0").replace("reduce(", "reduce_into(out, ")
    target = "fn " + name + "_into("
    assert normalize(original) == normalize(body(candidate, target)), name
original = body(reference, "pub(crate) fn reduce(")
original = original.replace("Fe(core::array::from_fn(|i| narrow(z[i])))", "for i in 0..10 { out.0[i] = narrow(z[i]); }")
assert normalize(original) == normalize(body(candidate, "fn reduce_into(")), "reduce"
assert normalize(body(reference, "fn carry(")) == normalize(body(candidate, "fn carry(")), "carry"
frozen = root.parents[3] / "research/experiments/x25519-output-kernels/2c3f3718-field.rs.txt"
assert hashlib.sha256(frozen.read_bytes()).hexdigest() == "f832812f5ac78c0019b7586b175a5632d0e7a07ba8c232abb299c49ec01b7ee8"
assert normalize(body(frozen.read_text(), "fn sub_narrow_into(")) == normalize(body(candidate, "fn sub_into(")), "selected narrow subtraction"
print("PASS: selected mul/square/carry and narrow-sub arithmetic match the qualified sources.")
