; One authenticated desk and one honest vault. Positive deadline tokens
; represent checks that passed at submission. Delivery can still be late.
; Totals are mathematical integers. The two retained tickets are constant
; space even for an arbitrary number of submitted or refused messages.
(declare-datatype Ticket ((Order (serial Int) (units Int) (end Int))))
(declare-datatype State
  ((Book (funds Int) (free Int) (held Int) (paid Int) (drawn Int)
         (due Ticket) (credited Int) (latest Ticket) (paused Bool))))
(declare-datatype Action
  (Setup (Submit (request Ticket)) (Deliver (live Bool)) Unknown
   (Withdraw (amount Int)) (Resolve (evidence Ticket))))

(define-fun Empty () State (Book 0 0 0 0 0 (Order 0 0 0) 0 (Order 0 0 0) false))
(define-fun Initial ((s State)) Bool (= s Empty))
(define-fun Funded () State (Book 100 100 0 0 0 (Order 0 0 0) 0 (Order 0 0 0) false))
(define-fun WellFormed ((q Ticket)) Bool
  (or (= q (Order 0 0 0)) (and (> (serial q) 0) (> (units q) 0) (> (end q) 0))))
(define-fun Invariant ((s State)) Bool
  (and (or (= s Empty) (= (funds s) 100))
       (>= (free s) 0) (>= (held s) 0) (>= (paid s) 0) (>= (drawn s) 0)
       (= (funds s) (+ (free s) (held s) (paid s) (drawn s)))))
(define-fun Backing ((s State)) Bool
  (and (WellFormed (due s)) (WellFormed (latest s))
       (=> (> (held s) 0) (= (held s) (units (due s))))
       (ite (and (> (held s) 0) (distinct (due s) (latest s)))
           (and (< (serial (latest s)) (serial (due s))) (= (credited s) (paid s)))
           (and (= (latest s) (due s)) (= (credited s) (+ (paid s) (held s)))))
       (=> (paused s) (> (held s) 0))))
(define-fun Safety ((s State)) Bool
  (and (<= (paid s) (credited s) (+ (paid s) (held s)))
       (<= (+ (free s) (drawn s) (credited s)) (funds s))))

; A withdrawal can run before or after either message. An arbitrary
; receipt is presented to Resolve, including a stale or missing one.
; Unknown may arrive before delivery. Only the authenticated vault's
; actual current receipt can close the hold for the live ticket.
(define-fun Enabled ((s State) (a Action)) Bool true)
(define-fun Configure ((s State) (a Action) (t State)) Bool
  (and (= a Setup) (= (funds s) 0)))
(define-fun Reserve ((s State) (a Action) (t State)) Bool
  (let ((q (request a)))
    (and ((_ is Submit) a) (= (held s) 0) (> (serial q) (serial (due s)))
         (<= 1 (units q) (free s)) (> (end q) 0))))
(define-fun Credit ((s State) (a Action) (t State)) Bool
  (and ((_ is Deliver) a) (live a) (> (held s) 0)
       (> (serial (due s)) (serial (latest s)))))
(define-fun Pause ((s State) (a Action) (t State)) Bool
  (and (= a Unknown) (> (held s) 0) (not (paused s))))
(define-fun Draw ((s State) (a Action) (t State)) Bool
  (and ((_ is Withdraw) a) (= (drawn s) 0) (<= 1 (amount a) (free s))))
(define-fun Close ((s State) (a Action) (t State)) Bool
  (and ((_ is Resolve) a) (paused s) (= (evidence a) (latest s)) (= (evidence a) (due s))))
(define-fun Reject ((s State) (a Action) (t State)) Bool
  (not (or (Configure s a t) (Reserve s a t) (Credit s a t) (Pause s a t) (Draw s a t) (Close s a t))))

(define-fun hold ((s State) (q Ticket)) State
  (Book (funds s) (- (free s) (units q)) (units q) (paid s) (drawn s)
        q (credited s) (latest s) false))
(define-fun applyCredit ((s State)) State
  (Book (funds s) (free s) (held s) (paid s) (drawn s)
        (due s) (+ (credited s) (units (due s))) (due s) (paused s)))
(define-fun block ((s State)) State
  (Book (funds s) (free s) (held s) (paid s) (drawn s)
        (due s) (credited s) (latest s) true))
(define-fun draw ((s State) (n Int)) State
  (Book (funds s) (- (free s) n) (held s) (paid s) n
        (due s) (credited s) (latest s) (paused s)))
(define-fun settle ((s State)) State
  (Book (funds s) (free s) 0 (+ (paid s) (held s)) (drawn s)
        (due s) (credited s) (latest s) false))
(define-fun Next ((s State) (a Action) (t State)) Bool
  (= t (ite (Configure s a t) Funded
       (ite (Reserve s a t) (hold s (request a))
       (ite (Credit s a t) (applyCredit s)
       (ite (Pause s a t) (block s)
       (ite (Draw s a t) (draw s (amount a))
       (ite (Close s a t) (settle s) s))))))))

; Check admission separately, using the public input and the prestate.
(define-fun Expected ((s State) (a Action)) State
  (match a (
    (Setup (ite (= s Empty) Funded s))
    ((Submit q) (ite (or (not (WellFormed q)) (<= (serial q) (serial (due s)))
                         (> (held s) 0) (> (units q) (free s))) s (hold s q)))
    ((Deliver ok) (ite (or (not ok) (= (held s) 0) (= (due s) (latest s))) s (applyCredit s)))
    (Unknown (ite (= (held s) 0) s (block s)))
    ((Withdraw n) (ite (or (<= n 0) (> n (free s)) (> (drawn s) 0)) s (draw s n)))
    ((Resolve r) (ite (and (paused s) (= r (due s)) (= r (latest s))) (settle s) s)))))
(define-fun NoDoubleCredit ((s State) (a Action) (t State)) Bool
  (and (<= (serial (latest s)) (serial (latest t)))
       (=> (distinct (credited s) (credited t))
           (and (> (serial (latest t)) (serial (latest s)))
                (= (- (credited t) (credited s)) (held s))))))
(define-fun ExactReceipt ((s State) (a Action) (t State)) Bool
  (=> (distinct (paid t) (paid s))
      (and ((_ is Resolve) a) (= (evidence a) (latest s)) (= (latest s) (due s))
           (> (held s) 0) (= (- (paid t) (paid s)) (held s)))))
(define-fun RefusalFrame ((s State) (a Action) (t State)) Bool
  (=> (Reject s a t) (= s t)))
