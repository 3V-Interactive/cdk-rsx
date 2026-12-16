; Owner-private logical projection. Keys, amounts, counts and sums use
; mathematical integers. Prefixes visit nonnegative keys in increasing order.
; This library contains no assertions, assumptions or solver commands.
(declare-datatype OCSlot (OCEmpty (OCValue (ocAmount Int))))
(declare-datatype OCOp ((OCPut (ocPut Int)) OCRemove (OCEdit (ocEdit Int)) OCJoin OCLeave))
(declare-datatype OCReply (OCRefused (OCOld (ocOld OCSlot)) (OCChanged (ocChanged Bool))))
(declare-datatype OCBook ((OCBookOf (ocMap (Array Int OCSlot)) (ocSet (Array Int Bool)))))
(declare-datatype OCTotals ((OCTotal (ocRows Int) (ocSum Int) (ocVotes Int))))

(define-fun ocRead ((b OCBook) (k Int)) OCSlot (select (ocMap b) k))
(define-fun ocMember ((b OCBook) (k Int)) Bool (select (ocSet b) k))
(define-fun ocHas ((b OCBook) (k Int)) Bool (distinct (ocRead b k) OCEmpty))
(define-fun ocBalance ((b OCBook) (k Int)) Int
  (ite (ocHas b k) (ocAmount (ocRead b k)) 0))

; An absent Edit obtains no guard. Admission is the owner's decision.
(define-fun ocApply ((b OCBook) (k Int) (op OCOp) (allow Bool)) OCBook
  (ite (not allow) b
    (match op (
      ((OCPut v) (OCBookOf (store (ocMap b) k (OCValue v)) (ocSet b)))
      (OCRemove (OCBookOf (store (ocMap b) k OCEmpty) (ocSet b)))
      ((OCEdit v) (ite (ocHas b k)
        (OCBookOf (store (ocMap b) k (OCValue v)) (ocSet b)) b))
      (OCJoin (OCBookOf (ocMap b) (store (ocSet b) k true)))
      (OCLeave (OCBookOf (ocMap b) (store (ocSet b) k false)))))))

(define-fun ocReply ((b OCBook) (k Int) (op OCOp) (allow Bool)) OCReply
  (ite (not allow) OCRefused
    (ite (= op OCJoin) (OCChanged (not (ocMember b k)))
      (ite (= op OCLeave) (OCChanged (ocMember b k)) (OCOld (ocRead b k))))))

(define-fun ocZero () OCTotals (OCTotal 0 0 0))
(define-fun ocRow ((b OCBook) (i Int)) OCTotals
  (OCTotal (ite (ocHas b i) 1 0) (ocBalance b i) (ite (ocMember b i) 1 0)))
(define-fun ocPlus ((p OCTotals) (q OCTotals)) OCTotals
  (OCTotal (+ (ocRows p) (ocRows q)) (+ (ocSum p) (ocSum q)) (+ (ocVotes p) (ocVotes q))))
(define-fun ocDelta ((b OCBook) (a OCBook) (k Int)) OCTotals
  (let ((new (ocRow a k)) (old (ocRow b k)))
    (OCTotal (- (ocRows new) (ocRows old))
             (- (ocSum new) (ocSum old))
             (- (ocVotes new) (ocVotes old)))))

; p folds the rows in [0,n) before the operation. The result is the same
; prefix after a point update at k. At n=2^64 this covers every u64 key.
(define-fun ocAdjust ((p OCTotals) (b OCBook) (a OCBook) (k Int) (n Int)) OCTotals
  (ite (< k n) (ocPlus p (ocDelta b a k)) p))

; Rechain (Keys, Keys) on (Map, Set), selecting the same ordered pair in
; both fields. Skip equal projections, apply selected rows before membership.
(define-fun ocWriteRow ((b OCBook) (k Int) (slot OCSlot)) OCBook
  (ite (= slot (ocRead b k)) b
    (ocApply b k (ite (= slot OCEmpty) OCRemove (OCPut (ocAmount slot))) true)))
(define-fun ocWriteMember ((b OCBook) (k Int) (member Bool)) OCBook
  (ite (= member (ocMember b k)) b (ocApply b k (ite member OCJoin OCLeave) true)))
(define-fun ocPair ((b OCBook) (src Int) (dst Int) (x OCSlot) (y OCSlot)
                    (mx Bool) (my Bool) (accepted Bool)) OCBook
  (ite (and accepted (distinct src dst))
    (let ((rows (ocWriteRow (ocWriteRow b src x) dst y)))
      (ocWriteMember (ocWriteMember rows src mx) dst my))
    b))
