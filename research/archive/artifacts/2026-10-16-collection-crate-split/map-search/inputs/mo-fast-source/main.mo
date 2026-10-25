// Fresh persistent comparator for the rooted RSX Map search workload.
import Prim "mo:⛔";
import Nat64 "mo:core/Nat64";
import Map "mo:fast/Map";

persistent actor {
  type Operation = { #LookupHit; #LookupMiss; #InsertNew; #Replace; #Delete };
  type Sample = { instructions : Nat64; loop_instructions : Nat64; operations : Nat64; checked_reads : Nat64 };
  type State = { entries : Nat64; counters : [(Text, Nat64)] };
  type SearchOperation = { #Entries; #Keys; #Find };
  type SearchRequest = { operation : SearchOperation; lower : Nat64; limit : Nat64; target : ?Nat64 };
  type SearchOutput = { examined : Nat64; checksum : Nat64; entries : [(Nat64, Nat64)]; keys : [Nat64]; found : ?(Nat64, Nat64) };
  type SearchSample = { instructions : Nat64; loop_instructions : Nat64; output : SearchOutput };

  let memory = { entries = Map.empty<Nat64, Nat64>() };

  func ordinal(key : Nat64) : Nat64 {
    if (key < 9223372036854775808) key * 2 else (key - 9223372036854775808) * 2 + 1
  };

  func digestStep(hash : Nat64, value : Nat64) : Nat64 {
    (hash *% 1099511628211) ^ value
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
      case (#LookupHit or #LookupMiss) { for (flag in flags.values()) assert flag; Prim.natToNat64(keys.size()) };
      case _ 0;
    };
    { instructions; loop_instructions = inner; operations = Prim.natToNat64(keys.size()); checked_reads }
  };

  public func search(request : SearchRequest) : async SearchSample {
    assert request.operation == #Find or request.limit <= 256;
    let limit = Prim.nat64ToNat(request.limit);
    let begin = Prim.performanceCounter(0);
    let start = Prim.performanceCounter(0);
    let output : SearchOutput = switch request.operation {
      case (#Find) {
        var examined : Nat64 = 0;
        let found = Map.find<Nat64, Nat64>(memory.entries, func(key, _) {
          examined += 1;
          switch request.target { case null false; case (?target) key == target }
        });
        let checksum : Nat64 = switch found {
          case null 0;
          case (?(key, value)) digestStep(digestStep(0, key), value);
        };
        { examined; checksum; found; entries = []; keys = [] }
      };
      case (#Entries) {
        // entriesFrom seeks lazily: its first next() is inside this interval.
        let cursor = Map.entriesFrom(memory.entries, Nat64.compare, request.lower);
        let buffer = Prim.Array_init<(Nat64, Nat64)>(limit, (0, 0));
        var count = 0;
        var checksum : Nat64 = 0;
        label collect while (count < limit) {
          switch (cursor.next()) {
            case null { break collect };
            case (?entry) {
              let (key, value) = entry;
              checksum := digestStep(digestStep(checksum, key), value);
              buffer[count] := entry;
              count += 1;
            };
          }
        };
        let entries = Prim.Array_tabulate<(Nat64, Nat64)>(count, func(i) { buffer[i] });
        { examined = Prim.natToNat64(count); checksum; entries; keys = []; found = null }
      };
      case (#Keys) {
        // Map has no keysFrom. Project stored tuple keys without copying values.
        let cursor = Map.entriesFrom(memory.entries, Nat64.compare, request.lower);
        let buffer = Prim.Array_init<Nat64>(limit, 0);
        var count = 0;
        var checksum : Nat64 = 0;
        label collect while (count < limit) {
          switch (cursor.next()) {
            case null { break collect };
            case (?(key, _)) {
              checksum := digestStep(checksum, key);
              buffer[count] := key;
              count += 1;
            };
          }
        };
        let keys = Prim.Array_tabulate<Nat64>(count, func(i) { buffer[i] });
        { examined = Prim.natToNat64(count); checksum; entries = []; keys; found = null }
      };
    };
    let inner = Prim.performanceCounter(0) - start;
    let instructions = Prim.performanceCounter(0) - begin;
    { instructions; loop_instructions = inner; output }
  };

  public query func verify(keys : [Nat64], value_offset : ?Nat64) : async Nat64 {
    for (key in keys.values()) {
      let expected = switch value_offset { case (?offset) ?(ordinal(key) + offset); case null null };
      assert Map.getNat64(memory.entries, key) == expected;
    };
    Prim.natToNat64(keys.size())
  };

  public query func state() : async State {
    { entries = Prim.natToNat64(Map.size(memory.entries)); counters = [] }
  };
}
