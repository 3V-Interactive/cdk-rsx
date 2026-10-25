# Physical timer cancellation qualification

The corrected SDK reconciles the physical global timer after cancellation, prunes only invalid queue heads, and releases loans before callbacks and capture destruction. Five actual IC timer gates and the existing eleven callback gates pass; logs identify the intentional trap branches.

The ordinary frozen artifact `eabba387…` completes matched Heavy16 in **115,088,921,742 instructions, 49 rounds**, with p50/p95/max admission latency **4.8/11.4/18.6 seconds** and **269,484,032 bytes** fleet-grown Wasm capacity. This is 446,350 instructions above the frame-combined control, with identical page charges and latency: performance is neutral, while cancellation/lifetime correctness improves. All 19,200 workflows and exact transport/block work pass.

The complete replicated trace includes maintenance; observer queries are excluded. These are pre-promotion paths and frozen artifacts, not the implementation location. The promoted artifact requires its own build and qualification.
