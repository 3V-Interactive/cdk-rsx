// Management calls execute replica rounds: use only outside measured load.
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';

const request = IDL.Record({canister_id: IDL.Principal});
const memory = IDL.Record({
  wasm_memory_size: IDL.Nat, stable_memory_size: IDL.Nat,
  global_memory_size: IDL.Nat, wasm_binary_size: IDL.Nat,
  custom_sections_size: IDL.Nat, canister_history_size: IDL.Nat,
  wasm_chunk_store_size: IDL.Nat,
});
const settings = IDL.Record({wasm_memory_limit: IDL.Nat, memory_allocation: IDL.Nat});
const response = IDL.Record({memory_size: IDL.Nat, memory_metrics: memory, settings});

export async function resources(pic, cells, sender) {
  const rows = [];
  for (const cell of cells) {
    const reply = await pic.client.updateCall({
      canisterId: Principal.managementCanister(), sender,
      effectivePrincipal: {canisterId: cell.canisterId}, method: 'canister_status',
      payload: new Uint8Array(IDL.encode([request], [{canister_id: cell.canisterId}])),
    });
    rows.push({canister: cell.canisterId.toText(), index: cell.index,
      ...IDL.decode([response], reply.body)[0]});
  }
  return {
    scope: 'Management canister_status outside measured load; calls may execute replica rounds. Wasm/stable memory sizes are logical allocated lengths, not live payload or physically resident bytes.',
    rows,
  };
}
