---
name: cdk-rsx-rechain-evolution
description: Extend Rechain records and reducers while preserving certified history and supported old readers.
---

# Evolve a Rechain history

Read `docs/history-evolution.md` in the app's resolved `cdk-rsx-rechain`
package. Locate it with `manifest_path` from
`cargo metadata --locked --format-version 1` or in the SDK release bundle.
For the original client and a mixed-history archive reader rehearsal, see
`examples/rechain-archive-reader/README.md` in the tools bundle.

Confirm the app phase using the app evolution workflow. Identify the public
record format, archive/read policy, supported projections and authoritative
reducers before changing a payload. Decide which projections can safely
continue through an unfamiliar action.

Freeze a real old client for the rehearsal. Read original bytes across the
archive boundary and check all links through the certified tip. Exercise a
present tagged addition, an unfamiliar action, a later familiar action, and
a refusal where the projection depends on unavailable semantics. Fill a page
with mixed records and read it through the old client's published limits.
Keep generous reply headroom and test proposed tighter limits on the largest
supported page. See **Limits and owned values** in the Wire guide.
For source KEEP, use the resolved `cdk-rsx` package's `docs/dispatch.md` and
the source's owner-specific transport and archive checks.
