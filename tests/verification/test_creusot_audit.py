"""The trusted-leaf inventory must include path-qualified attributes."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import creusot


class TrustedInventory(unittest.TestCase):
    def test_unregistered_trust_is_rejected(self):
        for spelling in ('trusted', 'creusot_std::prelude::trusted',
                         'creusot_std :: prelude :: trusted '):
            with self.subTest(spelling=spelling), tempfile.TemporaryDirectory() as directory:
                extra = Path(directory) / 'unauthorized.rs'
                extra.write_text('#[' + spelling + ']\nfn unauthorized() {}\n')
                with patch.object(creusot, 'PROOF_FILES', (*creusot.PROOF_FILES, extra)):
                    with self.assertRaisesRegex(RuntimeError, 'Unexpected trusted proof function'):
                        creusot.audit_proof()


if __name__ == '__main__':
    unittest.main()
