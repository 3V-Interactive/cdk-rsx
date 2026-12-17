; Two authenticated users, one asset, one outstanding payout and a fixed fee
; of one unit. Mathematical integers. A trusted peer keeps the last receipt
; and a monotone ticket for this private lane. Its state is invisible to
; the app until a reply or an authenticated recovery read. No liveness,
; fee changes, ticket reuse, other peer writers or implementation claims.
(declare-datatype User ((Alice) (Bob)))
(declare-datatype Balances ((Pair (alice Int) (bob Int))))
(declare-datatype Order ((Send (ticket Int) (recipient User) (amount Int))))
(declare-datatype Book ((Local (available Balances) (pending Order) (settled Int))))
(declare-datatype Peer ((Remote (cash Int) (paid Balances) (fees Int) (latest Order))))
(declare-datatype State ((World (funding Int) (book Book) (peer Peer))))
(declare-datatype Action
  ((Withdraw (caller User) (quantity Int))
   (Move (sender User) (units Int))
   Execute
   (Reply (receipt Order) (authentic Bool) (trapped Bool))
   Recover))

(define-fun other ((u User)) User (ite (= u Alice) Bob Alice))
(define-fun balance ((b Balances) (u User)) Int (ite (= u Alice) (alice b) (bob b)))
(define-fun total ((b Balances)) Int (+ (alice b) (bob b)))
(define-fun nonnegative ((b Balances)) Bool (and (>= (alice b) 0) (>= (bob b) 0)))
(define-fun add ((b Balances) (u User) (n Int)) Balances
  (ite (= u Alice) (Pair (+ (alice b) n) (bob b)) (Pair (alice b) (+ (bob b) n))))
(define-fun active ((q Order)) Bool (> (amount q) 0))
(define-fun held ((q Order)) Int (ite (active q) (+ (amount q) 1) 0))
(define-fun idle ((id Int)) Order (Send id Alice 0))

(define-fun Initial ((s State)) Bool
  (let ((b (available (book s))))
    (and (nonnegative b) (> (total b) 0)
         (= s (World (total b) (Local b (idle 0) 0) (Remote (total b) (Pair 0 0) 0 (idle 0)))))))

; Local transitions use only the private book and the authenticated action.
; Other work can spend liquid balances during a hold, including after payment.
(define-fun withdraw ((b Book) (u User) (n Int)) Book
  (let ((v (available b)) (q (pending b)) (cost (+ n 1)))
    (ite (and (not (active q)) (> n 0) (<= cost (balance v u)))
         (Local (add v u (- cost)) (Send (+ (ticket q) 1) u n) (settled b))
         b)))
(define-fun move ((b Book) (u User) (n Int)) Book
  (let ((v (available b)))
    (ite (and (> n 0) (<= n (balance v u)))
         (Local (add (add v u (- n)) (other u) n) (pending b) (settled b))
         b)))

; The peer commits once per ticket. Duplicate delivery leaves its state intact.
(define-fun execute ((p Peer) (q Order)) Peer
  (let ((charge 1) (u (recipient q)))
    (let ((cost (+ (amount q) charge)))
      (ite (and (active q) (> (ticket q) (ticket (latest p))) (<= cost (cash p)))
           (Remote (- (cash p) cost) (add (paid p) u (amount q)) (+ (fees p) charge) q)
           p))))

; A trusted receipt is either the peer's current record or an older ticket.
; Overapproximate old receipts with arbitrary payloads. Forged input has
; no restrictions. Authentication comes from the channel, outside the body.
(define-fun possible ((p Peer) (r Order)) Bool
  (and (> (ticket r) 0) (or (= r (latest p)) (< (ticket r) (ticket (latest p))))))
(define-fun consume ((b Book) (r Order) (ok Bool)) Book
  (let ((q (pending b)))
    (ite (and ok (active q) (= r q))
         (Local (available b) (idle (ticket q)) (+ (settled b) (held q)))
         b)))

; A trap discards the callback's tentative book, leaving the peer untouched.
; Recover models delivery of the authenticated result of a fresh read.
(define-fun Next ((s State) (a Action) (t State)) Bool
  (let ((f (funding s)) (b (book s)) (p (peer s)))
    (and (=> (and ((_ is Reply) a) (authentic a)) (possible p (receipt a)))
         (= t (match a (
           ((Withdraw u n) (World f (withdraw b u n) p))
           ((Move u n) (World f (move b u n) p))
           (Execute (World f b (execute p (pending b))))
           ((Reply r ok trap) (World f (ite trap b (consume b r ok)) p))
           (Recover (World f (consume b (latest p) true) p))))))))

