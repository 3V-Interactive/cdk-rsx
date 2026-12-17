; Representation induction for the loss-tolerant suffix of a growing history.
; Positions are zero-based. n is the old history length, c a fixed limit.
; Given the inductive representation of the old queue, one commit appends
; one value and drops overflow at the front. Non-commits leave both unchanged.
(set-logic QF_LIA)
(declare-const c Int)
(declare-const n Int)
(declare-const i Int)
(assert (and (>= c 0) (>= n 0)))
(define-fun kept ((size Int)) Int (ite (< size c) size c))
(define-fun old () Int (kept n))
(define-fun cut () Int (ite (= old c) 1 0))
(define-fun new () Int (- (+ old 1) cut))
(define-fun from () Int (+ i cut))
(define-fun source () Int (ite (= from old) n (+ (- n old) from)))
(define-fun expected () Int (+ (- (+ n 1) (kept (+ n 1))) i))
(push)
; Initial queue and suffix are empty for any capacity.
(assert (not (= (kept 0) 0)))
(check-sat)
(pop)
(push)
; Step preserves the length even at c = 0.
(assert (not (and (= new (kept (+ n 1))) (<= 0 new) (<= new c))))
(check-sat)
(pop)
(assert (and (<= 0 i) (< i new)))
(push)
; Step preserves every projected position. Equal origin implies equal
; payload for any element type, including repeated elements.
(assert (not (and (<= 0 from) (<= from old) (= source expected))))
(check-sat)
(pop)
(push)
; A nonempty suffix can retain an earlier element as well as a new one.
(assert (and (< from old) (= cut 1)))
(check-sat)
(pop)
(push)
; Dropping the newest entry instead selects the wrong origin on overflow.
(assert (and (= cut 1) (not (= (+ (- n old) i) expected))))
(check-sat)
(pop)
