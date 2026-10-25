# Native graph diagnostic pairs

[Thirty matched calls](calls.csv) compare baseline `f0c3ba4f…` with Dense-only
`db89b10a…` after their exact Large primary suites. Sixteen queries have paired
ordinary/profiled captures; fourteen accepted changed writes are profile-only,
so no update observer delta is claimed. Requests and replies match. The
[receipt](receipt.json) binds the source captures and preserves their ledger,
stack and mask limitations. These samples do not replace the
[16-sample primary means](../nyxus-dense-large/README.md).

| Representative call | Before instructions | Dense instructions |
| --- | ---: | ---: |
| Hub follower page, low anchor | 1,888,547 | 1,091,081 |
| Celebrity removal, low source ID | 18,050,600 | 2,042,359 |
| Celebrity reinsertion, low source ID | 18,050,665 | 2,042,466 |
| Celebrity removal, high source ID | 2,098,043 | 1,858,394 |
| Celebrity reinsertion, high source ID | 2,177,979 | 1,938,372 |

All costs include page fees. Low-source mutations reduce heap fees from
13,280,000 to 2,000,000; high-source mutations save 240,000 heap-fee instructions.
The CSV also retains unrelated changed writes that add 80,000 instructions.
These ledgers do not assign all savings to a source line or prove that no other
object uses the same region. Raw profiles and immutable source archives remain
at the receipt-pinned local paths.
