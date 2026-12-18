; Include OwnerCollections.smt2 first. An OCWindow selects one tree and
; two independent Rust-style bounds. The unsigned domain is [0,end).
(declare-datatype OCTree (OCRows OCMembers))
(declare-datatype OCBound (OCUnbounded (OCIncluded (ocInc Int)) (OCExcluded (ocExc Int))))
(declare-datatype OCWindow ((OCRange (ocTree OCTree) (ocLow OCBound) (ocHigh OCBound))))
(declare-datatype OCChoice (OCNone (OCKey (ocKey Int))))

(define-fun ocInRange ((w OCWindow) (i Int)) Bool
  (and (match (ocLow w) ((OCUnbounded true) ((OCIncluded x) (>= i x)) ((OCExcluded x) (> i x))))
       (match (ocHigh w) ((OCUnbounded true) ((OCIncluded x) (<= i x)) ((OCExcluded x) (< i x))))))
(define-fun ocHit ((b OCBook) (w OCWindow) (i Int)) Bool
  (and (ocInRange w i) (ite (= (ocTree w) OCRows) (ocHas b i) (ocMember b i))))

; Left fold from OCNone in increasing key order. An absent key is a no-op.
(define-fun ocScan ((b OCBook) (w OCWindow) (best OCChoice) (i Int)) OCChoice
  (ite (and (= best OCNone) (ocHit b w i)) (OCKey i) best))

; The choice must be a real hit, and must beat or equal each challenger.
; ocFirstAt is the quantifier-free instance for one arbitrary challenger.
(define-fun ocFirstAt ((b OCBook) (w OCWindow) (end Int) (best OCChoice) (i Int)) Bool
  (and (or (= best OCNone)
           (and (<= 0 (ocKey best)) (< (ocKey best) end) (ocHit b w (ocKey best))))
       (=> (and (<= 0 i) (< i end) (ocHit b w i))
           (and (distinct best OCNone) (<= (ocKey best) i)))))
(define-fun ocFirst ((b OCBook) (w OCWindow) (end Int) (best OCChoice)) Bool
  (forall ((i Int)) (ocFirstAt b w end best i)))

; Pass the selected key to remove, or use pop_first on an unbounded window.
; The caller establishes ocFirst before using this operation.
(define-fun ocPop ((b OCBook) (w OCWindow) (best OCChoice)) OCBook
  (ite (= best OCNone) b
    (ocApply b (ocKey best) (ite (= (ocTree w) OCRows) OCRemove OCLeave) true)))

; One side per book. Use an increasing, non-wrapping arrival number per
; price. Complement the price field alone for bids so ties keep FIFO order.
(define-fun ocU32 ((x Int)) Bool (<= 0 x 4294967295))
(define-fun ocPriceKey ((bid Bool) (price Int) (arrival Int)) Int
  (+ (* (ite bid (- 4294967295 price) price) 4294967296) arrival))
(define-fun ocCrossing ((bid Bool) (limit Int)) OCWindow
  (OCRange OCRows OCUnbounded (OCIncluded (ocPriceKey bid limit 4294967295))))
