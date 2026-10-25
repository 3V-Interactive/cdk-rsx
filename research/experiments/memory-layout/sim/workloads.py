"""Deterministic synthetic RRT-shaped traces; no measured throughput model.

The placement engine initializes allocated objects. This module emits additional
reads/writes for application work and explicit copies, never initialization writes.
See ../workload-notes.md for source grounding and simplifications.
"""

from __future__ import annotations

from collections import deque
import heapq
import math
import random


DEFAULTS = {
    "canisters": 4,
    "workflows": 64,
    "active_limit": 16,
    "admit_batch": 1,
    "steps_per_turn": 32,
    "local_steps": 3,
    "fanout": 2,
    "remote_mode": "observe",
    "local_commits": True,
    "reducer_records": 1024,  # Per canister; setup remains in memory occupancy.
    "reducer_operations": 0,  # Additional independent commits, total over canisters.
    "record_size": 160,
    "index_fanout": 16,
    "shards": 8,
    "key_skew": 0.0,
    "hot_fraction": 0.02,
    "shared_fraction": 0.0,
    "shared_counter": False,
    "payload_bytes": 256,
    "batch_items": 16,
    "batch_bytes": 1_900_000,
    "network_delay": 2,
    "ack_delay": 8,
    "consume_delay": 1,
    "temporary_delay": 12,
    "result_delay": 24,
    "cleanup_batch": 1,  # Due jobs per execution; each retires one or two records.
    "retain_every": 0,
}


def scenarios():
    """Return independent, JSON-serializable configurations for bounded sweeps."""
    def cfg(**changes):
        return {**DEFAULTS, **changes}

    mixed = cfg()
    return {
        "workflow-turns": cfg(canisters=2, workflows=192, active_limit=48,
                              local_steps=8, fanout=0, local_commits=False,
                              reducer_records=0),
        "transport-acks": cfg(workflows=64, local_steps=2, fanout=4,
                              local_commits=False, reducer_records=0),
        "reducer-uniform": cfg(canisters=2, workflows=0, reducer_records=8192,
                               reducer_operations=384, fanout=0),
        "reducer-skewed": cfg(canisters=2, workflows=0, reducer_records=8192,
                              reducer_operations=384, fanout=0, key_skew=0.9),
        "reducer-large": cfg(canisters=2, workflows=0, reducer_records=50_000,
                             reducer_operations=384, fanout=0),
        "mixed-batched": mixed,
        "ingress-batched": cfg(admit_batch=8),
        "batch-1": cfg(batch_items=1),
        "turn-step-1": cfg(steps_per_turn=1),
        "concurrency-low": cfg(workflows=128, active_limit=2),
        "concurrency-high": cfg(workflows=128, active_limit=32),
        "lifetime-short": cfg(ack_delay=1, temporary_delay=1, result_delay=1),
        "lifetime-long": cfg(ack_delay=64, consume_delay=9, temporary_delay=48,
                             result_delay=96, retain_every=7),
        "shared-read-only": cfg(shared_fraction=0.8, shared_counter=False),
        "shared-records": cfg(shared_fraction=0.8, shared_counter=True),
        "size-boundary": cfg(workflows=16, active_limit=4, payload_bytes=65_504,
                             batch_items=2, reducer_records=128),
    }


