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

; Two distinct keys selected in the same order for map and set.
; Full array equality covers all unrelated keys, including absent entries.
(declare-const leftSlot OCSlot)
(declare-const rightSlot OCSlot)
(declare-const leftMark Bool)
(declare-const rightMark Bool)
(define-fun PairInstall () Bool
  (= (ocPair b k j leftSlot rightSlot leftMark rightMark allow)
     (ite (and allow (distinct k j))
       (OCBookOf (store (store (ocMap b) k leftSlot) j rightSlot)
                 (store (store (ocSet b) k leftMark) j rightMark)) b)))

; A sparse balance map and its funded-account index, written together.
; Prove an arbitrary two-key change by composing the single-key prefix laws.
(define-fun validAction () Bool
  (and (ocU64 k) (ocU64 j) (ocU64 amount)
       (ocU64 (ocBalance b k)) (ocU64 (ocBalance b j))))
(define-fun moved () OCBook (ocTransfer b k j amount))
(define-fun sent () Bool (= (ocStatus b k j amount) Sent))
(define-fun maySend () Bool
  (and (distinct k j) (<= 1 amount (ocBalance b k))
       (<= amount (- maxU64 (ocBalance b j)))))
(define-fun LedgerAdmission () Bool
  (=> validAction (and (= sent maySend) (=> (not maySend) (= moved b)))))
(define-fun LedgerRefusals () Bool
  (=> validAction
    (let ((status (ocStatus b k j amount)))
      (and (= (= status SameAccount) (= k j))
           (= (= status Zero) (and (distinct k j) (= amount 0)))
           (= (= status Insufficient) (and (distinct k j) (> amount (ocBalance b k))))
           (= (= status Overflow)
              (and (distinct k j) (<= 1 amount (ocBalance b k))
                   (> amount (- maxU64 (ocBalance b j)))))))))
(define-fun LedgerFrame () Bool
  (=> (and (distinct n k) (distinct n j))
      (and (= (ocRead moved n) (ocRead b n)) (= (ocMember moved n) (ocMember b n)))))
(define-fun LedgerIndex () Bool
  (=> (and validAction (ocIndexed b n)) (ocIndexed moved n)))
(define-fun LedgerBalances () Bool
  (=> (and validAction maySend)
    (let ((left (- (ocBalance b k) amount)) (right (+ (ocBalance b j) amount)))
      (and (= (ocRead moved k) (ite (= left 0) OCEmpty (OCValue left)))
           (= (ocRead moved j) (OCValue right)) (ocU64 left) (ocU64 right)))))
; Changing one account at a time agrees with changing both fields in order.
(define-fun LedgerPair () Bool
  (=> validAction
    (let ((left (- (ocBalance b k) amount)) (right (+ (ocBalance b j) amount)))
      (= moved (ocPair b k j (ite (> left 0) (OCValue left) OCEmpty) (OCValue right)
                       (> left 0) true maySend)))))
; The direct plan relies on coherent membership at the two affected keys.
; Neither the edit nor the conditional set updates may change the result.
(define-fun LedgerPlan () Bool
  (=> (and validAction maySend (ocIndexed b k) (ocIndexed b j))
    (= moved (ocApplyPlan b k j (- (ocBalance b k) amount)
                         (+ (ocBalance b j) amount) (= (ocBalance b j) 0)))))
(define-fun LedgerSupply () Bool
  (=> (and validAction maySend)
    (let ((mid (ocFund b k (- (ocBalance b k) amount))))
      (= (ocSum (ocAdjust (ocAdjust p b mid k (+ maxU64 1)) mid moved j (+ maxU64 1)))
         (ocSum p)))))
; Spending the whole credit removes the row. In particular, if the
; destination started as a stored zero it ends as a missing row.
(define-fun LedgerRoundTrip () Bool
  (=> (and validAction maySend (ocIndexed b k) (ocIndexed b j))
      (and (= (ocStatus moved j k amount) Sent)
           (= (ocTransfer moved j k amount)
              (ite (= (ocRead b j) (OCValue 0)) (ocApply b j OCRemove true) b)))))
(define-fun CanMove () Bool
  (and validAction (ocIndexed b k) (ocIndexed b j) sent
       (= amount maxU64) (not (ocHas b j)) (not (ocHas moved k)) (ocMember moved j)))
(define-fun CanOverflow () Bool
  (and validAction (distinct k j) (= amount 1) (= (ocBalance b j) maxU64)
       (= (ocStatus b k j amount) Overflow)))
(define-fun CanClearStoredZero () Bool
  (and validAction maySend (ocIndexed b k) (ocIndexed b j)
       (= (ocRead b j) (OCValue 0)) (not (ocHas (ocTransfer moved j k amount) j))))
(define-fun CanKeepMembership () Bool
  (and validAction maySend (ocIndexed b k) (ocIndexed b j)
       (< amount (ocBalance b k)) (> (ocBalance b j) 0) (= (ocSet b) (ocSet moved))))

