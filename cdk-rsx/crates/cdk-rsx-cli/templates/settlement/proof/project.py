"""Map observable endpoints to mathematical actions. Compute replies from inputs."""
ABSTRACTIONS = [
    "One authorized desk and one trusted vault. The vault is configured before the first desk call.",
    "Deadline labels 1 and 2 are distinct live instants. Label 0 is expired on submission.",
    "Successful submit covers reserve, credit and a withheld reply. Intermediate states are existential.",
    "Resolve uses the observed vault receipt. The installed call waits for final settlement.",
    "The projection omits Takt IDs, transport, clocks, traps, upgrades and callback scheduling.",
]


def ticket(order, amount, expiry):
    return f"(Order {order} {amount} {expiry})"


def state(view):
    free, held, paid, drawn, order, amount, expiry, credited, peer, value, until, blocked = view
    funding = 0 if all(x == 0 for x in view) else 100
    if blocked not in (0, 1):
        raise ValueError("invalid blocked flag")
    return (f"(Book {funding} {free} {held} {paid} {drawn} {ticket(order, amount, expiry)} "
            f"{credited} {ticket(peer, value, until)} {'true' if blocked else 'false'})")


def project(row):
    op, number, units, expiry = row["action"]
    free, held, _, drawn, last, amount, end, _, peer, value, until, blocked = row["before"]
    if op == 0:
        case, actions, ok = "Configure", ["Setup"], all(x == 0 for x in row["before"])
    elif op == 1:
        case, actions = "Reserve", [f"(Submit {ticket(number, units, expiry)})"]
        ok = not held and number > last and 0 < units <= free and expiry in (1, 2)
    elif op == 2:
        case, actions, ok = "Draw", [f"(Withdraw {units})"], not drawn and 0 < units <= free
    elif op == 3:
        case, actions = "Close", [f"(Resolve {ticket(peer, value, until)})"]
        ok = bool(blocked and (last, amount, end) == (peer, value, until))
    else:
        raise ValueError("unknown desk operation")
    cases = [case if ok else "Reject"]
    if ok and op == 1:
        actions.extend(["(Deliver true)", "Unknown"])
        cases.extend(["Credit", "Pause"])
    return dict(projection="desk-and-vault", operation=case, reply=[int(ok)],
                before=state(row["before"]), after=state(row["after"]),
                actions=actions, cases=cases)
