; OwnerCollections.smt2 supplies the Map and Set, including stored-zero handling.
(define-sort State () OCBook)
(declare-datatype Action ((Change (key Int) (amount Int) (admitted Bool))))

(define-fun Initial ((s State)) Bool
  (= s (OCBookOf ((as const (Array Int OCSlot)) OCEmpty)
                 ((as const (Array Int Bool)) false))))
(define-fun Next ((s State) (a Action) (t State)) Bool
  (let ((k (key a)) (v (amount a)))
    (= t (ite (and (admitted a) (>= v 0))
      (ocWriteMember (ocWriteRow s k (OCValue v)) k (> v 0))
      s))))
(define-fun Invariant ((s State)) Bool
  (forall ((i Int)) (and (>= (ocBalance s i) 0)
                         (= (ocMember s i) (> (ocBalance s i) 0)))))
(define-fun Safety ((s State)) Bool
  (forall ((i Int)) (=> (ocMember s i) (ocHas s i))))
(define-fun StoredZero ((s State) (a Action) (t State)) Bool
  (and (= (ocRead t (key a)) (OCValue 0)) (not (ocMember t (key a)))))
; For this cover alone, require a preceding step from a real empty book.
(define-fun Clear ((s State) (a Action) (t State)) Bool
  (and (exists ((u State) (first Action)) (and (Initial u) (Next u first s)))
       (ocMember s (key a)) (not (ocMember t (key a)))))
