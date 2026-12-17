#!/usr/bin/env python3
"""Explore an app design with the shared TLA+ modules before building Rust."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

from async_delivery import digest, require, validate

TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parents[1]
PROOFS = TOOLS.parent / 'proofs/app-kit'
MANIFEST = Path(__file__).with_suffix('.toml')
SHARED = {
    'async_delivery': ('AsyncDelivery', 'ICCall', 'ReactorFrame', 'TaktRemote'),
    'ic_protocol': ('ICRules', 'CallTurns', 'DeliveryCluster'),
}
LIBRARIES = ('Rechain.tla', 'OwnerLaws.tla', 'Recovery.tla', 'ICCycles.tla', 'ICContext.tla',
             'ICManagement.tla', 'ICHttpGateway.tla', 'ICHttpOutcall.tla',
             'ICSystemAPI.tla', 'ICCallBuilder.tla', 'ICClock.tla', 'ICCertification.tla',
             'ICIngress.tla', 'ICQuery.tla', 'ICSystemTasks.tla', 'ICStable.tla',
             'ICInstall.tla', 'ICChunks.tla', 'ICSnapshot.tla', 'ICResources.tla',
             'ICProvision.tla', 'ICRandom.tla', 'ICEnvelope.tla', 'ICFlexibleHttp.tla',
             'ICChainKey.tla', 'ICVisibility.tla', 'ICImageTransfer.tla', 'ICObservations.tla')
SERVICES = ('ManagementDesk', 'OutcallDesk', 'GatewayDesk', 'ContextDesk', 'StopDuringHttp',
            'ApiDesk', 'BuilderDesk', 'ClockDesk', 'CertifiedDesk', 'IngressDesk', 'QueryDesk',
            'WakeDesk', 'StableDesk', 'UpgradeDesk', 'ChunkDesk', 'SnapshotDesk', 'ResourceDesk',
            'ProvisionDesk', 'DrawDesk', 'EnvelopeDesk', 'FlexibleDesk', 'KeyDesk', 'VisibilityDesk',
            'ImageDesk', 'FleetDesk')
EXAMPLE = ('Market.tla', 'MarketReducers.tla', 'Market.cfg', 'RecoveryDesk.tla', 'RecoveryDesk.cfg',
           'CycleCall.tla', 'CycleCall.cfg', *(f'{m}.{ext}' for m in SERVICES for ext in ('tla', 'cfg')))
WITNESSES = ('NeverSettled', 'NeverReconciledSale', 'NeverRejected', 'NeverDuplicate',
             'NeverBusy', 'NeverRolledBack')
CONTROLS = dict(ShipOnAck='PaidBeforeSale', ShipOnTimeout='PaidBeforeSale',
                LeakRefusal='OwnerIsolation', LeakTrap='OwnerIsolation',
                Clobber='OwnerIsolation', MissReserve='Conservation')
PREFLIGHT = ('HiddenRead', 'WrongRefusal')
STANDARD = {'Bags', 'FiniteSets', 'Integers', 'Naturals', 'Randomization', 'RealTime',
            'Reals', 'Sequences', 'TLC', 'Toolbox'}
NAME = r'[a-zA-Z][a-zA-Z0-9_]*'


def inputs():
    paths = [Path(__file__), MANIFEST, TOOLS / 'async_delivery.py',
             TOOLS / 'ic_services.py', TOOLS / 'ic_services.toml', TOOLS / 'ic_coverage.py',
             *(PROOFS / f for f in LIBRARIES + EXAMPLE)]
    for source, modules in SHARED.items():
        paths.append(TOOLS / (source + '.toml'))
        paths.extend(PROOFS.parent / source.replace('_', '-') / (m + '.tla') for m in modules)
    return paths


def audit_source():
    pins = tomllib.loads(MANIFEST.read_text())
    files = {path.name: path.read_bytes() for path in inputs() if path.parent == PROOFS}
    require({p.name for p in PROOFS.iterdir() if p.suffix in ('.cfg', '.tla')} == set(files)
            and {n: digest(b) for n, b in files.items()} == pins['files'],
            'Review changes to the app kit or example before refreshing its inventory')
    jars = set()
    for source, modules in SHARED.items():
        manifest = (TOOLS / (source + '.toml')).read_bytes()
        require(digest(manifest) == pins[source], f'Changed shared manifest {source}')
        shared = tomllib.loads(manifest.decode())
        jars.add(shared['jar_sha256'])
        for module in modules:
            name = module + '.tla'
            body = (PROOFS.parent / source.replace('_', '-') / name).read_bytes()
            require(name not in files and digest(body) == shared['files'][name],
                    f'Shared library conflict or changed source {name}')
            files[name] = body
    require(len(jars) == 1, 'Kit components require different TLC versions')
    example = files['Market.tla'].decode()
    require(tuple(re.findall(r'^(Never\w+) ==', example, re.M)) == WITNESSES
            and set(re.findall(r'Fault = "(\w+)"', example)) == set(CONTROLS),
            'Marketplace witnesses or controls changed')
    return files, jars.pop()


def configuration(text):
    """Keep admission small. No supplied state constraints, overrides or deadlock switches."""
    atom = r'(?:"[A-Za-z0-9_ .-]*"|\d+|TRUE|FALSE)'
    value = rf'(?:{atom}|\{{\s*(?:{atom}(?:\s*,\s*{atom})*)?\s*\}})'
    pattern = (rf'(?:SPECIFICATION\s+{NAME}|INIT\s+{NAME}\s+NEXT\s+{NAME})'
               rf'(?:\s+CONSTANTS?(?:\s+{NAME}\s*=\s*{value})+)?'
               rf'\s+INVARIANTS?\s+(.+)')
    cfg = re.sub(r'\\\*[^\n]*', '', text).strip()
    parsed = re.fullmatch(pattern, cfg, re.S)
    require(parsed, 'Expected SPECIFICATION or INIT/NEXT, optional literal CONSTANTS, then INVARIANTS')
    sections = re.split(r'\s+PROPERT(?:Y|IES)\s+', parsed[1])
    require(len(sections) <= 2, 'Supply at most one PROPERTIES section')
    names = [name for section in sections for name in section.split()]
    directives = {'ACTION_CONSTRAINT', 'ACTION_CONSTRAINTS', 'ALIAS', 'CHECK_DEADLOCK',
                  'CONSTANT', 'CONSTANTS', 'CONSTRAINT', 'CONSTRAINTS', 'INIT', 'INVARIANT',
                  'INVARIANTS', 'NEXT', 'POSTCONDITION', 'PROPERTY', 'PROPERTIES',
                  'SPECIFICATION', 'SYMMETRY', 'VIEW'}
    require(len(set(names)) == len(names) and
            all(re.fullmatch(NAME, n) and n not in directives for n in names),
            'Use distinct invariant and property names without other directives')
    return sections[0].split(), sections[1].split() if len(sections) == 2 else []


def standard_paths(standards):
    """Resolve only explicitly selected libraries. Never load the example designs."""
    if not standards:
        return []
    root = TOOLS.parent
    catalog = root / 'contracts/standards.toml'
    # Source trees have the authoring catalog. Exported kits contain just
    # the chosen families, with their examples in a separate subdirectory.
    groups = tomllib.loads(catalog.read_text()) if catalog.is_file() else None
    paths = []
    for name in standards:
        require(re.fullmatch(r'[a-z0-9][a-z0-9-]*', name) and standards.count(name) == 1,
                f'Invalid or repeated standard {name}')
        if groups is None:
            folder = root / 'standards' / name
            files = sorted(folder.glob('*.tla'))
            expected = tomllib.loads((folder / 'modules.toml').read_text()) if files else {}
        else:
            entries = groups.get(name, {}).get('modules', {})
            files = [root / path for path in entries]
            expected = {Path(path).name: tomllib.loads((root / pin).read_text())['files'].get(Path(path).name)
                        for path, pin in entries.items()}
        require(files, f'No library for {name}. Export the kit with --standard {name}')
        require(all(p.is_file() and not p.is_symlink() for p in files)
                and len(files) == len(expected)
                and {p.name: digest(p.read_bytes()) for p in files} == expected,
                f'Standard {name} has missing, extra or changed modules')
        paths.extend(files)
    return paths


def design(model, config, extra=(), standards=()):
    files, jar_hash = audit_source()
    if model is None:
        require(config is None and not extra, '--config and --module need --model')
        require(not standards, '--standard needs --model')
        return files, jar_hash, 'Market', files['Market.cfg']
    modules = {name: body for name, body in files.items() if name not in EXAMPLE}
    reserved = {name.casefold() for name in STANDARD} | {Path(name).stem.casefold() for name in modules}
    require(model.suffix == '.tla' and model.is_file(), f'Expected a .tla file at {model}')
    siblings = sorted(model.parent.glob('*.tla'))
    optional = standard_paths(standards)
    libraries = {*LIBRARIES, *(path.name for path in optional)}

    def stage(path, *, sibling=False):
        require(path.suffix == '.tla' and path.is_file() and not path.is_symlink() and re.fullmatch(NAME, path.stem),
                f'Expected a regular TLA+ module with a simple name at {path}')
        body = path.read_bytes()
        # A model may live inside an exported kit. Always use the CLI's
        # library and reject any stale or edited sibling with its name.
        if sibling and path.name in libraries and body == modules[path.name]:
            return
        require(path.stem.casefold() not in reserved, f'{path.name} shadows another module')
        reserved.add(path.stem.casefold())
        declaration = re.search(r'(?m)^\s*-{4,}\s*MODULE\s+(\w+)\s*-{4,}', body.decode())
        require(declaration and declaration[1] == path.stem, f'Module and file disagree at {path}')
        modules[path.name] = body

    for path in optional:
        stage(path)
    for path in siblings:
        stage(path, sibling=True)
    for path in extra:
        stage(path)
    require(model.name in modules and model.name not in libraries
            and model.name not in set(files) - set(EXAMPLE), 'Select an app module')
    return modules, jar_hash, model.stem, (config or model.with_suffix('.cfg')).read_bytes()


def cases(text, witnesses, example):
    invariants, properties = configuration(text)
    require(len(set(witnesses)) == len(witnesses) and all(
        re.fullmatch(r'Never[A-Za-z0-9_]+', name) and name not in invariants + properties
        for name in witnesses), 'Use unique Never… predicates separate from safety properties')
    yield 'Safety', text, None
    for name in witnesses:
        yield name, text + f'\nINVARIANT {name}\n', name
    if example:
        for name, target in CONTROLS.items():
            require(target in invariants and text.count('Fault = "None"') == 1,
                    f'Missing market control {name}')
            yield name, text.replace('Fault = "None"', f'Fault = "{name}"'), target
        for name in PREFLIGHT:
            yield name, text, None


def sources(files, case):
    modules = {name: body for name, body in files.items() if name.endswith('.tla')}
    if case == 'HiddenRead':
        # Capture a variable outside both the action and inventory through INSTANCE.
        modules['MarketReducers.tla'] = modules['MarketReducers.tla'].replace(
            b'EXTENDS Naturals', b'EXTENDS Naturals\nVARIABLE pending').replace(
            b'IF stock.available', b'IF pending \\/ stock.available')
        modules['Market.tla'] = modules['Market.tla'].replace(
            b'INSTANCE MarketReducers', b'INSTANCE MarketReducers WITH pending <- tx.pending')
    if case == 'WrongRefusal':
        modules['Market.tla'] = modules['Market.tla'].replace(b'"Unauthorized"', b'"Duplicate"', 1)
    return modules


def check_preflight(name, code, transcript):
    errors = re.findall(r'^Error: (.*)$', transcript, re.M)
    if name == 'HiddenRead':
        found = (code == 150 and errors == ['Parsing or semantic analysis failed.']
                 and re.findall(r'^\*\*\* Errors: (\d+)$', transcript, re.M) == ['1']
                 and re.search(r'of module Market\s+Level error: assumptions must be level 0 '
                               r'\(Constant\),\s+but this one has level 1\.', transcript))
    else:
        found = (code == 10 and len(errors) == 1 and re.fullmatch(
            r'Assumption line \d+, col \d+ to line \d+, col \d+ of module Market is false\.', errors[0]))
    require(found and 'Computing initial states' not in transcript,
            f'{name}: missing designated preflight failure')


def tool_hashes():
    return {path.name: digest(path.read_bytes()) for path in inputs() if path.parent == TOOLS}


def first_diagnostic(transcript):
    """Show the first SANY/TLC error without dumping a trace or a Java stack."""
    lines = filter(None, map(str.strip, transcript.splitlines()))
    for line in lines:
        if line.startswith(('***Parse Error', '*** Errors:')):
            line = next(lines, '')
            if line.startswith('line '):
                line += ' ' + next(lines, '')
        elif line.startswith('Error: '):
            following = next(lines, '')
            if following.startswith('line '):
                line += ' ' + following
        else:
            continue
        return ''.join(c if c.isprintable() else ' ' for c in line[:500])
    return ''


def execute(jar, output, modules, module, name, settings):
    """Run one TLC configuration in an isolated copy of the caller's modules."""
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp).resolve()
        for path, body in modules.items():
            (stage / path).write_bytes(body)
        filename = name + '.cfg'
        (stage / filename).write_text(settings)
        (output / filename).write_text(settings)
        log = output / (name + '.log')
        command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
                   '-cp', str(jar.resolve()), 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                   '-metadir', str(stage / name), '-config', filename, module + '.tla']
        with log.open('x') as stream:
            proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                                  env={'PATH': os.environ['PATH']}, timeout=120)
        return proc.returncode, log.read_text()


