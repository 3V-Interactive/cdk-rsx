# Neighborhood Tool Library

Our library lends equipment from two branches. Anyone can browse the equipment
and see which items are available. Registered borrowers can check out one item
at a time and see their own loan receipts. Staff register borrowers and list
equipment. Each item has a unique code, a branch, and a display name.

A checkout request has a reference the borrower keeps. Retrying the same request
returns the original receipt. Reusing the reference for a different item is a
conflict. An item can have one current loan. A return names that loan's receipt
and only its borrower or staff can return it. The borrower can return a loan
twice and see the same closed receipt. A delayed repeat return for an earlier
loan leaves a later loan on the same item active.

Use two branches, two sample borrowers, and one staff identity. Seed at least
36 items. The public catalog can be filtered by branch and paged by item code.
Loan details are visible only to the borrower and staff.

## Acceptance cases

1. A visitor pages a branch with at least 18 items, with no gaps or duplicate
   items while the catalog stays unchanged.
2. Staff lists an item and registers a borrower. A visitor cannot do either.
3. Two borrowers contend for the same item. One receives a receipt and the
   other sees the item as borrowed. The winner's exact retry keeps its receipt.
4. A changed-item retry conflicts, and another borrower cannot read or return
   the loan.
5. After a return, another borrower can check out the same item. Retrying the
   old return preserves its original receipt and the new loan stays active.
6. Another item can be borrowed once the current loan is closed. While that
   borrower has an open loan, an attempt to borrow a second item is refused.
