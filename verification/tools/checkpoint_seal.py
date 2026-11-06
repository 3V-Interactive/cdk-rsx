"""Owner-controlled end-of-run artifact digests, not proof or host attestation."""
from pathlib import Path
import hashlib
import json

import run_receipt

NAME = 'checkpoint-seal.json'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def files(output):
    output = Path(output)
    run_receipt.require(output.is_dir() and not output.is_symlink(), 'Invalid checkpoint directory')
    result = {}
    for path in sorted(output.rglob('*')):
        run_receipt.require(not path.is_symlink(), 'Symlinked checkpoint artifact')
        if path.is_file() and path != output / NAME:
            result[path.relative_to(output).as_posix()] = sha(path)
    run_receipt.require('inputs.json' in result, 'Checkpoint lacks source receipt')
    return result


def bridge_artifacts(ticket, *, compiler_digest='rustc_sha256'):
    """Bind the current, already-validated equality/numeric producer ticket files."""
    result = {}
    for record in ticket['producers'].values():
        run_receipt.require(set(record) == {'output', 'exit_code', 'result_sha256', 'log_sha256',
                                           'inputs_sha256', 'staged_sha256'}, 'Unexpected producer ticket fields')
        output = Path(record['output'])
        for name, key in (('result.json', 'result_sha256'), ('run.log', 'log_sha256'), ('inputs.json', 'inputs_sha256')):
            result[str(output / name)] = record[key]
        result.update({str(output / name): digest for name, digest in record['staged_sha256'].items()})
    for compiler in ticket['compilers'].values():
        result[compiler['path']] = compiler[compiler_digest]
    return result


def capture(output, *, kind, qualification, external=None, seal_path=None):
    """Call only after the owner's complete qualification/reconsumption gates."""
    output = Path(output)
    metadata = json.loads((output / 'inputs.json').read_text())
    run_receipt.verify_staged(output, metadata['staged'])
    external = {} if external is None else external
    run_receipt.require(all(Path(path).is_file() and sha(Path(path)) == digest
                           for path, digest in external.items()), 'External checkpoint input changed')
    record = {'format': 1, 'kind': kind, 'factory': metadata['factory'], 'sdk': metadata['sdk'],
        'tools': metadata['binaries'], 'qualification': qualification, 'files': files(output), 'external': external}
    path = output / NAME if seal_path is None else Path(seal_path)
    with path.open('x') as handle:
        handle.write(json.dumps(record, indent=2) + '\n')
    digest = sha(path)
    verify(output, digest, factory=metadata['factory'], sdk=metadata['sdk'], tools=metadata['binaries'], seal_path=path)
    return digest


def verify(output, expected_sha256, *, factory, sdk, tools, seal_path=None):
    """The caller supplies a reviewed digest and source identity, never learns them here."""
    output = Path(output)
    path = output / NAME if seal_path is None else Path(seal_path)
    run_receipt.require(run_receipt.regular(path) and sha(path) == expected_sha256,
                        'Missing, changed or unreviewed checkpoint seal')
    record = json.loads(path.read_text())
    run_receipt.require(set(record) == {'format', 'kind', 'factory', 'sdk', 'tools', 'qualification', 'files', 'external'}
        and record['format'] == 1 and record['factory'] == factory and record['sdk'] == sdk and record['tools'] == tools,
        'Checkpoint source/tool identity differs')
    run_receipt.require(files(output) == record['files'], 'Checkpoint artifact set/bytes changed')
    run_receipt.require(all(Path(name).is_file() and sha(Path(name)) == digest
                           for name, digest in record['external'].items()), 'External checkpoint input changed')
    metadata = json.loads((output / 'inputs.json').read_text())
    run_receipt.require(metadata['factory'] == factory and metadata['sdk'] == sdk and metadata['binaries'] == tools,
                        'Checkpoint receipt identity differs')
    run_receipt.verify_staged(output, metadata['staged'])
    return record
