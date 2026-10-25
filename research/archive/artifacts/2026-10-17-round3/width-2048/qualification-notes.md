# Preserved 2048-cutoff discovery

The matched width timing campaign passed all 144 observations. Its 1025-byte retained replacement regression and excess committed allocation motivated the final 1024-byte cutoff. The control artifacts remain the authoritative baseline reused by the separately recorded `../width-1024/` run.

The two independent lifecycle cases failed an exact pre/post KEEP Store-statistics comparison. Before that assertion, payloads, duplicate references, mutation-then-trap rollback and successful retry passed. The old Cell was intentionally retired, and startup normally reclaimed it: allocated blocks changed 29→28, allocated bytes 38,912→38,656 and retired resources 1→0. Live resources and private slots stayed equal. This failed receipt is preserved; it is not a passing lifecycle qualification.

The separate final correctness fixture settles bounded reclamation before taking the pre-KEEP baseline and rechecks all attached payload/reference facts. Its artifacts and results are recorded independently, with the final 1024/1025 boundary and 2048/2049 ordinary fallback checks.
