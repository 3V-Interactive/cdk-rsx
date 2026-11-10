#!/usr/bin/env python3
"""Run proof-runner unit tests without starting a prover or product build.

With no arguments, discover every test here. Select modules or test cases with
`run.py test_native_sdk test_stable_authority -v`, or use discovery filters with
`run.py discover -p 'test_ashroot*.py'`. Standard unittest flags are supported.
"""
from pathlib import Path
import sys
import unittest


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "verification/tools"))
sys.dont_write_bytecode = True


class Loader(unittest.TestLoader):
    def discover(self, start_dir=".", pattern="test*.py", top_level_dir=None):
        if start_dir == "." and top_level_dir is None:
            start_dir = top_level_dir = str(HERE)
        return super().discover(start_dir, pattern, top_level_dir)


if __name__ == "__main__":
    # Component fixtures use this ignored parent, with unique directories per
    # test. A fresh clone has no verifier installation or prior run to create it.
    (ROOT / "verification/tmp").mkdir(parents=True, exist_ok=True)
    unittest.main(module=None, testLoader=Loader())
