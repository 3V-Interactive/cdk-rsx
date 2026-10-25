import Prim "mo:⛔";
import Queue "mo:fast/Queue";

persistent actor class QueueBench(_capacity : Nat64) {
  type Action = { #Build; #Read; #Append; #Replace; #Remove; #Scan; #Seal };
  type Request = { action : Action; keys : [Nat64]; bytes : Blob; ids : [Blob] };
  type Output = { values : [?Nat64]; bytes : Blob; ids : [Blob]; visited : Nat64 };
  type Measurement = { instructions : Nat64; loop_instructions : Nat64; output : Output };
  type State = { entries : Nat64; counters : [(Text, Nat64)] };
  let memory = { entries = Queue.empty<Nat64>() };
  public func measure(request : Request) : async Measurement {
    assert request.keys.size() <= 1024;
    let begin = Prim.performanceCounter(0);
    let start = Prim.performanceCounter(0);
    let values = switch request.action {
      case (#Remove) {
        Prim.Array_tabulate<?Nat64>(request.keys.size(), func(_) { Queue.popFront(memory.entries) })
      };
      case (#Build or #Append) {
        for (key in request.keys.vals()) Queue.pushBack(memory.entries, key);
        []
      };
      case _ Prim.trap("this matched cohort measures pushBack and popFront only");
    };
    let output = { values; bytes = "" : Blob; ids = []; visited = 0 : Nat64 };
    let inner = Prim.performanceCounter(0) - start;
    let instructions = Prim.performanceCounter(0) - begin;
    { instructions; loop_instructions = inner; output }
  };
  public query func state() : async State {
    { entries = Prim.natToNat64(Queue.size(memory.entries)); counters = [] }
  };
  // Verification only, outside every measured interval. Requests are increasing indexes.
  public query func check(request : Request) : async Output {
    let iter = Queue.values(memory.entries);
    var index : Nat64 = 0;
    let values = Prim.Array_tabulate<?Nat64>(request.keys.size(), func(i) {
      let target = request.keys[i];
      while (index < target) { ignore iter.next(); index += 1 };
      index += 1;
      iter.next()
    });
    { values; bytes = "" : Blob; ids = []; visited = 0 : Nat64 }
  };

  public func boundary(pop : Bool, count : Nat) : async { entry : Nat64; prepared : Nat64; end : Nat64; output : [?Nat64] } {
    let entry = Prim.performanceCounter(0);
    assert count <= 512;
    let prepared = Prim.performanceCounter(0);
    let output = if (pop) Prim.Array_tabulate<?Nat64>(count, func(_) { Queue.popFront(memory.entries) })
    else { var i = 0; while (i < count) { Queue.pushBack(memory.entries, Prim.natToNat64(i)); i += 1 }; [] };
    let end = Prim.performanceCounter(0);
    { entry; prepared; end; output }
  };
}
