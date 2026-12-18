"""Project each tested publication into the mathematical register and log."""
ABSTRACTIONS = [
    "Text is represented by six road and reason examples. Exact bytes and block hashes are omitted.",
    "Controller calls only. Storage capacity, guards, interruption and upgrade are outside the claim.",
    "Only the last notice number and log length are observed. Arithmetic uses mathematical integers.",
]


def state(view):
    last, count = view
    return f"(Book {last} {count})"


def project(row):
    last, count = row["before"]
    number, label = row["action"]
    if not (0 <= number <= 3 and 0 <= label <= 5):
        raise ValueError("unrecognized publication")
    invalid = number == 0 or label in (1, 2, 3, 4)
    if invalid or number <= last:
        reply, case = (1 if invalid else 2), "Reject"
    else:
        reply, case = count, "Append"
    return dict(projection="register-and-log", operation="publish", reply=[reply],
                before=state(row["before"]), after=state(row["after"]),
                actions=[f"(Publish {number} {label})"], cases=[case])
