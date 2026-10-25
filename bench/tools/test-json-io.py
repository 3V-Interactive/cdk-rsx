#!/usr/bin/env python3
"""Gzip evidence must be deterministic and reject corruption or replacement."""

import gzip
import json
from pathlib import Path
import tempfile
import unittest

from json_io import encode_gzip, load_json, open_text, write_binary_gzip, write_gzip


TEMP = Path(__file__).resolve().parents[1] / "tmp"


class JsonIoTest(unittest.TestCase):
    def setUp(self):
        TEMP.mkdir(exist_ok=True)
        self.temporary = tempfile.TemporaryDirectory(dir=TEMP)
        self.addCleanup(self.temporary.cleanup)
        self.directory = Path(self.temporary.name)

    def test_plain_and_compressed_json_inputs(self):
        expected = {"samples": [1, 2, 3], "label": "Café 🌲"}
        for filename in ("input.json", "input.json.gz"):
            with self.subTest(filename=filename):
                path = self.directory / filename
                if path.suffix == ".gz":
                    with write_gzip(path) as stream:
                        json.dump(expected, stream, ensure_ascii=False)
                else:
                    path.write_text(json.dumps(expected, ensure_ascii=False), encoding="utf-8")
                self.assertEqual(load_json(path), expected)
                with open_text(path) as stream:
                    self.assertEqual(json.loads(stream.read()), expected)
                self.assertTrue(stream.closed)

    def test_output_is_deterministic_across_paths_and_chunk_boundaries(self):
        content = "{\"label\": \"Café 🌲\", \"samples\": [1, 2, 3]}\n" * 3000
        first = self.directory / "first.json.gz"
        second = self.directory / "another-name.json.gz"
        with write_gzip(first) as stream:
            stream.write(content)
        with write_gzip(second) as stream:
            for start in range(0, len(content), 137):
                stream.write(content[start:start + 137])
        output = first.read_bytes()
        self.assertEqual(output, second.read_bytes())
        self.assertEqual(gzip.decompress(output).decode("utf-8"), content)
        self.assertEqual(output[3], 0, "gzip must not store an input filename")
        self.assertEqual(output[4:8], b"\x00" * 4, "gzip timestamp must be zero")

    def test_writer_streams_before_exit(self):
        path = self.directory / "stream.json.gz"
        with write_gzip(path) as stream:
            stream.write("[")
            for index in range(1000):
                if index:
                    stream.write(",")
                json.dump({"index": index}, stream)
            stream.flush()
            self.assertGreater(path.stat().st_size, 10)
            stream.write("]")
        self.assertEqual(load_json(path), [{"index": index} for index in range(1000)])

    def test_binary_writer_preserves_crlf_whitespace_and_exact_bytes(self):
        content = b' \t{\r\n  "samples" : [1, 2],\r\n  "label": "Caf\xc3\xa9"\r\n}\r\n\t '
        first = self.directory / "first-raw.json.gz"
        second = self.directory / "second-raw.json.gz"
        with write_binary_gzip(first) as stream:
            stream.write(content)
        with write_binary_gzip(second) as stream:
            for start in range(0, len(content), 7):
                stream.write(content[start:start + 7])
        output = first.read_bytes()
        self.assertEqual(gzip.decompress(output), content)
        self.assertEqual(output, second.read_bytes())
        self.assertEqual(output, encode_gzip(content))
        self.assertEqual(output[3:8], b"\x00" * 5)
        self.assertEqual(load_json(first), {"samples": [1, 2], "label": "Café"})

    def test_existing_output_is_not_overwritten(self):
        path = self.directory / "existing.json.gz"
        path.write_bytes(b"preserve existing evidence")
        for writer in (write_binary_gzip, write_gzip):
            with self.subTest(writer=writer.__name__):
                with self.assertRaises(FileExistsError):
                    with writer(path):
                        self.fail("existing output was opened")
                self.assertEqual(path.read_bytes(), b"preserve existing evidence")

    def test_gzip_suffix_does_not_fall_back_to_plain_json(self):
        path = self.directory / "plain.json.gz"
        path.write_text('{"valid": true}', encoding="utf-8")
        with self.assertRaises(gzip.BadGzipFile):
            load_json(path)

    def test_compression_is_selected_by_suffix(self):
        path = self.directory / "compressed.json"
        path.write_bytes(encode_gzip(b'{"valid": true}'))
        with self.assertRaises(UnicodeDecodeError):
            load_json(path)

    def test_truncated_gzip_is_rejected(self):
        compressed = encode_gzip(b'{"valid": true}')
        for omitted in (1, 8, len(compressed) - 1):
            with self.subTest(omitted=omitted):
                path = self.directory / f"truncated-{omitted}.json.gz"
                path.write_bytes(compressed[:-omitted])
                with self.assertRaises((EOFError, gzip.BadGzipFile)):
                    load_json(path)

    def test_bad_gzip_crc_is_rejected(self):
        compressed = bytearray(encode_gzip(b'{"valid": true}'))
        compressed[-8] ^= 1
        path = self.directory / "corrupt.json.gz"
        path.write_bytes(compressed)
        with self.assertRaises(gzip.BadGzipFile):
            load_json(path)

    def test_malformed_json_is_rejected_in_both_formats(self):
        for filename in ("invalid.json", "invalid.json.gz"):
            with self.subTest(filename=filename):
                path = self.directory / filename
                invalid = b'{"samples": [1, 2,]}'
                path.write_bytes(encode_gzip(invalid) if path.suffix == ".gz" else invalid)
                with self.assertRaises(json.JSONDecodeError):
                    load_json(path)

    def test_byte_encoder_is_deterministic(self):
        content = b"\x00\xff\r\n" * 1000
        first = encode_gzip(content)
        self.assertEqual(first, encode_gzip(content))
        self.assertEqual(gzip.decompress(first), content)
        self.assertEqual(first[3:8], b"\x00" * 5)


if __name__ == "__main__":
    unittest.main()
