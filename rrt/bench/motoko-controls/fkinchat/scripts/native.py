"""Launch existing native tools without repairing or modifying their installations."""

import glob
import os
from pathlib import Path
import re
import struct


def elf_interpreter(binary):
    with open(binary, "rb") as source:
        header = source.read(64)
        if header[:4] != b"\x7fELF" or header[4:6] != b"\x02\x01":
            return None
        offset = struct.unpack_from("<Q", header, 32)[0]
        width, count = struct.unpack_from("<HH", header, 54)
        for index in range(count):
            source.seek(offset + index * width)
            entry = source.read(width)
            if struct.unpack_from("<I", entry)[0] == 3:  # PT_INTERP
                start = struct.unpack_from("<Q", entry, 8)[0]
                size = struct.unpack_from("<Q", entry, 32)[0]
                source.seek(start)
                return source.read(size).rstrip(b"\0").decode()
    return None


def version_key(path):
    # Prefer the newest available glibc when an old Nix store path was collected.
    match = re.search(r"-glibc-(\d+)\.(\d+)", path)
    return tuple(map(int, match.groups())) if match else (0, 0)


def launch_configuration(binary):
    binary = str(Path(binary).resolve(strict=True))
    interpreter = elf_interpreter(binary)
    override = os.environ.get("FKINCHAT_NATIVE_LOADER")
    if not override and (not interpreter or Path(interpreter).exists()):
        return {"binary": binary, "command": [binary], "loader": interpreter, "libraryPath": []}
    candidates = sorted(glob.glob("/nix/store/*-glibc-*/lib/ld-linux-x86-64.so.2"), key=version_key, reverse=True)
    loader = override or (candidates[0] if candidates else None)
    if not loader:
        raise RuntimeError(f"{binary} needs missing interpreter {interpreter}; set FKINCHAT_NATIVE_LOADER")
    paths = [str(Path(loader).parent)]
    for pattern in ["*-gmp-*/lib", "*-gmp-with-cxx-*/lib", "*-libffi-*/lib", "*-elfutils-*/lib",
                    "*-numactl-*/lib", "*-gcc-*-lib/lib", "*-zlib-*/lib", "*-bzip2-*/lib",
                    "*-xz-*/lib", "*-zstd-*/lib", "*-libunwind-*/lib", "*-openssl-*/lib"]:
        paths.extend(sorted(glob.glob("/nix/store/" + pattern)))
    paths.extend(filter(None, os.environ.get("FKINCHAT_NATIVE_LIBRARY_PATH", "").split(":")))
    paths = list(dict.fromkeys(paths))
    return {"binary": binary, "command": [loader, "--library-path", ":".join(paths), binary],
            "loader": loader, "libraryPath": paths}


def execute(binary, arguments, environment=None):
    configuration = launch_configuration(binary)
    command = configuration["command"] + list(arguments)
    os.execve(command[0], command, dict(os.environ) if environment is None else environment)
