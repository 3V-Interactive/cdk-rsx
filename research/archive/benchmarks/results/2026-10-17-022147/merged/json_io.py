"""JSON inputs and deterministic, streaming gzip output for benchmark tools."""

from contextlib import contextmanager
import gzip
import io
import json
from pathlib import Path


@contextmanager
def open_text(path):
    """Read UTF-8 text; only the .gz suffix selects gzip decompression."""
    path = Path(path)
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(path, "rt", encoding="utf-8") as stream:
        yield stream


def load_json(path):
    """Load plain or gzip JSON, propagating decoding and integrity errors."""
    with open_text(path) as stream:
        return json.load(stream)


@contextmanager
def write_binary_gzip(path):
    """Create a gzip byte stream exclusively, without buffering its full input.

    Empty filename and zero timestamp make output independent of its path and
    creation time. Explicit flush calls can introduce extra gzip flush markers.
    """
    with open(path, "xb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw,
                           compresslevel=9, mtime=0) as compressed:
            yield compressed


@contextmanager
def write_gzip(path):
    """Write UTF-8 text through the exclusive deterministic gzip byte stream."""
    with write_binary_gzip(path) as compressed:
        with io.TextIOWrapper(compressed, encoding="utf-8", newline="\n") as stream:
            yield stream


def encode_gzip(raw: bytes) -> bytes:
    """Compress existing bytes with the same deterministic header as write_gzip."""
    target = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=target,
                       compresslevel=9, mtime=0) as compressed:
        compressed.write(raw)
    return target.getvalue()
