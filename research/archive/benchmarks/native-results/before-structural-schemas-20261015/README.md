# IC snapshot before structural schemas and fixed root attachment

This preserves the preceding completed IC measurement JSON, including binary
hashes and toolchain/profile settings. The next revision removes per-record
family/version metadata, separates memory revisions from structural fingerprints,
and changes the fixture to a fixed counter root plus an explicit scores attachment.

The operation traces remain the same. Catalog/schema/binding changes and an
additional semantic-revision qualification probe prevent attribution of counter
changes to a single mechanism. See the [current report](../REPORT.md) and
[verification record](../../../docs/verification.md).
