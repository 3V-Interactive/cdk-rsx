; Load OwnerCollections.smt2 and Ledger.smt2. A transfer uses the edit plan
; from Ledger.smt2. Opening balance and two cumulative counters are ghost
; state for one arbitrary account. The transfer never reads these counters.
(declare-const watch Int)
(declare-datatype State ((View (book OCBook) (opening Int) (incoming Int) (outgoing Int))))
(declare-datatype Action ((Send (src Int) (dst Int) (units Int))))

(define-fun WellFormed ((b OCBook)) Bool
  (forall ((i Int)) (=> (ocU64 i) (and (ocU64 (ocBalance b i)) (ocIndexed b i)))))
(define-fun Initial ((s State)) Bool
  (and (ocU64 watch) (WellFormed (book s))
       (= (opening s) (ocBalance (book s) watch)) (= (incoming s) 0) (= (outgoing s) 0)))

; Independent capacity and refusal rules for the observer. No equal-account
; action moves funds, including an equal-account transfer of zero units.
(define-fun rule ((b OCBook) (a Action)) OCStatus
  (ite (= (src a) (dst a)) SameAccount
    (ite (= (units a) 0) Zero
      (ite (< (ocBalance b (src a)) (units a)) Insufficient
        (ite (< (- 18446744073709551615 (ocBalance b (dst a))) (units a)) Overflow Sent)))))

; The public input domain includes requests that must be refused.
; Compute the required successor from the logical transfer and the
; observer's independent rule, before introducing the two-edit plan.
(define-fun Enabled ((s State) (a Action)) Bool
  (and (ocU64 (src a)) (ocU64 (dst a)) (ocU64 (units a))))
(define-fun Expected ((s State) (a Action)) State
  (let ((q (ite (= (rule (book s) a) Sent) (units a) 0)))
    (View (ocTransfer (book s) (src a) (dst a) (units a)) (opening s)
          (ite (= (dst a) watch) (+ (incoming s) q) (incoming s))
          (ite (= (src a) watch) (+ (outgoing s) q) (outgoing s)))))

(define-fun applyPlan ((b OCBook) (a Action)) OCBook
  (let ((x (src a)) (y (dst a)) (q (units a)))
    (ite (= (ocStatus b x y q) Sent)
      (ocApplyPlan b x y (- (ocBalance b x) q) (+ (ocBalance b y) q) (= (ocBalance b y) 0))
      b)))
(define-fun Next ((s State) (a Action) (t State)) Bool
  (let ((sent (= (rule (book s) a) Sent)))
    (and (ocU64 (src a)) (ocU64 (dst a)) (ocU64 (units a))
         (= t (View (applyPlan (book s) a) (opening s)
                 (+ (incoming s) (ite (and sent (= watch (dst a))) (units a) 0))
                 (+ (outgoing s) (ite (and sent (= watch (src a))) (units a) 0)))))))

(define-fun Invariant ((s State)) Bool
  (and (ocU64 watch) (WellFormed (book s)) (ocU64 (opening s))
       (>= (incoming s) 0) (>= (outgoing s) 0)
       (= (+ (ocBalance (book s) watch) (outgoing s)) (+ (opening s) (incoming s)))))
(define-fun Safety ((s State)) Bool
  (let ((available (+ (opening s) (incoming s))))
    (and (<= (outgoing s) available)
         (= (ocMember (book s) watch) (< (outgoing s) available))
         (= (ocBalance (book s) watch) (- available (outgoing s))))))

; These additional step obligations compare the plan with the logical
; transfer, check refusal priority and preserve every unrelated slot and bit.
(define-fun Decision ((s State) (a Action) (t State)) Bool
  (and (= (ocStatus (book s) (src a) (dst a) (units a)) (rule (book s) a))
       (=> (distinct (rule (book s) a) Sent) (= t s))))
(define-fun MatchesTransfer ((s State) (a Action) (t State)) Bool
  (= (book t) (ocTransfer (book s) (src a) (dst a) (units a))))
(define-fun ExactMovement ((s State) (a Action) (t State)) Bool
  (let ((x (src a)) (y (dst a)) (q (units a)))
    (=> (= (rule (book s) a) Sent)
      (and (= (- (ocBalance (book s) x) (ocBalance (book t) x)) q)
           (= (- (ocBalance (book t) y) (ocBalance (book s) y)) q)))))
(define-fun Frame ((s State) (a Action) (t State)) Bool
  (=> (and (distinct watch (src a)) (distinct watch (dst a)))
    (and (= (ocRead (book s) watch) (ocRead (book t) watch))
         (= (ocMember (book s) watch) (ocMember (book t) watch)))))

; Concrete books keep the quantified witness queries small. These predicates
; never restrict the symbolic base, step, guarantees or consequence.
(define-fun single ((v Int)) OCBook
  (OCBookOf (store ((as const (Array Int OCSlot)) OCEmpty) 0 (OCValue v))
            (store ((as const (Array Int Bool)) false) 0 true)))
; Starting with a stored zero, fund the watched account, spend it in two
; parts across a refused overdraft and return funds to its now missing row.
(define-fun FundZero ((s State) (a Action) (t State)) Bool
  (and (= watch 1)
       (= (book s) (OCBookOf (store (ocMap (single 5)) 1 (OCValue 0)) (ocSet (single 5))))
       (= a (Send 0 1 5)) (= (rule (book s) a) Sent)))
(define-fun Partial ((s State) (a Action) (t State)) Bool
  (and (= a (Send 1 2 2)) (= (rule (book s) a) Sent) (= (ocBalance (book t) watch) 3)))
(define-fun Overdraft ((s State) (a Action) (t State)) Bool
  (and (= a (Send 1 0 4)) (= (rule (book s) a) Insufficient)))
(define-fun Exhaust ((s State) (a Action) (t State)) Bool
  (and (= a (Send 1 0 3)) (= (rule (book s) a) Sent) (not (ocHas (book t) watch))))
(define-fun Refund ((s State) (a Action) (t State)) Bool
  (and (= a (Send 2 1 2)) (= (rule (book s) a) Sent)
       (= (incoming t) 7) (= (outgoing t) 5) (= (ocBalance (book t) watch) 2)))
(define-fun Maximum ((s State) (a Action) (t State)) Bool
  (and (= watch 18446744073709551615) (= a (Send 0 watch 18446744073709551615))
       (= (book s) (single 18446744073709551615))
       (= (rule (book s) a) Sent) (not (ocHas (book s) watch))))
(define-fun ReturnMaximum ((s State) (a Action) (t State)) Bool
  (and (= a (Send watch 0 18446744073709551615)) (= (rule (book s) a) Sent)))
(define-fun PastMaximum ((s State) (a Action) (t State)) Bool
  (and (Maximum s a t) (> (incoming t) 18446744073709551615)))
(define-fun NoRoom ((s State) (a Action) (t State)) Bool
  (and (= watch 0) (= a (Send 1 0 1))
       (= (book s) (ocFund (single 18446744073709551615) 1 1))
       (= (rule (book s) a) Overflow)))
(define-fun Self ((s State) (a Action) (t State)) Bool
  (and (= watch 0) (= (book s) (single 1)) (= a (Send 0 0 0))
       (= (rule (book s) a) SameAccount)))
(define-fun NoUnits ((s State) (a Action) (t State)) Bool
  (and (= watch 0) (= (book s) (single 1)) (= a (Send 0 1 0))
       (= (rule (book s) a) Zero)))
