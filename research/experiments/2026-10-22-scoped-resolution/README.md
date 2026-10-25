# Scoped module resolution: no page-fee improvement

Rejected prototype: an admitted binding plus a shared revocation epoch bypasses
directory validation, but required module data still touches the same regions
in the tested Minima fixture. All 512 matched execution pairs have identical
heap-page sets and fees; the largest read instruction reduction is 0.061%.
The SDK implementation was not merged.

[Method, results, safety argument and unqualified paths](notes.md) describe the
frozen experiment. [Checksums](SHA256SUMS) cover its original evidence packet;
run `python3 verify.py` here to independently check all 1,024 executions and
their exact instruction totals. Other layouts remain untested.
