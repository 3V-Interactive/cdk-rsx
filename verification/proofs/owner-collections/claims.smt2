; Arbitrary prestate and observations. Each named proposition is checked
; independently. No global assertions are made.
(declare-const b OCBook)
(declare-const k Int)
(declare-const j Int)
(declare-const n Int)
(declare-const op OCOp)
(declare-const allow Bool)
(declare-const p OCTotals)
(declare-const q OCTotals)
(define-fun a () OCBook (ocApply b k op allow))
(define-fun result () OCReply (ocReply b k op allow))

(define-fun Refusal () Bool
  (=> (not allow) (and (= a b) (= result OCRefused))))
(define-fun Frame () Bool
  (=> (distinct k j)
    (and (= (ocRead b j) (ocRead a j)) (= (ocMember b j) (ocMember a j)))))
(define-fun Map () Bool
  (=> (and allow (distinct op OCJoin) (distinct op OCLeave))
    (and (= (ocSet a) (ocSet b)) (= result (OCOld (ocRead b k)))
         (= (ocRead a k)
            (ite (= op OCRemove) OCEmpty
              (ite ((_ is OCPut) op) (OCValue (ocPut op))
                (ite (= (ocRead b k) OCEmpty) OCEmpty (OCValue (ocEdit op)))))))))
(define-fun Membership () Bool
  (=> (and allow (or (= op OCJoin) (= op OCLeave)))
    (and (= (ocMap a) (ocMap b)) (= (ocMember a k) (= op OCJoin))
         (= result (OCChanged (distinct (ocMember a k) (ocMember b k)))))))

; Induction over the length n of a prefix. At each step advance the
; before and after folds independently, using the prior prefix relation.
(define-fun PrefixBase () Bool
  (=> (>= k 0) (= (ocAdjust ocZero b a k 0) ocZero)))
(define-fun PrefixStep () Bool
  (=> (and (>= k 0) (>= n 0) (= q (ocAdjust p b a k n)))
    (= (ocPlus q (ocRow a n)) (ocAdjust (ocPlus p (ocRow b n)) b a k (+ n 1)))))

; Once k has been visited, every subsequent rank includes its contribution.
; This yields strictly ordered ranks for any two present keys in each tree.
(define-fun past ((t OCTotals)) Bool
  (and (>= (ocRows t) (+ (ocRows p) (ite (ocHas b k) 1 0)))
       (>= (ocVotes t) (+ (ocVotes p) (ite (ocMember b k) 1 0)))))
(define-fun RankBase () Bool (past (ocPlus p (ocRow b k))))
(define-fun RankStep () Bool (=> (past q) (past (ocPlus q (ocRow b n)))))

; Downstream example. Compose two distinct admitted edits. Arithmetic
; is mathematical and the transfer checks the u64 credit bound explicitly.
(declare-const amount Int)
(define-fun maxU64 () Int 18446744073709551615)
(define-fun transfer () Bool
  (and (distinct k j) (<= 0 k maxU64) (<= 0 j maxU64)
       (ocHas b k) (ocHas b j) (<= 1 amount (ocBalance b k) maxU64)
       (<= 0 (ocBalance b j)) (<= (+ (ocBalance b j) amount) maxU64)))
(define-fun debit () OCBook (ocApply b k (OCEdit (- (ocBalance b k) amount)) true))
(define-fun paid () OCBook (ocApply debit j (OCEdit (+ (ocBalance debit j) amount)) true))
(define-fun Transfer () Bool
  (=> transfer
    (and (= (ocBalance paid k) (- (ocBalance b k) amount))
         (= (ocBalance paid j) (+ (ocBalance b j) amount))
         (= (ocSet paid) (ocSet b))
         (= (ocAdjust (ocAdjust p b debit k (+ maxU64 1)) debit paid j (+ maxU64 1)) p))))

(define-fun CanTransfer () Bool
  (and transfer (= k 0) (= j maxU64) (= amount maxU64)))
(define-fun CanRefuse () Bool
  (and (not allow) (= op OCRemove) (ocHas b k) (ocMember b k)))
(define-fun CanInsert () Bool
  (and allow (= op (OCPut 0)) (not (ocHas b k)) (ocHas a k)))
(define-fun CanEdit () Bool
  (and allow (= op (OCEdit 1)) (= (ocRead b k) (OCValue 0)) (= (ocRead a k) (OCValue 1))))
(define-fun CanRemove () Bool
  (and allow (= op OCRemove) (ocHas b k) (not (ocHas a k))))
(define-fun CanMark () Bool
  (and allow (= op OCJoin) (not (ocMember b k)) (ocMember a k)))
(define-fun CanUnmark () Bool
  (and allow (= op OCLeave) (ocMember b k) (not (ocMember a k))))
