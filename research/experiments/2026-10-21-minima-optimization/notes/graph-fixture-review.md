# Fixed graph vertex-prefix fixture review

Read-only review of `d22d98f07bc3b7d1e1813a4f2d1906e02d5accdd` passes.
The complete product diff changes two lines and adds two lines in the fixture;
the graph collection implementation is unchanged.

Each requested prefix still computes the same wrapping `start + i * 17`, then
`% 63 + 1`, so its end is always in 1..=63. The initialized array contains the
64 exact u32 values 0..=63. Its `[..end]` slice therefore has the same length,
ordering and contents as the old `(0..end as u32).collect::<Vec<_>>()`. The cast
is bounded, and every slice is within the array. Count, request arguments,
checksum/found aggregation and sample_cut invocation remain unchanged.
sample_cut accepts a read-only slice, validates its sorted bounded contents and
does not retain it. CutScratch is still constructed once per endpoint and is
reset by sample_cut for each requested cut.

The array is initialized after the endpoint's instruction counter begins and
inside the graph arm. This is charged fixture preparation, now once per endpoint
instead of allocating/filling/dropping a Vec per cut. It neither precomputes a
graph result nor moves work outside the complete measurement. Any benefit must
be disclosed as fixture preparation and allocator/page-noise removal, not a
graph collection algorithm improvement. The fixture README states that its
bounded prefix preparation remains inside the measured endpoint.

The current main lab source exactly matches d22d98f0. A read-only comparison to
the fully audited control-Nyxus archive checks 430 local project inputs: 426
match exactly, while the expected four changes are this lab source, the exact
reviewed ed4fed8e query-fence probe, and two READMEs. In particular, engine,
Store, codec, collection algorithm, root and scratch allocator source bytes
remain exact. See `final-main-source-audit.py` and its pinned JSON receipt.
Final artifact builders must still freeze their own exact input archives; this
source check does not substitute for final paper/core/SDK/Heavy runtime gates.
