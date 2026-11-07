"""Seal one run's original metadata, checkout identities and staged source files."""
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import subprocess
import proof_admission

INPUTS = (Path(__file__), *proof_admission.INPUTS)


def require(condition, message):
    if not condition:
        raise RuntimeError('Run receipt: ' + message)


def checkout(root):
    def git(path, *args):
        return subprocess.check_output(['git', '-C', str(path), *args], text=True).strip()
    identity = {name: git(path, 'rev-parse', 'HEAD') for name, path in (
        ('factory', root), ('sdk', root / 'cdk-rsx'))}
    identity.update({name: git(path, 'status', '--porcelain') for name, path in (
        ('factory_status', root), ('sdk_status', root / 'cdk-rsx'))})
    require(not identity['factory_status'], 'Factory must be clean; commit source before qualification')
    require(not identity['sdk_status'], 'SDK must be clean')
    return identity


def regular(path):
    return path.is_file() and not path.is_symlink()


def verify_staged(output, staged):
    require(output.is_dir() and not output.is_symlink(), 'Missing or symlinked run directory')
    for name, expected in staged.items():
        relative = Path(name)
        require(not relative.is_absolute() and relative.parts and '..' not in relative.parts,
                'Staged path must stay inside its run')
        path = output / relative
        require(regular(path) and all(not parent.is_symlink()
                    for parent in path.parents if parent != output and output in parent.parents),
                'Missing or symlinked staged input: ' + name)
        require(hashlib.sha256(path.read_bytes()).hexdigest() == expected,
                'Staged input changed: ' + name)


@dataclass(frozen=True)
class Receipt:
    root: Path
    output: Path
    original: bytes
    identities: tuple
    staged: tuple

    def verify(self):
        path = self.output / 'inputs.json'
        require(regular(path) and path.read_bytes() == self.original,
                'Missing, symlinked or changed original input receipt')
        require(checkout(self.root) == dict(self.identities), 'Checkout identity/status changed')
        verify_staged(self.output, dict(self.staged))
        proof_admission.audit_inputs(self.root, json.loads(self.original))


def write(root, output, metadata):
    root, output = Path(root), Path(output)
    proof_admission.audit_inputs(root, metadata)
    identities = checkout(root)
    require(all(name not in metadata or metadata[name] == value for name, value in identities.items()),
            'Recorded checkout identity/status differs from actual checkout')
    require(isinstance(metadata.get('staged'), dict) and metadata['staged'], 'Missing staged-source inventory')
    original = (json.dumps({**metadata, **identities}, indent=2) + '\n').encode()
    verify_staged(output, metadata['staged'])
    path = output / 'inputs.json'
    with path.open('xb') as handle:
        handle.write(original)
    receipt = Receipt(root, output, original, tuple(identities.items()), tuple(metadata['staged'].items()))
    receipt.verify()
    return receipt