def _config(config):
    unknown = set(config) - set(DEFAULTS)
    if unknown:
        raise ValueError(f"unknown workload settings: {sorted(unknown)}")
    c = {**DEFAULTS, **config}
    positive = ("canisters", "active_limit", "admit_batch", "steps_per_turn",
                "local_steps", "record_size", "index_fanout", "shards",
                "payload_bytes", "batch_items", "batch_bytes", "network_delay", "ack_delay",
                "consume_delay", "temporary_delay", "result_delay", "cleanup_batch")
    for key in positive:
        if type(c[key]) is not int or c[key] <= 0:
            raise ValueError(f"{key} must be a positive integer")
    for key in ("workflows", "fanout", "reducer_records", "reducer_operations",
                "retain_every"):
        if type(c[key]) is not int or c[key] < 0:
            raise ValueError(f"{key} must be a nonnegative integer")
    for key in ("key_skew", "hot_fraction", "shared_fraction"):
        if type(c[key]) not in (int, float) or not 0 <= c[key] <= 1:
            raise ValueError(f"{key} must be in [0, 1]")
    for key in ("local_commits", "shared_counter"):
        if type(c[key]) is not bool:
            raise ValueError(f"{key} must be boolean")
    if c["index_fanout"] < 2 or c["record_size"] < 64:
        raise ValueError("index_fanout must be >=2 and record_size >=64")
    if not 1024 <= c["batch_bytes"] <= 1_900_000:
        raise ValueError("batch_bytes must be in [1024, 1900000]")
    if c["workflows"] and c["fanout"] and c["payload_bytes"] + 336 > c["batch_bytes"]:
        raise ValueError("one frame must fit within the batch byte limit")
    if c["remote_mode"] not in ("observe", "commit"):
        raise ValueError("remote_mode must be observe or commit")
    if c["fanout"] and c["workflows"] and c["canisters"] < 2:
        raise ValueError("remote branches require distinct canisters")
    if c["reducer_records"] == 0 and (
        c["reducer_operations"] or (c["workflows"] and c["local_commits"])
        or (c["workflows"] and c["fanout"] and c["remote_mode"] == "commit")
    ):
        raise ValueError("commits require a populated business map")
    # Bound individual extents, population and work in this research model.
    if (c["canisters"] > 16 or c["workflows"] > 4096 or c["fanout"] > 12
        or c["canisters"] * c["reducer_records"] > 200_000
        or c["reducer_operations"] > 4096 or c["payload_bytes"] > 262_144
        or c["record_size"] > 4096 or c["local_steps"] > 32
        or c["index_fanout"] > 64 or c["shards"] > 256
        or c["batch_items"] > 256 or c["steps_per_turn"] > 256
        or c["admit_batch"] > 256 or c["active_limit"] > 1024
        or c["cleanup_batch"] > 256):
        raise ValueError("configuration exceeds bounded research trace limits")
    estimated_events = (c["canisters"] * c["reducer_records"] * 2
                        + c["workflows"] * (c["local_steps"] * 50 + c["fanout"] * 200)
                        + c["reducer_operations"] * 60)
    if estimated_events > 2_000_000:
        raise ValueError("configuration exceeds the trace operation bound")
    return c


def expected_work(config):
    """Exact semantic totals independent of placement and event scheduling."""
    c = _config(config)
    roots = c["workflows"]
    requests = roots * c["fanout"]
    local = roots * c["local_steps"]
    commits = c["reducer_operations"] + local * bool(c["local_commits"])
    if c["remote_mode"] == "commit":
        commits += requests
    return {
        "admissions": roots,
        "workflow_completions": roots,
        "steps": local + 2 * requests,
        "local_steps": local,
        "remote_launches": requests,
        "remote_completions": requests,
        "reducer_commits": commits,
        "observations": requests if c["remote_mode"] == "observe" else 0,
        "requests": requests,
        "results": requests,
        "frames_sent": 2 * requests,
        "frames_received": 2 * requests,
        "frames_consumed": 2 * requests,
        "frames_acknowledged": 2 * requests,
        "retained_results": sum(1 for i in range(roots)
                                if c["retain_every"] and i % c["retain_every"] == 0),
    }


def events(config, seed=1):
    """Yield one fixed logical trace. Policies receive no generator internals."""
    if type(seed) is not int:
        raise ValueError("seed must be an integer")
    yield from _Simulation(_config(config), seed).run()


def _alloc(object_id, size, owner, collection, role, lifetime="root", *,
           arena="retained", pool="shared"):
    return {"kind": "alloc", "id": object_id, "size": size, "owner": owner,
            "collection": collection, "role": role,
            "lifetime": lifetime, "arena": arena, "pool": pool}


def _read(object_id, size, offset=0):
    return {"kind": "read", "id": object_id, "offset": offset, "size": size}


def _write(object_id, size, offset=0):
    return {"kind": "write", "id": object_id, "offset": offset, "size": size}


def _work(name, count=1):
    return {"kind": "work", "name": name, "count": count}


def _free(object_id):
    return {"kind": "free", "id": object_id}