; Prove each component against the same transitions and all preconditions.
(define-fun Invariant ((s State)) Bool
  (let ((q (pending (book s))) (r (latest (peer s))))
    (and (>= (amount q) 0) (>= (ticket r) 0)
         (= (active r) (> (ticket r) 0))
         (or (and (active q) (= (ticket q) (+ 1 (ticket r))))
             (and (= (ticket q) (ticket r)) (or (not (active q)) (= q r)))))))
(define-fun Books ((s State)) Bool
  (let ((b (book s)))
    (and (nonnegative (available b)) (>= (settled b) 0)
         (= (funding s) (+ (total (available b)) (held (pending b)) (settled b))))))
(define-fun Backing ((s State)) Bool
  (let ((b (book s)) (p (peer s)))
    (let ((spent (+ (total (paid p)) (fees p)))
          (unacknowledged (ite (= (pending b) (latest p)) (held (pending b)) 0)))
      (and (nonnegative (paid p)) (>= (fees p) 0)
           (= (funding s) (+ (cash p) spent))
           (= spent (+ (settled b) unacknowledged))))))
(define-fun Safety ((s State)) Bool
  (let ((b (book s)) (p (peer s)))
    (and (nonnegative (available b))
         (<= (total (available b)) (cash p))
         (<= (+ (total (paid p)) (fees p)) (funding s)))))

(define-fun LocalStep ((s State) (a Action) (t State)) Bool
  (or ((_ is Withdraw) a) ((_ is Move) a)))
(define-fun PeerStep ((s State) (a Action) (t State)) Bool (= a Execute))
(define-fun ReplyStep ((s State) (a Action) (t State)) Bool
  (or ((_ is Reply) a) (= a Recover)))

; A reservation debits its caller. Every other change in available funds
; must be an authorized transfer. With two users, the sender's exact debit
; and an unchanged total determine the other user's credit.
(define-fun AuthorizedDebit ((s State) (a Action) (t State)) Bool
  (let ((q (pending (book s))) (next (pending (book t)))
        (v (available (book s))) (w (available (book t))))
    (ite (and (active next) (distinct next q))
         (and (not (active q)) (= a (Withdraw (recipient next) (amount next)))
              (= w (add v (recipient next) (- (held next)))))
         (or (= v w)
             (and ((_ is Move) a) (> (units a) 0) (= (total v) (total w))
                  (= (balance w (sender a)) (- (balance v (sender a)) (units a))))))))

; Only the external turn can change the peer and it cannot edit the book.
; Accounting alone cannot tell who got paid or which proof cleared a hold.
(define-fun AuthorizedPay ((s State) (a Action) (t State)) Bool
  (let ((q (pending (book s))) (before (paid (peer s))) (after (paid (peer t))))
    (and (= (funding s) (funding t))
         (ite (= a Execute) (= (book s) (book t)) (= (peer s) (peer t)))
         (AuthorizedDebit s a t)
         (=> (distinct after before)
             (and (= a Execute) (active q) (> (ticket q) (ticket (latest (peer s))))
                  (= after (add before (recipient q) (amount q))))))))
(define-fun ExactReceipt ((s State) (a Action) (t State)) Bool
  (let ((q (pending (book s))))
    (=> (and (active q) (not (active (pending (book t)))))
        (and (= q (latest (peer s)))
             (or (= a Recover)
                 (and ((_ is Reply) a) (authentic a) (not (trapped a)) (= (receipt a) q)))))))

; Request one contiguous path from initialization with
; --path Reserve,Commit,Lost,Interleave,LateReceipt,Reserve,StaleReceipt
(define-fun Reserve ((s State) (a Action) (t State)) Bool
  (and (= a (Withdraw Alice 1)) (not (active (pending (book s))))
       (= (held (pending (book t))) 2)))
(define-fun Commit ((s State) (a Action) (t State)) Bool
  (and (= a Execute) (> (alice (paid (peer t))) (alice (paid (peer s))))))
(define-fun Lost ((s State) (a Action) (t State)) Bool
  (let ((q (pending (book s))))
    (and (active q) (= a (Reply q true true)) (= s t))))
(define-fun Interleave ((s State) (a Action) (t State)) Bool
  (and (active (pending (book s))) (= a (Move Bob 1))
       (= (bob (available (book t))) (- (bob (available (book s))) 1))))
(define-fun LateReceipt ((s State) (a Action) (t State)) Bool
  (and (= a Recover) (> (settled (book t)) (settled (book s)))))
(define-fun StaleReceipt ((s State) (a Action) (t State)) Bool
  (let ((q (pending (book s))) (r (latest (peer s))))
    (and (= a (Reply r true false)) (< (ticket r) (ticket q))
         (= (recipient q) (recipient r)) (= (amount q) (amount r)) (= t s))))
