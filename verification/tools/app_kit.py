#!/usr/bin/env python3
"""Explore an app design with the shared TLA+ modules before building Rust."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

from tlc_result import digest, require, validate

TOOLS = Path(__file__).resolve().parent
# Primary source area for verification/tools/checks.py input discovery.
PROOFS = TOOLS.parent / 'proofs/app-kit'
STANDARD = {'Bags', 'FiniteSets', 'Integers', 'Naturals', 'Randomization', 'RealTime',
            'Reals', 'Sequences', 'TLC', 'Toolbox'}
NAME = r'[a-zA-Z][a-zA-Z0-9_]*'


def selection(target):
    """A standalone export is bound to the target chosen at export time."""
    contracts = TOOLS.parent / 'contracts'
    catalog = tomllib.loads((contracts / 'targets.toml').read_text())
    marker = contracts / 'selected-target.txt'
    if marker.is_file() and not marker.is_symlink():
        data = marker.read_bytes()
        selected = data.decode().removesuffix('\n')
        require(data == (selected + '\n').encode() and selected in catalog['target'],
                'Invalid exported target marker')
        require(target is None or target == selected, f'Kit exported for target {selected}, got {target}')
        target = selected
    else:
        require(not marker.exists() and not marker.is_symlink() and (contracts / 'inputs.txt').is_file(),
                'Missing or invalid exported target marker')
    name = catalog['default'] if target is None else target
    require(re.fullmatch(r'[a-z0-9][a-z0-9-]*', name) and name in catalog['target'],
            f'Unknown model target {name}')
    return name, catalog['target'][name]


def target_name(target=None):
    return selection(target)[0]


def target_spec(target=None):
    return selection(target)[1]


def manifests(target):
    """A target can use only the shared modules or add its own audited kit."""
    name, spec = selection(target)
    paths = [TOOLS / 'app_kit.toml']
    manifest = f'targets/{name}/kit.toml'
    # Match the CLI's exact-file and directory selectors, even for an
    # authoring checkout where all targets exist on disk.
    if any(path == manifest or (path.endswith('/') and manifest.startswith(path))
           for path in spec['include']):
        paths.append(TOOLS.parent / manifest)
    return {path: tomllib.loads(path.read_text()) for path in paths}


def libraries(target=None):
    return {Path(path).name for pins in manifests(target).values()
            for group in ('libraries', 'imports') for path in pins.get(group, {})}


def inputs(target=None):
    root = TOOLS.parent
    paths = [TOOLS / 'app_kit.py', TOOLS / 'tlc_result.py', root / 'contracts/targets.toml']
    marker = root / 'contracts/selected-target.txt'
    if marker.is_file():
        paths.append(marker)
    for manifest, pins in manifests(target).items():
        paths.append(manifest)
        for group in ('libraries', 'examples', 'imports', 'reviews', 'tools'):
            paths.extend(root / path for path in pins.get(group, ()))
    return paths


def audit_source(target=None):
    root = TOOLS.parent
    selected = manifests(target)
    jar = selected[TOOLS / 'app_kit.toml']['jar_sha256']
    files, seen, examples = {}, set(), set()
    for manifest, pins in selected.items():
        folder = root / 'proofs/app-kit' if manifest.parent == TOOLS else manifest.parent
        inventoried = {root / path for group in ('libraries', 'examples')
                       for path in pins.get(group, {}) if (root / path).is_relative_to(folder)}
        require({p for p in folder.rglob('*') if p.suffix in ('.cfg', '.tla')} == inventoried,
                f'Review changes to {folder} before refreshing its inventory')
        reviewed = {}
        for path, expected in pins.get('reviews', {}).items():
            data = (root / path).read_bytes()
            require(digest(data) == expected, f'Changed shared manifest {path}')
            suite = tomllib.loads(data.decode())
            require(jar == suite['jar_sha256'], 'Kit components require different TLC versions')
            reviewed.update(suite['files'])
        examples.update(pins.get('examples', {}))
        for group in ('libraries', 'examples', 'imports'):
            for path, expected in pins.get(group, {}).items():
                source = root / path
                name = source.name
                require(source.is_file() and not source.is_symlink() and name.casefold() not in seen,
                        f'Missing or duplicate kit source {path}')
                body = source.read_bytes()
                require(digest(body) == expected, f'Review changes to {path} before refreshing its inventory')
                if group == 'imports':
                    require(reviewed.get(name) == expected, f'Unreviewed library {path}')
                files[name] = body
                seen.add(name.casefold())
        for name in files.keys() & reviewed.keys():
            require(digest(files[name]) == reviewed[name], f'Conflicting reviews of {name}')
    require(set(target_spec(target)['starter']) <= examples,
            'Missing starter in target inventory')
    return files, jar


def configuration(text, witnesses=()):
    """Keep admission small. No supplied state constraints, overrides or deadlock switches."""
    atom = r'(?:"[A-Za-z0-9_ .-]*"|\d+|TRUE|FALSE)'
    value = rf'(?:{atom}|\{{\s*(?:{atom}(?:\s*,\s*{atom})*)?\s*\}})'
    constants = rf'CONSTANTS?(?:\s+{NAME}\s*=\s*{value})+'
    pattern = (rf'(?P<early>(?:{constants}\s+)*)'
               rf'(?P<spec>SPECIFICATION\s+{NAME}|INIT\s+{NAME}\s+NEXT\s+{NAME})'
               rf'(?P<late>(?:\s+{constants})*)'
               rf'\s+INVARIANTS?\s+(?P<checks>.+)')
    cfg = re.sub(r'\\\*[^\n]*', '', text).strip()
    parsed = re.fullmatch(pattern, cfg, re.S)
    require(parsed, 'Expected SPECIFICATION or INIT/NEXT with optional literal CONSTANTS on either side, then INVARIANTS')
    sections = re.split(r'\s+PROPERT(?:Y|IES)\s+', parsed['checks'])
    require(len(sections) <= 2, 'Supply at most one PROPERTIES section')
    names = [name for section in sections for name in section.split()]
    directives = {'ACTION_CONSTRAINT', 'ACTION_CONSTRAINTS', 'ALIAS', 'CHECK_DEADLOCK',
                  'CONSTANT', 'CONSTANTS', 'CONSTRAINT', 'CONSTRAINTS', 'INIT', 'INVARIANT',
                  'INVARIANTS', 'NEXT', 'POSTCONDITION', 'PROPERTY', 'PROPERTIES',
                  'SPECIFICATION', 'SYMMETRY', 'VIEW'}
    require(len(set(names)) == len(names) and
            all(re.fullmatch(NAME, n) and n not in directives for n in names),
            'Use distinct invariant and property names without other directives')
    # TLC also accepts a literal binding for a defined operator. A constant
    # TRUE invariant or FALSE reachability predicate would bypass the check.
    bindings = re.findall(rf'({NAME})\s*=', parsed['early'] + ' ' + parsed['late'])
    checked = set(parsed['spec'].split()[1::2]) | set(names) | set(witnesses)
    require(len(bindings) == len(set(bindings)) and checked.isdisjoint(bindings),
            'Use distinct constants without overriding the specification, checks or witnesses')
    return sections[0].split(), sections[1].split() if len(sections) == 2 else []


def standard_paths(standards, target=None):
    """Resolve only explicitly selected libraries. Never load the example designs."""
    if not standards:
        return []
    root = TOOLS.parent
    catalog = root / 'contracts/standards.toml'
    # Source trees have the authoring catalog. Exported kits contain just
    # the chosen families, with their examples in a separate subdirectory.
    groups = tomllib.loads(catalog.read_text()) if catalog.is_file() else None
    paths = []
    allowed = target_spec(target)['standards']
    for name in standards:
        require(name in allowed, f'Target {target_name(target)} does not support model standard {name}')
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


def siblings(model, explicit):
    """Discover each adjacent module once, including when named explicitly."""
    named = {p.resolve() for p in (model, *explicit)}
    return [p for p in sorted(model.parent.glob('*.tla'))
            if p.is_symlink() or p.resolve() not in named]


def stage_modules(libraries, model, extra, standards, adjacent):
    """Resolve the same application namespace for design and graph checks."""
    modules = dict(libraries)
    reserved = {name.casefold() for name in STANDARD} | {Path(name).stem.casefold() for name in modules}

    def stage(path, *, sibling=False):
        require(path.suffix == '.tla' and path.is_file() and not path.is_symlink() and re.fullmatch(NAME, path.stem),
                f'Invalid or duplicate module {path}: expected a regular TLA+ module with a simple name')
        body = path.read_bytes()
        # Support apps inside exported kits. A sibling may match a reviewed
        # library exactly, but an app file cannot replace that library.
        if sibling and path.name in selected and body == modules[path.name]:
            return
        require(path.stem.casefold() not in reserved,
                f'Invalid or duplicate module: {path.name} shadows another module')
        declaration = re.search(r'(?m)^\s*-{4,}\s*MODULE\s+(\w+)\s*-{4,}', body.decode())
        require(declaration and declaration[1] == path.stem, f'Module and file disagree at {path}')
        reserved.add(path.stem.casefold())
        modules[path.name] = body

    selected = set(libraries)
    for path in standards:
        stage(path)
        selected.add(path.name)
    stage(model)
    for path in adjacent:
        stage(path, sibling=True)
    for path in extra:
        stage(path)
    return modules


def loaded_modules(transcript):
    """Distinguish modules actually processed by SANY from files merely staged."""
    return sorted(set(re.findall(rf'^Semantic processing of module ({NAME})$',
                                 transcript, re.M)))


def staged_modules(files):
    return sorted(Path(name).stem for name in files if name.endswith('.tla'))


def design(model, config, extra=(), standards=(), target=None):
    files, jar_hash = audit_source(target)
    selected = libraries(target)
    modules = {name: files[name] for name in sorted(selected)}
    if model is None:
        require(config is None and not extra, '--config and --module need --model')
        require(not standards, '--standard needs --model')
        starter = [Path(path) for path in target_spec(target)['starter']]
        modules.update({p.name: files[p.name] for p in starter if p.suffix == '.tla'})
        return modules, jar_hash, starter[0].stem, files[starter[0].with_suffix('.cfg').name]
    modules = stage_modules(modules, model, extra, standard_paths(standards, target),
                            siblings(model, extra))
    return modules, jar_hash, model.stem, (config or model.with_suffix('.cfg')).read_bytes()


def cases(text, witnesses):
    invariants, properties = configuration(text, witnesses)
    require(len(set(witnesses)) == len(witnesses) and all(
        re.fullmatch(r'Never[A-Za-z0-9_]+', name) and name not in invariants + properties
        for name in witnesses), 'Use unique Never… predicates separate from safety properties')
    yield 'Safety', text, None
    for name in witnesses:
        yield name, text + f'\nINVARIANT {name}\n', name


def tool_hashes(target=None):
    return {p.relative_to(TOOLS.parent).as_posix(): digest(p.read_bytes())
            for p in inputs(target) if p.suffix not in ('.cfg', '.tla')}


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
        # TLC's manifest can load other jars beside it. Use just the pinned
        # bytes for both the official search and the optional second pass.
        (stage / 'tlc.jar').write_bytes(jar.read_bytes())
        command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
                   '-cp', 'tlc.jar', 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                   '-metadir', str(stage / name), '-config', filename, module + '.tla']
        with log.open('x') as stream:
            proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                                  env={'PATH': os.environ['PATH']}, timeout=120)
        return proc.returncode, log.read_text()


def edge_summary(path, operator, safety):
    """Verify the complete breadth-first stream before publishing a replay."""
    sha = hashlib.sha256()
    initial = distinct = rows = 0
    expanded = -1
    with path.open('rb') as stream:
        for line in stream:
            require(line.endswith(b'\n'), 'Incomplete model edge')
            row = json.loads(line)
            require(isinstance(row, dict) and set(row) == {'from', 'to', 'action', 'observation'}
                    and isinstance(row['action'], str), 'Malformed model edge')
            src, dst = row['from'], row['to']
            if src is None:
                require(expanded < 0 and row['action'] == 'Init' and row['observation'] is None,
                        'Unexpected initial state in edge stream')
                initial += 1
            else:
                require(type(src) is int and 0 <= src < distinct and src in (expanded, expanded + 1)
                        and row['observation'] is not None, 'Invalid or missing edge source')
                expanded = src
            require(type(dst) is int and 0 <= dst <= distinct, 'Invalid edge destination')
            distinct += int(dst == distinct)
            rows += 1
            sha.update(line)
    require(initial > 0 and rows == safety['statesGenerated']
            and expanded + 1 == distinct == safety['distinctStates'],
            'Exported state or transition count differs from the safety search')
    return dict(schema=1, file=path.name, operator=operator, sha256=sha.hexdigest(),
                rows=rows, initialRows=initial, transitions=rows-initial, distinctStates=distinct,
                scope='Separate finite replay of the safety relation. IDs are local to this file.')


def export_edges(stage, jar, output, files, cfg, module, operator, safety):
    for name, body in files.items():
        (stage / name).write_bytes(body)
    (stage / 'Safety.cfg').write_bytes(cfg)
    (stage / 'tlc.jar').write_bytes(jar.read_bytes())
    (stage / 'ModelEdges.java').write_bytes((TOOLS / 'ModelEdges.java').read_bytes())
    command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
               '-cp', 'tlc.jar', 'ModelEdges.java', module, operator, 'edges.ndjson',
               str(safety['statesGenerated']), str(safety['distinctStates'])]
    log = output / 'edges.log'
    with log.open('xb') as stream:
        proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                              env={'PATH': os.environ['PATH']}, timeout=120)
    if proc.returncode:
        detail = first_diagnostic(log.read_text(errors='replace'))
        raise ValueError(f'Edge export failed (requires JDK 21). {detail} See {log}')
    return edge_summary(stage / 'edges.ndjson', operator, safety)


def safety_refutation(code, transcript, invariants):
    """Recognize only a completed TLC counterexample to a requested safety law."""
    if code != 12 or not re.search(r'^Finished in ', transcript, re.M):
        return None
    errors = re.findall(r'^Error: (.*)$', transcript, re.M)
    for law in invariants:
        if errors == [f'Invariant {law} is violated by the initial state:']:
            if re.search(r'^(?:/\\ )?\w+ = ', transcript, re.M):
                return dict(invariant=law, initial=True, actions=[], log='Safety.log')
        if errors == [f'Invariant {law} is violated.', 'The behavior up to this point is:']:
            try:
                trace = validate('Safety', law, code, transcript)
            except ValueError:
                return None
            steps = re.findall(r'^State (\d+): ', transcript, re.M)
            if steps == list(map(str, range(1, len(trace['actions']) + 2))):
                return dict(invariant=law, initial=False, actions=trace['actions'], log='Safety.log')
    return None


def temporal_refutation(code, transcript, properties):
    """Keep the loop entry, including a one-state stuttering counterexample."""
    if not properties or code != 13 or not re.search(r'^Finished in ', transcript, re.M):
        return None
    if re.findall(r'^Error: (.*)$', transcript, re.M) != [
            'Temporal properties were violated.', 'The following behavior constitutes a counter-example:']:
        return None
    steps = re.findall(r'^State (\d+): <(\w+)', transcript, re.M)
    if not steps or [int(n) for n, _ in steps] != list(range(1, len(steps) + 1)):
        return None
    markers = re.findall(r'^(?:State (\d+): Stuttering$|Back to state (\d+)\b)', transcript, re.M)
    if len(markers) != 1:
        return None
    stutter, back = markers[0]
    if stutter and int(stutter) != len(steps) + 1 or back and not 1 <= int(back) <= len(steps):
        return None
    return dict(properties=properties, actions=[a for _, a in steps[1:]], log='Safety.log',
                cycleStart=int(back) if back else len(steps), stutter=bool(stutter))


def run(jar, output, model=None, config=None, witnesses=(), extra=(), standards=(), target=None,
        edges=None):
    if edges is not None:
        require(model is not None and re.fullmatch(NAME, edges),
                '--edges requires --model and a projection operator name')
    target = target_name(target)
    tools = tool_hashes(target)
    snapshot = design(model, config, extra, standards, target)
    files, pin, module, cfg = snapshot
    require(digest(jar.read_bytes()) == pin, 'TLC jar digest mismatch')
    suite = None
    if model is None:
        require(not witnesses, 'Use --model to select your own witnesses')
        witnesses = [target_spec(target)['witness']]
        if target == 'ic' and module == 'Market':
            import ic_market as suite
            suite.audit(files)
            require(witnesses[0] in suite.WITNESSES, 'Unknown IC starter witness')
            witnesses = suite.WITNESSES
    text = cfg.decode()
    checks = list(cases(text, witnesses))
    invariants, properties = configuration(text)
    if suite:
        checks.extend(suite.controls(text, invariants))
    output.mkdir(parents=True, exist_ok=False)
    results = []
    failure = None
    loaded = []
    for name, settings, expected in checks:
        modules = suite.sources(files, name) if suite else files
        code, transcript = execute(jar, output, modules, module, name, settings)
        if suite and name in suite.PREFLIGHT:
            suite.check_preflight(name, code, transcript)
            print(f'{name}: expected preflight refusal', flush=True)
            results.append(dict(case=name, outcome='preflight control', exitCode=code,
                                mutationSha256={k: digest(v) for k, v in modules.items() if v != files[k]}))
            continue
        try:
            row = validate(name, expected, code, transcript, temporal=not expected and bool(properties))
        except ValueError as error:
            if name == 'Safety' and model is not None:
                failure = (safety_refutation(code, transcript, invariants)
                           or temporal_refutation(code, transcript, properties))
                if failure:
                    loaded = loaded_modules(transcript)
                    require(module in loaded, f'Missing TLA+ module inventory for {module}')
                    break
            # SANY can fail before TLC produces any state counts. Explain
            # the failure only after the normal verifier has rejected it.
            detail = first_diagnostic(transcript)
            hint = f'\n{detail}' if detail and detail not in str(error) else ''
            raise ValueError(f'{error} ({name}.log){hint}') from error
        if name == 'Safety':
            # Staging an unused helper does not cause SANY to load it.
            loaded = loaded_modules(transcript)
            require(module in loaded, f'Missing TLA+ module inventory for {module}')
        if not expected and suite:
            suite.census(row)
        outcome = 'bounded' if not expected else 'witness' if name == expected else 'control'
        print(f"{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
        results.append({**row, 'outcome': outcome, 'configSha256': digest(settings.encode())})
    report = dict(schema=1, status='bounded', scope='finite TLA+ design only', importable=False,
                  target=target, module=module, standards=standards,
                  stagedModules=staged_modules(files), loadedModules=loaded,
                  invariants=invariants, properties=properties,
                  jarSha256=pin, toolSha256=tools, sourceSha256={k: digest(v) for k, v in files.items()},
                  configSha256=digest(cfg), results=results)
    if failure:
        report.update(status='refuted', counterexample=failure)
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp).resolve()
        if edges is not None and not failure:
            report['edges'] = export_edges(stage, jar, output, files, cfg, module, edges, results[0])
        require(snapshot == design(model, config, extra, standards, target)
                and digest(jar.read_bytes()) == pin and tools == tool_hashes(target),
                'Design, shared models or verifier changed during execution')
        if edges is not None and not failure:
            (stage / 'edges.ndjson').rename(output / 'edges.ndjson')
            print(f"Exported {report['edges']['transitions']} transitions to {output / 'edges.ndjson'}")
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')

    if failure:
        if 'properties' in failure:
            raise ValueError('Temporal property violated. See Safety.log and summary.json')
        raise ValueError(f'Invariant {failure["invariant"]} is violated. See Safety.log and summary.json')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--target', help='Proof environment. Defaults to the exported or catalog target.')
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--model', type=Path, help='Top-level app module. Omit for the kit regression suite.')
    parser.add_argument('--module', action='append', type=Path, default=[],
                        help='Also stage this external application module. Repeatable.')
    parser.add_argument('--standard', action='append', default=[], help='Optional token standard family')
    parser.add_argument('--config', type=Path, help='Defaults to the adjacent .cfg')
    parser.add_argument('--witness', action='append', default=[], help='Negated reachability predicate')
    parser.add_argument('--edges', metavar='OPERATOR',
                        help='Export edges.ndjson with a nullary app observation (JDK 21).')
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve(), args.model.absolute() if args.model else None,
            args.config, args.witness, args.module, args.standard, args.target, args.edges)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'App model check failed: {error}. See {args.output}\n')