def run(jar, output, model=None, config=None, witnesses=(), extra=(), standards=()):
    tools = tool_hashes()
    snapshot = design(model, config, extra, standards)
    files, pin, module, cfg = snapshot
    require(digest(jar.read_bytes()) == pin, 'TLC jar digest mismatch')
    if model is None:
        require(not witnesses, 'Use --model to select your own witnesses')
        witnesses = WITNESSES
    text = cfg.decode()
    checks = list(cases(text, witnesses, model is None))
    invariants, properties = configuration(text)
    output.mkdir(parents=True, exist_ok=False)
    results = []
    loaded = []
    for name, settings, expected in checks:
        modules = sources(files, name)
        code, transcript = execute(jar, output, modules, module, name, settings)
        if name in PREFLIGHT:
            check_preflight(name, code, transcript)
            print(f'{name}: expected preflight refusal', flush=True)
            results.append(dict(case=name, outcome='preflight control', exitCode=code,
                                mutationSha256={k: digest(v) for k, v in modules.items() if v != files[k]}))
            continue
        try:
            row = validate(name, expected, code, transcript)
        except ValueError as error:
            # SANY can fail before TLC produces any state counts. Explain
            # the failure only after the normal verifier has rejected it.
            detail = first_diagnostic(transcript)
            hint = f'\n{detail}' if detail and detail not in str(error) else ''
            raise ValueError(f'{error} ({name}.log){hint}') from error
        if not expected and properties:
            require('Finished checking temporal properties' in transcript,
                    'Temporal check did not finish')
        if name == 'Safety':
            # Staging an unused helper does not cause SANY to load it.
            loaded = sorted(set(re.findall(rf'^Semantic processing of module ({NAME})$',
                                           transcript, re.M)))
            require(module in loaded, f'Missing TLA+ module inventory for {module}')
        if not expected and model is None:
            require(row['distinctStates'] == 766, 'Marketplace state census changed')
        outcome = 'bounded' if not expected else 'witness' if name == expected else 'control'
        print(f"{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
        results.append({**row, 'outcome': outcome, 'configSha256': digest(settings.encode())})
    require(snapshot == design(model, config, extra, standards)
            and digest(jar.read_bytes()) == pin and tools == tool_hashes(),
            'Design, shared models or verifier changed during execution')
    report = dict(schema=1, status='bounded', scope='finite TLA+ design only', importable=False,
                  module=module, standards=standards, loadedModules=loaded, invariants=invariants, properties=properties,
                  jarSha256=pin, toolSha256=tools, sourceSha256={k: digest(v) for k, v in files.items()},
                  configSha256=digest(cfg), results=results)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--model', type=Path, help='Top-level app module. Omit for the kit regression suite.')
    parser.add_argument('--module', action='append', type=Path, default=[],
                        help='Also stage this external application module. Repeatable.')
    parser.add_argument('--standard', action='append', default=[], help='Optional token standard family')
    parser.add_argument('--config', type=Path, help='Defaults to the adjacent .cfg')
    parser.add_argument('--witness', action='append', default=[], help='Negated reachability predicate')
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve(), args.model.absolute() if args.model else None,
            args.config, args.witness, args.module, args.standard)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'App model check failed: {error}. See {args.output}\n')
