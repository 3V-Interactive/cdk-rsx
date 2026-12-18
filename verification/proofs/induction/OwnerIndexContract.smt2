; Load OwnerCollections, OwnerIndex and IndexedOwner before this adapter.
(define-fun Enabled ((s State) (a Action)) Bool true)
(define-fun Expected ((s State) (a Action)) State
  (oiExpected s (key a) (amount a) (admitted a)))
(define-fun Exact ((s State) (a Action) (t State)) Bool
  (= t (Expected s a)))
(define-fun Fund ((s State) (a Action) (t State)) Bool
  (and (admitted a) (> (amount a) 0) (ocMember t (key a))))
(define-fun Denied ((s State) (a Action) (t State)) Bool
  (and (not (admitted a)) (distinct (ocRead s (key a)) (OCValue (amount a))) (= s t)))

; Connect the observed first refusal AND both poststates to the very same
; transition checked by induction. Concrete native values are u64.
(define-fun Observed ((s State) (t State) (k Int) (v Int) (gate Bool)
                      (row OCSlot) (bit Bool) (reason Int)) Bool
  (and (oiAgrees s t k v gate row bit reason)
       (Next s (Change k v (= reason 0)) t)))

; Classify first refusal independently, for any action witnesses. For a
; nonnegative write, their conjunction refines the abstract admission bit.
(define-fun Admission ((s State) (a Action) (t State)) Bool
  (forall ((gate Bool) (row OCSlot) (bit Bool))
    (let ((sameRow (= row (ocRead s (key a))))
          (sameBit (= bit (ocMember s (key a))))
          (r (oiReason s (key a) gate row bit)))
      (and (= (= r 1) (not gate))
           (= (= r 2) (and gate (not sameRow)))
           (= (= r 3) (and gate sameRow (not sameBit)))
           (= (= r 0) (and gate sameRow sameBit))
           (=> (and (>= (amount a) 0) (= (admitted a) (and gate sameRow sameBit)))
               (Observed s t (key a) (amount a) gate row bit r))))))
