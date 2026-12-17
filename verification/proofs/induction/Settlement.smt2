; Confirm and Decline stand for definitive, authenticated outcomes.
; Lost replies keep the reservation. A peer and its effects are outside this model.
(define-fun Initial ((s State)) Bool
  (and (> (deposit s) 0) (= s (Book (deposit s) (deposit s) 0 0 0))))

(define-fun Next ((s State) (a Action) (t State)) Bool
  (= t (applyAction s a)))

; Safety alone loses the relation between funds in different buckets.
(define-fun Invariant ((s State)) Bool
  (and (> (deposit s) 0)
       (>= (available s) 0) (>= (held s) 0) (>= (paid s) 0)
       (= (deposit s) (+ (available s) (held s) (paid s)))))

(define-fun Safety ((s State)) Bool
  (<= (+ (paid s) (held s)) (deposit s)))

(define-fun Reserve ((s State) (a Action) (t State)) Bool
  (and (= a (Request (deposit s))) (= (available t) 0) (= (held t) (deposit s))))

(define-fun Refuse ((s State) (a Action) (t State)) Bool
  (and (= a (Request (+ 1 (available s)))) (= t s)))

(define-fun Complete ((s State) (a Action) (t State)) Bool
  (and (= a (Confirm (ticket s))) (> (ticket s) 0) (> (paid t) (paid s))))

(define-fun Uncertain ((s State) (a Action) (t State)) Bool
  (and (> (held s) 0) (= a Unknown) (= s t)))
