"""Common input and transcript checks for the pinned TLC runner."""
import hashlib
import re


def digest(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def validate(name, expected, code, output, *, temporal=False):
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
