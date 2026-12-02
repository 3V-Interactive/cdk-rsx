# Town Scan Archive

The town history group wants a public archive of scanned documents. An editor
can start a draft with a title and optional source credit. Each scan is at most
2 MiB. The editor sends parts of up to 256 KiB and can resume after a disconnect.
The service tells the editor how many bytes it has saved. A repeated identical
part can confirm its earlier receipt. A different part at a saved offset is a
conflict.

The editor explicitly publishes a complete draft. The public can browse
published titles and download the exact scan. While the editor uploads a
replacement, the last published revision stays available until the replacement
is complete and the editor publishes it. A visitor requesting more parts from
an older revision after replacement is told to restart the download. Canceling
a draft preserves whatever was already published.

Use one sample editor and an anonymous visitor. Seed enough published titles
for a second page. Use a nonrepeating binary fixture so an out-of-order part
changes the observed file.

## Acceptance cases

1. A visitor can page published titles. A visitor cannot start drafts, inspect
   draft status, upload, publish, or cancel.
2. The editor begins a 2 MiB scan, disconnects halfway through, and resumes
   from the reported byte count as a fresh client. A retry of the last accepted
   part confirms the saved progress. A conflicting repeat changes no bytes.
3. Partial drafts and completed unpublished drafts never appear in the public
   directory. Publishing a complete scan exposes its exact original bytes.
4. During a replacement upload, visitors receive the old scan. They still
   receive it after the last replacement part and before explicit publication.
5. After replacement, the new scan downloads byte for byte and requests with
   the older revision receive a restart response.
6. Canceling another draft preserves the published revision. Oversize scans
   and parts are refused without advancing the draft.
