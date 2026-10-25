export const idlFactory = ({ IDL }) => {
  const MixedSnapshot = IDL.Record({
    'native_abi' : IDL.Vec(IDL.Nat8),
    'native' : IDL.Tuple(IDL.Nat32, IDL.Nat64),
    'encoded_contract' : IDL.Vec(IDL.Nat8),
    'size' : IDL.Nat64,
    'encoded' : IDL.Tuple(IDL.Nat32, IDL.Nat64),
  });
  const Snapshot = IDL.Record({
    'status' : IDL.Text,
    'labels' : IDL.Vec(IDL.Text),
    'shared_amount' : IDL.Opt(IDL.Nat64),
    'migrated' : IDL.Bool,
    'version' : IDL.Nat32,
    'enabled' : IDL.Bool,
    'number' : IDL.Vec(IDL.Nat8),
    'aliases' : IDL.Vec(IDL.Tuple(IDL.Nat64, IDL.Nat64)),
    'shared_identity' : IDL.Opt(IDL.Nat64),
    'accepted' : IDL.Opt(IDL.Bool),
    'queued' : IDL.Vec(IDL.Nat64),
    'amount' : IDL.Nat,
    'payload' : IDL.Vec(IDL.Nat8),
  });
  return IDL.Service({
    'change_shared' : IDL.Func([IDL.Nat64], [], []),
    'detach_one' : IDL.Func([], [], []),
    'layout' : IDL.Func([], [IDL.Nat64, IDL.Nat64], ['query']),
    'mixed_snapshot' : IDL.Func([], [MixedSnapshot], ['query']),
    'move_alias' : IDL.Func([], [], []),
    'populate' : IDL.Func([IDL.Nat64, IDL.Nat32, IDL.Nat8, IDL.Bool], [], []),
    'set_number' : IDL.Func([IDL.Vec(IDL.Nat8), IDL.Bool], [], []),
    'snapshot' : IDL.Func([], [Snapshot], ['query']),
  });
};
export const init = ({ IDL }) => { return []; };
