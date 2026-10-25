import Prim "mo:⛔";
import Map "mo:fast/Map";

persistent actor {
  type Operation = { #LookupHit; #LookupMiss; #InsertNew; #Replace; #Delete };
  type Sample = { instructions : Nat64; loop_instructions : Nat64; operations : Nat64; checked_reads : Nat64 };
  type State = { entries : Nat64; counters : [(Text, Nat64)] };
  let memory = { entries = Map.empty<Nat64, Nat64>() };
  func ordinal(key : Nat64) : Nat64 {
    if (key < 9223372036854775808) key * 2 else (key - 9223372036854775808) * 2 + 1
  };
  public func fill(keys : [Nat64]) : async Sample {
    assert keys.size() > 0 and keys.size() <= 1024;
    var inner : Nat64 = 0;
    let begin = Prim.performanceCounter(0);
    var i = 0;
    while (i < keys.size()) {
      let end = if (i + 64 < keys.size()) i + 64 else keys.size();
      let start = Prim.performanceCounter(0);
      while (i < end) { let key = keys[i]; Map.addNat64(memory.entries, key, ordinal(key)); i += 1 };
      inner += Prim.performanceCounter(0) - start;
    };
    let instructions = Prim.performanceCounter(0) - begin;
    { instructions; loop_instructions = inner; operations = Prim.natToNat64(keys.size()); checked_reads = 0 }
  };
  public func measure(operation : Operation, keys : [Nat64]) : async Sample {
    assert keys.size() > 0 and keys.size() <= 64;
    let flags = Prim.Array_init<Bool>(keys.size(), false);
    let begin = Prim.performanceCounter(0);
    let start = Prim.performanceCounter(0);
    var i = 0;
    while (i < keys.size()) {
      let key = keys[i];
      switch operation {
        case (#LookupHit) { flags[i] := Map.getNat64(memory.entries, key) == ?ordinal(key) };
        case (#LookupMiss) { flags[i] := Map.getNat64(memory.entries, key) == null };
        case (#InsertNew) { Map.addNat64(memory.entries, key, ordinal(key)) };
        case (#Replace) { Map.addNat64(memory.entries, key, ordinal(key) + 1) };
        case (#Delete) { Map.removeNat64(memory.entries, key) };
      };
      i += 1;
    };
    let inner = Prim.performanceCounter(0) - start;
    let instructions = Prim.performanceCounter(0) - begin;
    let checked_reads : Nat64 = switch operation {
      case (#LookupHit or #LookupMiss) { for (flag in flags.vals()) assert flag; Prim.natToNat64(keys.size()) };
      case _ 0;
    };
    { instructions; loop_instructions = inner; operations = Prim.natToNat64(keys.size()); checked_reads }
  };
  public query func verify(keys : [Nat64], value_offset : ?Nat64) : async Nat64 {
    for (key in keys.vals()) {
      let expected = switch value_offset { case (?offset) ?(ordinal(key) + offset); case null null };
      assert Map.getNat64(memory.entries, key) == expected;
    };
    Prim.natToNat64(keys.size())
  };
  public query func state() : async State {
    { entries = Prim.natToNat64(Map.size(memory.entries)); counters = [] }
  };

  public func boundary(keys : [Nat64]) : async { entry : Nat64; prepared : Nat64; end : Nat64; checked : Nat64 } {
    let entry = Prim.performanceCounter(0);
    assert keys.size() > 0 and keys.size() <= 64;
    let flags = Prim.Array_init<Bool>(keys.size(), false);
    let prepared = Prim.performanceCounter(0);
    var i = 0;
    while (i < keys.size()) {
      flags[i] := Map.getNat64(memory.entries, keys[i]) == ?ordinal(keys[i]);
      i += 1;
    };
    let end = Prim.performanceCounter(0);
    for (flag in flags.vals()) assert flag;
    { entry; prepared; end; checked = Prim.natToNat64(keys.size()) }
  };
}