class _Simulation:
    def __init__(self, config, seed):
        self.c = config
        self.seed = int(seed)
        self.rng = random.Random(seed)
        self.heap = []
        self.serial = 0
        self.now = 0
        self.execution = 0
        n = config["canisters"]
        self.ready = [deque() for _ in range(n)]
        self.waiting = [deque(range(i, config["workflows"], n)) for i in range(n)]
        self.active = [0] * n
        self.scheduled_turn = {}
        self.running_turn = set()
        self.scheduled_admit = set()
        self.outgoing = {}
        self.in_flight = set()
        self.scheduled_send = set()
        self.workflow = {}
        self.queue_serial = 0
        self.message_serial = 0
        self.commit_serial = [0] * n
        self.index_counts = []
        count = math.ceil(config["reducer_records"] / config["index_fanout"])
        while count:
            self.index_counts.append(count)
            if count == 1:
                break
            count = math.ceil(count / config["index_fanout"])

    def _schedule(self, delay, kind, canister, data=None):
        self.serial += 1
        heapq.heappush(self.heap, (self.now + delay, self.serial, kind, canister, data))

    def _turn_later(self, canister):
        if canister in self.running_turn or not self.ready[canister]:
            return
        due = max(self.now + 1, min(item[2] for item in self.ready[canister]))
        if self.scheduled_turn.get(canister, due + 1) > due:
            self.scheduled_turn[canister] = due
            self._schedule(due - self.now, "turn", canister, due)

    def _admit_later(self, canister):
        if (canister not in self.scheduled_admit and self.waiting[canister]
            and self.active[canister] < self.c["active_limit"]):
            self.scheduled_admit.add(canister)
            self._schedule(0, "ingress", canister)

    def _enqueue(self, canister, task, delay=0):
        self.queue_serial += 1
        qid = f"ready:{self.queue_serial}"
        self.ready[canister].append((qid, task, self.now + delay))
        yield _read("ready:head", 32)
        yield _write("ready:head", 16)
        yield _alloc(qid, 40, "engine", "workflow.ready", "queue", "ready")
        self._turn_later(canister)

    def _setup(self, canister):
        for object_id, size, owner, collection, role in (
            ("engine:control", 160, "engine", "workflow.controls", "control"),
            ("ready:head", 64, "engine", "workflow.ready", "queue"),
            ("route:root", 128, "application", "shared.routing", "index"),
            ("shared:counter", 64, "application", "shared.counter", "state"),
            ("transport:control", 128, "transport", "transport.controls", "control"),
            ("incoming:head", 64, "transport", "transport.incoming", "queue"),
            ("reducer:control", 128, "business", "reducer.controls", "control"),
            ("history:head", 64, "rechain", "rechain.blocks", "control"),
        ):
            yield _alloc(object_id, size, owner, collection, role)
        for peer in range(self.c["canisters"]):
            if peer != canister:
                yield _alloc(f"lane:{peer}", 96, "transport", "transport.lanes", "queue")
        fanout = self.c["index_fanout"]
        for level, count in enumerate(self.index_counts):
            for node in range(count):
                yield _alloc(f"index:{level}:{node}", fanout * 16 + 64, "business",
                             "reducer.index", "index", pool="tree")
        for key in range(self.c["reducer_records"]):
            yield _alloc(f"record:{key}", self.c["record_size"], "business",
                         "reducer.records", "state")

    def _key(self, shard):
        total = self.c["reducer_records"]
        if not total:
            return None
        start = shard * total // self.c["shards"]
        end = max(start + 1, (shard + 1) * total // self.c["shards"])
        start = min(start, total - 1)
        end = min(end, total)
        if self.rng.random() < self.c["shared_fraction"]:
            return self.rng.randrange(max(1, min(32, total)))
        if self.rng.random() < self.c["key_skew"]:
            end = min(end, start + max(1, math.ceil((end - start) * self.c["hot_fraction"])))
        return self.rng.randrange(start, end)

    def _lookup(self, key):
        yield _read("route:root", 32)
        if key is None:
            yield _read("shared:counter", 16)
            return
        fanout = self.c["index_fanout"]
        node = key // fanout
        path = []
        for level in range(len(self.index_counts)):
            path.append((level, node, key % fanout))
            node //= fanout
            key //= fanout
        for level, node, slot in reversed(path):
            yield _read(f"index:{level}:{node}", 16, 64 + slot * 16)

    def _commit(self, canister, shard):
        key = self._key(shard)
        yield from self._lookup(key)
        yield _read(f"record:{key}", 64)
        yield _read("reducer:control", 32)
        # Prepare reads only; then a synchronous commit updates its own map.
        yield _work("reducer_validations")
        yield _write(f"record:{key}", 16, 32)
        yield _write("reducer:control", 16)
        self.commit_serial[canister] += 1
        number = self.commit_serial[canister]
        reservation = f"reservation:{number}"
        replay = f"replay:{number}"
        yield _alloc(reservation, 96, "business", "reducer.reservations", "state", "temporary")
        yield _alloc(replay, 64, "rechain", "rechain.replay", "index", "replay-window")
        yield _read("history:head", 32)
        yield _write("history:head", 16)
        yield _alloc(f"block:{number}", 128, "rechain", "rechain.blocks", "history", "history")
        yield _work("reducer_commits")
        self._schedule(self.c["temporary_delay"], "cleanup", canister, [reservation, replay])

    def _observe(self, shard):
        key = self._key(shard)
        yield from self._lookup(key)
        if key is not None:
            yield _read(f"record:{key}", 64)
        yield _work("observations")

    def _ingress(self, canister, _):
        self.scheduled_admit.discard(canister)
        room = self.c["active_limit"] - self.active[canister]
        for _ in range(min(room, self.c["admit_batch"], len(self.waiting[canister]))):
            wf = self.waiting[canister].popleft()
            self.active[canister] += 1
            self.workflow[wf] = {"outstanding": set(), "completed": set()}
            for suffix, size, collection in (("head", 128, "executions"),
                                              ("node", 96, "nodes"),
                                              ("progress", 192, "progress")):
                yield _alloc(f"wf:{wf}:{suffix}", size, "engine", f"workflow.{collection}",
                             "state", "workflow")
            yield _read("engine:control", 32)
            yield _write("engine:control", 16)
            yield from self._enqueue(canister, ("local", wf, 0))
            yield _work("admissions")
        self._admit_later(canister)

    def _send_message(self, src, dst, wf, branch, response=False):
        self.message_serial += 1
        message = {"id": self.message_serial, "src": src, "dst": dst,
                   "wf": wf, "branch": branch, "response": response,
                   "bytes": 96 if response else self.c["payload_bytes"]}
        number = message["id"]
        yield _read(f"lane:{dst}", 32)
        yield _write(f"lane:{dst}", 16)
        yield _alloc(f"out:{number}:header", 80, "transport", "transport.headers", "queue",
                     "ack")
        yield _alloc(f"out:{number}:body", message["bytes"], "transport", "transport.bodies", "payload",
                     "ack")
        self.outgoing.setdefault((src, dst), deque()).append(message)
        yield _work("results" if response else "requests")
        self._send_later(src, dst)

    def _send_later(self, src, dst):
        lane = (src, dst)
        if lane not in self.in_flight and lane not in self.scheduled_send and self.outgoing.get(lane):
            self.scheduled_send.add(lane)
            self._schedule(1, "send", src, dst)

    def _send(self, src, dst):
        lane = (src, dst)
        self.scheduled_send.discard(lane)
        assert lane not in self.in_flight
        self.in_flight.add(lane)
        queue = self.outgoing[lane]
        batch = []
        size = 256
        while queue and len(batch) < self.c["batch_items"]:
            next_size = queue[0]["bytes"] + 80
            if size + next_size > self.c["batch_bytes"]:
                break
            batch.append(queue.popleft())
            size += next_size
        assert batch
        first = batch[0]["id"]
        yield _read("transport:control", 32)
        yield _write("transport:control", 16)
        yield _read(f"lane:{dst}", 48)
        yield _alloc(f"exchange:{first}", 128 + 16 * len(batch), "transport", "transport.exchanges",
                     "state", "ack")
        yield _alloc(f"encode:{first}", size, "codec", "transient.scratch", "scratch", "execution", arena="transient")
        for message in batch:
            number = message["id"]
            yield _read(f"out:{number}:header", 80)
            yield _read(f"out:{number}:body", message["bytes"])
        yield _write(f"encode:{first}", size)
        yield _read(f"encode:{first}", size)  # API transport reads the encoded request.
        yield _work("copied_bytes", size)
        yield _free(f"encode:{first}")
        yield _work("send_batches")
        yield _work("frames_sent", len(batch))
        self._schedule(self.c["network_delay"], "receive", dst, batch)

    def _receive(self, dst, batch):
        first = batch[0]["id"]
        size = 256 + sum(m["bytes"] + 80 for m in batch)
        yield _alloc(f"decode:{first}", size, "codec", "transient.scratch", "scratch", "execution", arena="transient")
        yield _read(f"decode:{first}", size)
        yield _read("incoming:head", 32)
        yield _write("incoming:head", 16)
        for message in batch:
            number = message["id"]
            wf = message["wf"]
            yield _alloc(f"in:{number}:header", 80, "transport", "transport.incoming", "queue",
                         "consume")
            yield _alloc(f"in:{number}:body", message["bytes"], "transport", "transport.bodies", "payload",
                         "consume")
            # Incoming scheduling is published in receive; processing is later.
            yield from self._enqueue(dst, ("consume", message),
                                     delay=self.c["consume_delay"])
        yield _work("copied_bytes", size)
        yield _free(f"decode:{first}")
        yield _work("receive_batches")
        yield _work("frames_received", len(batch))
        self._schedule(self.c["ack_delay"], "ack", batch[0]["src"], batch)

    def _ack(self, src, batch):
        dst = batch[0]["dst"]
        first = batch[0]["id"]
        yield _read(f"lane:{dst}", 48)
        yield _write(f"lane:{dst}", 16)
        yield _read(f"exchange:{first}", 128 + 16 * len(batch))
        for message in batch:
            number = message["id"]
            yield _read(f"out:{number}:header", 32)
            # The queue and exchange aliases both retire here, never at receive.
            yield _free(f"out:{number}:header")
            yield _free(f"out:{number}:body")
        yield _free(f"exchange:{first}")
        yield _write("transport:control", 16)
        yield _work("ack_callbacks")
        yield _work("frames_acknowledged", len(batch))
        self.in_flight.remove((src, dst))
        self._send_later(src, dst)

    def _workflow_access(self, wf):
        yield _read("route:root", 32)
        yield _read("engine:control", 48)
        yield _write("engine:control", 16)
        yield _read(f"wf:{wf}:head", 96)
        yield _read(f"wf:{wf}:node", 64)
        yield _read(f"wf:{wf}:progress", 128)
        yield _write(f"wf:{wf}:head", 16, 32)
        yield _write(f"wf:{wf}:node", 24, 16)
        yield _write(f"wf:{wf}:progress", 32, 64)
        if self.c["shared_counter"]:
            yield _read("shared:counter", 16)
            yield _write("shared:counter", 16)
        yield _work("steps")

    def _finish_workflow(self, canister, wf):
        assert not self.workflow[wf]["outstanding"]
        for suffix in ("head", "node", "progress"):
            yield _free(f"wf:{wf}:{suffix}")
        result = f"result:{wf}"
        yield _alloc(result, 160, "engine", "workflow.results", "history",
                     "retained-result")
        retained = self.c["retain_every"] and wf % self.c["retain_every"] == 0
        if retained:
            yield _work("retained_results")
        else:
            self._schedule(self.c["result_delay"], "cleanup", canister, [result])
        yield _work("workflow_completions")
        self.active[canister] -= 1
        del self.workflow[wf]
        self._admit_later(canister)

    def _consume(self, canister, message):
        number = message["id"]
        wf = message["wf"]
        yield _read("incoming:head", 32)
        yield _write("incoming:head", 16)
        yield _read(f"in:{number}:header", 80)
        yield _read(f"in:{number}:body", message["bytes"])
        if message["response"]:
            # Exact source, destination and branch identity; no duplicate effect.
            assert canister == wf % self.c["canisters"]
            assert message["src"] == self._destination(canister, message["branch"])
            state = self.workflow[wf]
            assert message["branch"] in state["outstanding"]
            assert message["branch"] not in state["completed"]
            state["completed"].add(message["branch"])
            yield _alloc(f"reply:{wf}:{message['branch']}", 48, "engine", "workflow.replies", "state",
                         "workflow")
            yield from self._enqueue(canister, ("join", wf, message["branch"]))
        else:
            if self.c["remote_mode"] == "commit":
                yield from self._commit(canister, wf % self.c["shards"])
            else:
                yield from self._observe(wf % self.c["shards"])
            yield from self._send_message(canister, message["src"], wf, message["branch"], response=True)
        yield _free(f"in:{number}:header")
        yield _free(f"in:{number}:body")
        yield _work("frames_consumed")

    def _destination(self, src, branch):
        return (src + 1 + branch % (self.c["canisters"] - 1)) % self.c["canisters"]

    def _turn(self, canister, _):
        del self.scheduled_turn[canister]
        self.running_turn.add(canister)
        # Work added within the turn can use the same execution's page sets.
        for _ in range(self.c["steps_per_turn"]):
            if not self.ready[canister]:
                break
            index = next((i for i, item in enumerate(self.ready[canister]) if item[2] <= self.now), None)
            if index is None:
                break
            self.ready[canister].rotate(-index)
            qid, task, _ = self.ready[canister].popleft()
            self.ready[canister].rotate(index)
            yield _read("ready:head", 32)
            yield _write("ready:head", 16)
            yield _read(qid, 40)
            yield _free(qid)
            kind = task[0]
            yield _work("scheduler_items")
            if kind == "consume":
                yield from self._consume(canister, task[1])
                continue
            if kind == "reducer":
                yield from self._commit(canister, task[1])
                continue
            _, wf, step = task
            yield from self._workflow_access(wf)
            if kind == "local":
                yield _work("local_steps")
                if self.c["local_commits"]:
                    yield from self._commit(canister, wf % self.c["shards"])
                if step == 0 and self.c["fanout"]:
                    state = self.workflow[wf]
                    state["outstanding"] = set(range(self.c["fanout"]))
                    for branch in range(self.c["fanout"]):
                        yield from self._enqueue(canister, ("launch", wf, branch))
                elif step + 1 < self.c["local_steps"]:
                    yield from self._enqueue(canister, ("local", wf, step + 1))
                else:
                    yield from self._finish_workflow(canister, wf)
            elif kind == "launch":
                yield from self._send_message(canister, self._destination(canister, step), wf, step)
                yield _work("remote_launches")
            elif kind == "join":
                yield _read(f"reply:{wf}:{step}", 48)
                yield _free(f"reply:{wf}:{step}")
                state = self.workflow[wf]
                assert step in state["outstanding"]
                state["outstanding"].remove(step)
                yield _work("remote_completions")
                if not state["outstanding"]:
                    if self.c["local_steps"] > 1:
                        yield from self._enqueue(canister, ("local", wf, 1))
                    else:
                        yield from self._finish_workflow(canister, wf)
            else:
                raise AssertionError(f"unknown ready task {kind}")
        self.running_turn.remove(canister)
        if self.ready[canister]:
            self._turn_later(canister)

    def _cleanup(self, _, object_ids):
        for object_id in object_ids:
            yield _read(object_id, 16)
            yield _free(object_id)
            yield _work("pruned_records")

    def _reducer_admission(self, canister, tasks):
        for operation in tasks:
            yield from self._enqueue(canister, ("reducer", operation % self.c["shards"]))

    def run(self):
        for canister in range(self.c["canisters"]):
            yield {"kind": "begin", "canister": canister, "execution": f"setup-{canister}",
                   "phase": "setup", "measure": False, "time": 0}
            yield from self._setup(canister)
            yield {"kind": "end"}
            self._admit_later(canister)
            tasks = list(range(canister, self.c["reducer_operations"], self.c["canisters"]))
            if tasks:
                self._schedule(1, "reducer_admission", canister, tasks)
        while self.heap:
            self.now, _, kind, canister, data = heapq.heappop(self.heap)
            if kind == "turn" and self.scheduled_turn.get(canister) != data:
                continue  # Coalesced due tick superseded before execution.
            if kind == "cleanup" and self.c["cleanup_batch"] > 1:
                for _ in range(self.c["cleanup_batch"] - 1):
                    if not self.heap:
                        break
                    due, _, next_kind, next_canister, next_data = self.heap[0]
                    if (due, next_kind, next_canister) != (self.now, kind, canister):
                        break  # Never move retirement across another event or due tick.
                    heapq.heappop(self.heap)
                    data.extend(next_data)
            self.execution += 1
            yield {"kind": "begin", "canister": canister, "execution": f"{kind}-{self.execution}",
                   "phase": kind, "measure": True, "time": self.now}
            yield from getattr(self, f"_{kind}")(canister, data)
            yield {"kind": "end"}
        assert not self.workflow and not any(self.active)
        assert not any(self.waiting) and not any(self.ready)
        assert not self.in_flight and not any(self.outgoing.values())
