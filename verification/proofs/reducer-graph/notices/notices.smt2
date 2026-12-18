(declare-datatype State ((Book (last Int) (count Int))))
(declare-datatype Action ((Publish (serial Int) (label Int))))
(define-fun Initial ((s State)) Bool (= s (Book 0 0)))
(define-fun Invariant ((s State)) Bool (<= 0 (count s) (last s)))
(define-fun Empty ((s State)) Bool (= (= (count s) 0) (= (last s) 0)))
(define-fun Safety ((s State)) Bool (and (>= (last s) 0) (<= (count s) (last s))))
(define-fun Append ((s State) (a Action) (t State)) Bool
  (and (> (serial a) (last s)) (or (= (label a) 0) (= (label a) 5))))
(define-fun Reject ((s State) (a Action) (t State)) Bool (not (Append s a t)))
(define-fun Once ((s State) (a Action) (t State)) Bool
  (=> (distinct s t) (and (> (last t) (last s)) (= (last t) (serial a)) (= (count t) (+ (count s) 1)))))
(define-fun RefusalFrame ((s State) (a Action) (t State)) Bool
  (=> (or (<= (serial a) (last s)) (<= 1 (label a) 4)) (= t s)))
(define-fun Next ((s State) (a Action) (t State)) Bool
  (and (<= 0 (serial a)) (<= 0 (label a) 5)
    (= t (ite (Append s a t) (Book (serial a) (+ 1 (count s))) s))))
; Specify the public input domain and the expected result independently of Next.
(define-fun Enabled ((s State) (a Action)) Bool
  (and (>= (serial a) 0) (<= 0 (label a) 5)))
(define-fun Expected ((s State) (a Action)) State
  (ite (or (<= (serial a) (last s)) (<= 1 (label a) 4))
       s (Book (serial a) (+ (count s) 1))))
