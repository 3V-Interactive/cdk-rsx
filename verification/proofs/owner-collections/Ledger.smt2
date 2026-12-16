; A pure transfer over an OCBook. The set indexes strictly positive balances.
; A stored zero and a missing row have the same balance but different slots.
; The immutable action is (from, to, amount), all unsigned 64-bit quantities.
(declare-datatype OCStatus (Sent SameAccount Zero Insufficient Overflow))
(define-fun ocU64 ((n Int)) Bool (<= 0 n 18446744073709551615))
(define-fun ocIndexed ((book OCBook) (k Int)) Bool
  (= (ocMember book k) (> (ocBalance book k) 0)))

(define-fun ocStatus ((b OCBook) (src Int) (dst Int) (units Int)) OCStatus
  (ite (= src dst) SameAccount
    (ite (= units 0) Zero
      (ite (> units (ocBalance b src)) Insufficient
        (ite (ocU64 (+ (ocBalance b dst) units)) Sent Overflow)))))

; Remove spent rows. Apply both parts of the index change to the same key.
(define-fun ocFund ((b OCBook) (k Int) (v Int)) OCBook
  (let ((row (ocApply b k (ite (= v 0) OCRemove (OCPut v)) true)))
    (ocApply row k (ite (= v 0) OCLeave OCJoin) true)))
(define-fun ocTransfer ((b OCBook) (src Int) (dst Int) (units Int)) OCBook
  (ite (= (ocStatus b src dst units) Sent)
    (ocFund (ocFund b src (- (ocBalance b src) units))
            dst (+ (ocBalance b dst) units))
    b))

; A direct plan uses an edit for a partial debit. Touch the funded set only
; for an exhausted source and a newly funded destination, including stored zero.
(define-fun ocApplyPlan ((b OCBook) (src Int) (dst Int) (remaining Int)
                         (credited Int) (newlyFunded Bool)) OCBook
  (let ((debit (ocApply b src (ite (= remaining 0) OCRemove (OCEdit remaining)) true)))
    (let ((rows (ocApply debit dst (OCPut credited) true)))
      (let ((unmarked (ocApply rows src OCLeave (= remaining 0))))
        (ocApply unmarked dst OCJoin newlyFunded)))))