; Any prefix length, observer and choice. The fold always constructs a
; witness. Quantifying j after induction yields ocFirst at every length.
(declare-const w OCWindow)
(declare-const best OCChoice)
(declare-const other OCChoice)
(define-fun width () Int (+ maxU64 1))
(define-fun RangeExact () Bool
  (= (ocHit b w j)
     (and (ite (= (ocTree w) OCMembers) (ocMember b j) (distinct (ocRead b j) OCEmpty))
          (=> ((_ is OCIncluded) (ocLow w)) (<= (ocInc (ocLow w)) j))
          (=> ((_ is OCExcluded) (ocLow w)) (<= (+ (ocExc (ocLow w)) 1) j))
          (=> ((_ is OCIncluded) (ocHigh w)) (<= j (ocInc (ocHigh w))))
          (=> ((_ is OCExcluded) (ocHigh w)) (<= j (- (ocExc (ocHigh w)) 1))))))
(define-fun FirstBase () Bool (ocFirstAt b w 0 OCNone j))
(define-fun FirstStep () Bool
  (=> (and (>= n 0) (ocFirstAt b w n best j))
      (ocFirstAt b w (+ n 1) (ocScan b w best n) j)))
(define-fun FirstExists () Bool
  (=> (ocFirst b w n best)
      (= (distinct best OCNone) (exists ((i Int)) (and (<= 0 i) (< i n) (ocHit b w i))))))
(define-fun FirstUnique () Bool
  (=> (and (ocFirst b w n best) (ocFirst b w n other)) (= best other)))
(define-fun FirstFrame () Bool
  (=> (and (ocFirst b w n best) (not (ocInRange w k)))
      (and (ocFirst a w n best)
           (=> (distinct best OCNone) (= (ocRead a (ocKey best)) (ocRead b (ocKey best)))))))
(define-fun popped () OCBook (ocPop b w best))
(define-fun PopFrame () Bool
  (= popped
     (ite (= best OCNone) b
       (ite (= (ocTree w) OCRows)
            (OCBookOf (store (ocMap b) (ocKey best) OCEmpty) (ocSet b))
            (OCBookOf (ocMap b) (store (ocSet b) (ocKey best) false))))))
(define-fun PopProgress () Bool
  (=> (and (ocFirst b w n best) (ocFirst popped w n other) (distinct other OCNone))
      (and (distinct best OCNone) (< (ocKey best) (ocKey other)))))

(declare-const bid Bool)
(declare-const limit Int)
(declare-const price Int)
(declare-const arrival Int)
(declare-const rival Int)
(declare-const rivalArrival Int)
(define-fun orderKey () Int (ocPriceKey bid price arrival))
(define-fun rivalKey () Int (ocPriceKey bid rival rivalArrival))
(define-fun orders () Bool (and (ocU32 price) (ocU32 arrival) (ocU32 rival) (ocU32 rivalArrival)))
(define-fun precedes () Bool
  (or (ite bid (> price rival) (< price rival)) (and (= price rival) (< arrival rivalArrival))))
(define-fun PriceOrder () Bool
  (=> orders
      (and (ocU64 orderKey) (= (< orderKey rivalKey) precedes)
           (= (= orderKey rivalKey) (and (= price rival) (= arrival rivalArrival))))))
(define-fun PriceLimit () Bool
  (=> (and (ocU32 price) (ocU32 arrival) (ocU32 limit))
      (= (ocInRange (ocCrossing bid limit) orderKey) (ite bid (>= price limit) (<= price limit)))))
; A crossing rival in the map cannot be skipped in favour of a worse order.
(define-fun competitive () Bool
  (and orders (ocU32 limit) (distinct orderKey rivalKey)
       (ocFirst b (ocCrossing bid limit) width (OCKey orderKey))
       (ocHas b rivalKey) (ite bid (>= rival limit) (<= rival limit))))
(define-fun PricePriority () Bool
  (=> competitive (and (ocHas b orderKey) precedes)))

(define-fun CanScanEmpty () Bool
  (and (= w (OCRange OCRows (OCExcluded 0) (OCIncluded 1))) (ocHas b 0)
       (ocFirst b w width OCNone) (= (ocScan b w OCNone 0) OCNone)))
(define-fun CanScanZero () Bool
  (and (= w (OCRange OCRows (OCIncluded maxU64) (OCIncluded maxU64)))
       (= (ocRead b maxU64) (OCValue 0)) (ocFirst b w maxU64 OCNone)
       (ocFirst b w width (ocScan b w OCNone maxU64))
       (= (ocScan b w OCNone maxU64) (OCKey maxU64))
       (= k 0) allow (= op (OCPut 1)) (not (ocHas b k)) (ocHas a k)
       (ocFirst a w width (OCKey maxU64))))
(define-fun CanPopMember () Bool
  (and (= w (OCRange OCMembers OCUnbounded OCUnbounded)) (= best (OCKey 0))
       (ocFirst b w width best) (ocFirst popped w width (OCKey 1)) (not (ocHas b 0))))
(define-fun CanBidTie () Bool
  (and competitive bid (= price limit rival 0) (= arrival 0) (= rivalArrival 4294967295)))
(define-fun CanAskImprovement () Bool
  (and competitive (not bid) (= price 0) (= rival limit 4294967295)
       (= arrival 4294967295) (= rivalArrival 0)))
