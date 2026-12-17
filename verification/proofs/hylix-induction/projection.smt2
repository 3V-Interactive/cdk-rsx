; Load OwnerCollections.smt2 and Ledger.smt2 first. Match the exact
; three-key projection, including old replies, to the shared owner laws.
(declare-const x Int)
(declare-const y Int)
(declare-const z Int)
(declare-const a Int)
(declare-const b Int)
(declare-const c Int)
(declare-const q Int)
(declare-const replacement Int)
(declare-const allow Bool)
(declare-const src Int)
(declare-const dst Int)
(declare-const amount Int)

(define-fun valid () Bool
  (and (ocU64 x) (ocU64 y) (ocU64 z) (< x y z) (ocU64 a) (ocU64 b) (ocU64 c)))
(define-fun rows ((va Int) (vb Int) (vc Int)) (Array Int OCSlot)
  (store (store (store ((as const (Array Int OCSlot)) OCEmpty)
                       x (OCValue va)) y (OCValue vb)) z (OCValue vc)))
(define-fun book () OCBook
  (OCBookOf (rows a b c) ((as const (Array Int Bool)) false)))
(define-fun slot ((key Int)) OCSlot
  (ite (= key x) (OCValue a)
    (ite (= key y) (OCValue b)
      (ite (= key z) (OCValue c) OCEmpty))))

(define-fun edited ((key Int) (v Int)) Int
  (ite (and allow (= key q)) replacement v))
(define-fun editLaw () Bool
  (=> (and valid (ocU64 q) (ocU64 replacement))
      (and (= (slot q) (ocRead book q))
           (= (ite allow (OCOld (slot q)) OCRefused)
              (ocReply book q (OCEdit replacement) allow))
           (= (rows (edited x a) (edited y b) (edited z c))
              (ocMap (ocApply book q (OCEdit replacement) allow))))))

; Existing distinct keys. Strict partial debits keep three rows.
; The general ledger would delete a depleted row. Refuse depletion here.
(define-fun eligible () Bool
  (and valid (ocU64 amount) (distinct src dst)
       (distinct (slot src) OCEmpty) (distinct (slot dst) OCEmpty)))
(define-fun source () Int (ocAmount (slot src)))
(define-fun credit () Int (+ amount (ocAmount (slot dst))))
(define-fun accept () Bool
  (and (< 0 amount source) (<= credit 18446744073709551615)))
(define-fun moved ((key Int) (v Int)) Int
  (ite accept (ite (= src key) (- v amount) (ite (= dst key) credit v)) v))
(define-fun restricted () OCBook
  (ite (= amount (ocBalance book src)) book (ocTransfer book src dst amount)))
(define-fun transferLaw () Bool
  (=> eligible
      (and (= accept (and (distinct amount (ocBalance book src))
                          (= (ocStatus book src dst amount) Sent)))
           (= (rows (moved x a) (moved y b) (moved z c)) (ocMap restricted))
           (= (+ a b c) (+ (moved x a) (moved y b) (moved z c)))
           (ocU64 (moved x a)) (ocU64 (moved y b)) (ocU64 (moved z c)))))

; Check witnesses and show why the depletion restriction is necessary.
(define-fun hitZero () Bool
  (and valid allow (= q y) (distinct b 0) (= replacement 0) (= (edited y b) 0)))
(define-fun sent () Bool
  (and eligible accept (= src x) (= dst z) (= credit 18446744073709551615)))
(define-fun depleted () Bool
  (and eligible (not accept) (= amount source)
       (distinct (ocMap restricted) (ocMap (ocTransfer book src dst amount)))))
