; Load OwnerCollections.smt2 first. Watch one arbitrary key throughout a
; history. Only the reference slot and bit depend on this choice. Neither
; the initial book nor any action is restricted by the observer.
(declare-const watch Int)
(declare-datatype State ((View (book OCBook) (slot OCSlot) (marked Bool))))
(declare-datatype Action ((Point (key Int) (op OCOp) (admitted Bool))))

; Replay the projection of the history on this key with two scalar registers.
; In particular an edit cannot create a row, and a stored zero can be edited.
(define-fun touches ((a Action)) Bool (and (admitted a) (= (key a) watch)))
(define-fun newSlot ((s State) (a Action)) OCSlot
  (ite (touches a)
    (match (op a) (
      ((OCPut v) (OCValue v))
      (OCRemove OCEmpty)
      ((OCEdit v) (ite (= (slot s) OCEmpty) OCEmpty (OCValue v)))
      (OCJoin (slot s))
      (OCLeave (slot s))))
    (slot s)))
(define-fun newBit ((s State) (a Action)) Bool
  (ite (and (touches a) (or (= (op a) OCJoin) (= (op a) OCLeave)))
    (= (op a) OCJoin)
    (marked s)))

(define-fun Initial ((s State)) Bool
  (and (= (slot s) (select (ocMap (book s)) watch))
       (= (marked s) (select (ocSet (book s)) watch))))
; Every combination of key, operation and permission must have a successor.
(define-fun Enabled ((s State) (a Action)) Bool true)
(define-fun Next ((s State) (a Action) (t State)) Bool
  (= t (View (ocApply (book s) (key a) (op a) (admitted a))
             (newSlot s a) (newBit s a))))
(define-fun Invariant ((s State)) Bool
  (and (= (ocRead (book s) watch) (slot s))
       (= (ocMember (book s) watch) (marked s))))
(define-fun Safety ((s State)) Bool
  (and (= (ocHas (book s) watch) (distinct (slot s) OCEmpty))
       (= (ocBalance (book s) watch) (ite (= (slot s) OCEmpty) 0 (ocAmount (slot s))))
       (= (ocMember (book s) watch) (marked s))))
(define-fun ExactReply ((s State) (a Action) (t State)) Bool
  (=> (= (key a) watch)
    (= (ocReply (book s) (key a) (op a) (admitted a))
       (ite (not (admitted a)) OCRefused
         (ite (or (= (op a) OCJoin) (= (op a) OCLeave))
           (OCChanged (distinct (marked s) (marked t)))
           (OCOld (slot s)))))))
(define-fun Frame ((s State) (a Action) (t State)) Bool
  (and (=> (not (admitted a)) (= (book s) (book t)))
       (=> (distinct (key a) watch)
           (and (= (ocRead (book s) watch) (ocRead (book t) watch))
                (= (ocMember (book s) watch) (ocMember (book t) watch))))))

; Witness a connected history with misses, replacement, independent marks,
; an unrelated edit, repeated operations and reuse of the watched key.
(define-fun Miss ((s State) (a Action) (t State)) Bool
  (and (= (slot s) OCEmpty) (not (marked s)) (= a (Point watch (OCEdit 9) true))
       (= (slot t) OCEmpty)))
(define-fun StoreZero ((s State) (a Action) (t State)) Bool
  (= a (Point watch (OCPut 0) true)))
(define-fun Mark ((s State) (a Action) (t State)) Bool
  (= a (Point watch OCJoin true)))
(define-fun EditZero ((s State) (a Action) (t State)) Bool
  (and (= (slot s) (OCValue 0)) (= a (Point watch (OCEdit 5) true)) (marked t)))
(define-fun Other ((s State) (a Action) (t State)) Bool
  (and (= a (Point (+ watch 1) (OCPut 7) true)) (distinct (book s) (book t))))
(define-fun Refuse ((s State) (a Action) (t State)) Bool
  (and (= a (Point watch (OCPut 7) false)) (= (slot t) (OCValue 5))))
(define-fun Erase ((s State) (a Action) (t State)) Bool
  (and (= a (Point watch OCRemove true)) (= (slot t) OCEmpty) (marked t)))
(define-fun Unmark ((s State) (a Action) (t State)) Bool
  (and (= a (Point watch OCLeave true)) (not (marked t))))
