; One outstanding settlement at a time. Values and operation numbers
; are mathematical integers. The initial deposit can have any positive size.
(declare-datatype State
  ((Book (deposit Int) (available Int) (held Int) (paid Int) (ticket Int))))
(declare-datatype Action
  ((Request (amount Int)) (Confirm (receipt Int)) (Decline (rejection Int)) Unknown))

(define-fun canReserve ((s State) (n Int)) Bool
  (and (= (held s) 0) (< 0 n) (<= n (available s))))

(define-fun applyAction ((s State) (a Action)) State
  (match a (
    ((Request n)
      (ite (canReserve s n)
        (Book (deposit s) (- (available s) n) n (paid s) (+ (ticket s) 1))
        s))
    ((Confirm id)
      (ite (and (> (held s) 0) (= id (ticket s)))
        (Book (deposit s) (available s) 0 (+ (paid s) (held s)) (ticket s))
        s))
    ((Decline id)
      (ite (and (> (held s) 0) (= id (ticket s)))
        (Book (deposit s) (+ (available s) (held s)) 0 (paid s) (ticket s))
        s))
    (Unknown s))))
