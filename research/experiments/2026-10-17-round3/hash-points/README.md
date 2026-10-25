# Canceled Hash insertion companion

**UNBUILT / UNEXECUTED.** Geometry64 was rejected for the combined candidate,
and this companion was cancelled before compilation, tests, PocketIC execution
or measurements. The incomplete host sources were removed. No launcher or
canonical benchmark changes were made.

The proposed experiment would restore an ordinary shuffled 100,000-entry Hash
population before each of 32 fixed fresh insertions, with untimed logical checks.
No instructions or memory changes were measured for this proposal.

The fixed ordinals were `100000 + offset`:

```text
0, 1, 2, 3, 7, 15, 31, 63, 64, 65, 95, 123, 127, 128, 129, 191,
255, 256, 257, 383, 511, 512, 513, 767, 1023, 1024, 1535, 2047,
4095, 8191, 16383, 65535
```

The completed [source-model classification](../hash/companion-insert-shapes.json)
and its [generator](../hash/companion-insert-shapes.py) are preserved separately.
They predict 28 geometry64 insertions fitting existing capacity and four growing
capacity: 100015, 100128 and 101023 from 32 to 64, and 100123 from 16 to 32.
These deterministic positions are not random observations or population
percentiles. The classification is not an execution result or allocation-traffic
measurement; committed before/after counters alone would describe only net changes.
