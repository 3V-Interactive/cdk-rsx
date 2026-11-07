"""Capture a bounded child process and strictly re-read its original outcome.

Components own commands, environments, budgets and expected semantic exits.
This helper owns only execution, process-group cleanup and record mechanics.
"""
from pathlib import Path
import json
import os
import signal
import subprocess

INPUTS = (Path(__file__),)


def run(output, label, command, environment, cap, *, description):
    with (output / (label + '.stdout')).open('wb') as stdout, \
            (output / (label + '.stderr')).open('wb') as stderr:
        child = subprocess.Popen(command, cwd=output, env=dict(environment),
                                 stdout=stdout, stderr=stderr, start_new_session=True)
        capped = False
        try:
            code = child.wait(timeout=cap)
        except subprocess.TimeoutExpired:
            capped = True
            for sig in (signal.SIGTERM, signal.SIGKILL):
                try:
                    os.killpg(child.pid, sig)
                except ProcessLookupError:
                    pass
                if sig == signal.SIGTERM:
                    try:
                        child.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        pass
            code = child.wait()
    record = {'command': command, 'cwd': str(output), 'environment': dict(environment),
              'returncode': code, 'capped': capped, 'timeout_seconds': cap}
    (output / (label + '-process.json')).write_text(json.dumps(record, indent=2) + '\n')
    (output / (label + '.log')).write_bytes(
        (output / (label + '.stdout')).read_bytes() +
        (output / (label + '.stderr')).read_bytes())
    if capped:
        raise RuntimeError(description + ' ' + label +
                           ' exceeded its cap; unqualified output retained')
    return code


def verify(output, label, command, cap, environment, *, description):
    record = json.loads((output / (label + '-process.json')).read_text())
    if not (type(record.get('returncode')) is int and
            record == {'command': command, 'returncode': record['returncode'],
                       'capped': False, 'timeout_seconds': cap,
                       'cwd': str(output), 'environment': environment}):
        raise RuntimeError(description + ' process command/exit/settings changed')
    return record['returncode']
