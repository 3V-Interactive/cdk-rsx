; Include after OwnerCollections.smt2. No application State or Action required.
; A gate and two nested owners each see only their own input and the action.
; First refusal wins: 1 closed gate, 2 stale row, 3 stale index, 0 accepted.
(define-fun oiReason ((s OCBook) (k Int) (gate Bool) (row OCSlot) (bit Bool)) Int
  (ite (not gate) 1
    (ite (distinct (ocRead s k) row) 2
      (ite (distinct (ocMember s k) bit) 3 0))))

; A stored zero is present but unindexed. Full array equality also constrains
; every untouched key. Do not use ocWriteRow/ocWriteMember in this oracle.
(define-fun oiExpected ((s OCBook) (k Int) (v Int) (allow Bool)) OCBook
  (ite (and allow (>= v 0))
    (OCBookOf (store (ocMap s) k (OCValue v)) (store (ocSet s) k (> v 0)))
    s))

(define-fun oiAgrees ((s OCBook) (t OCBook) (k Int) (v Int) (gate Bool)
                      (row OCSlot) (bit Bool) (reason Int)) Bool
  (and (>= v 0) (= reason (oiReason s k gate row bit))
       (= t (oiExpected s k v (= reason 0)))))
