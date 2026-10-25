#!/usr/bin/env python3
"""Use the profiling PocketIC from the reference benchmark without changing it."""

import json
import os
from pathlib import Path
import sys
from native import execute, launch_configuration

root = Path(__file__).resolve().parent.parent
binary = Path(os.environ.get("FKINCHAT_POCKET_IC_BINARY", root.parent / "takt/tmp/ic-reactor-profile/versions/v1/pocket-ic-server"))
if sys.argv[1:] == ["--toolchain-info"]:
    print(json.dumps(launch_configuration(binary)))
else:
    execute(binary, sys.argv[1:])
