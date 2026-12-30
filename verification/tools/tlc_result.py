"""Common input and transcript checks for the pinned TLC runner."""
import hashlib
import os
import re
import subprocess


def digest(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def stage_jar(stage, jar, pin):
    # The manifest can add sibling jars to the classpath. Keep the pinned
    # bytes alone, separate even from caller-supplied model files.
    body = jar.read_bytes()
    require(digest(body) == pin, 'TLC jar digest mismatch')
    directory = stage / 'tool'
    directory.mkdir()
    (directory / 'tlc.jar').write_bytes(body)


def java(stage, log, *args, timeout=120):
    command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
               '-cp', 'tool/tlc.jar', *args]
    with log.open('x') as stream:
        return subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                              env={'PATH': os.environ['PATH']}, timeout=timeout)


def search(stage, output, name, model, settings=None, *, suffix='.txt', timeout=120):
    filename = name + '.cfg'
    if settings is not None:
        (stage / filename).write_text(settings)
        (output / filename).write_text(settings)
    log = output / (name + suffix)
    proc = java(stage, log, 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                '-metadir', str(stage / name), '-config', filename, model, timeout=timeout)
    return proc, log


def check_updates(output):
    # TLC ignores the update and still exits successfully.
    warning = re.search(r'^Warning: The EXCEPT was applied to non-existing fields.*(?:\n.*)?', output, re.M)
    if warning:
        raise ValueError(warning.group())


def validate(name, expected, code, output, *, temporal=False):
    check_updates(output)
    errors = re.findall(r'^Error: (.*)$', output, re.M)
    counts = re.findall(r'^(\d+) states generated, (\d+) distinct states found, '
                        r'(\d+) states left on queue\.$', output, re.M)
    require(len(counts) == 1 and int(counts[0][1]) > 1, f'{name}: missing or empty state search')
    generated, distinct, queued = map(int, counts[0])
    trace = re.findall(r'^State \d+: <(\w+)', output, re.M)
    if expected is None:
        ok = (code == 0 and not errors and queued == 0
              and 'Model checking completed. No error has been found.' in output
              and (not temporal or 'Finished checking temporal properties' in output))
    elif temporal:
        ok = (code == 13 and errors == ['Temporal properties were violated.',
              'The following behavior constitutes a counter-example:']
              and re.search(r'^(?:State \d+: Stuttering|Back to state \d+)', output, re.M)
              and len(trace) > 1)
    else:
        ok = (code == 12 and errors == [f'Invariant {expected} is violated.',
              'The behavior up to this point is:'] and len(trace) > 1)
    require(ok, f'{name}: unexpected TLC result, exit {code}, errors {errors}')
    return dict(case=name, expectedViolation=expected, exitCode=code, statesGenerated=generated,
                distinctStates=distinct, queuedAtExit=queued, actions=trace[1:])
