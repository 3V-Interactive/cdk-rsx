export const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
export const sum = (rows, name) => rows.reduce((n, row) => n + Number(row[name] ?? 0), 0);
export const nestedSum = (rows, group, name) => rows.reduce((n, row) => n + Number(row[group]?.[name] ?? 0), 0);
export const committed = rows => sum(rows, 'channelMessages') + sum(rows, 'directMessages');
export function isDrained(rows) {
  return rows.every(row => Number(row.pending) === 0 &&
    ['outgoing', 'incoming', 'completions', 'activeCalls'].every(key => Number(row.transport[key]) === 0) &&
    (!row.scheduler || (Number(row.scheduler.ready ?? 0) === 0 && Number(row.scheduler.immediateArmed ?? 0) === 0)));
}
export function counters(rows) {
  return {
    admitted: sum(rows, 'admitted'), rejected: sum(rows, 'rejected'), completed: sum(rows, 'completed'),
    failed: sum(rows, 'failed'), committed: committed(rows), channelMessages: sum(rows, 'channelMessages'),
    directMessages: sum(rows, 'directMessages'), directCopies: sum(rows, 'directCopies'), evicted: sum(rows, 'evicted'),
    pending: sum(rows, 'pending'), transportQueued: nestedSum(rows, 'transport', 'incoming') + nestedSum(rows, 'transport', 'outgoing'),
    activeCalls: nestedSum(rows, 'transport', 'activeCalls'), sentBatches: nestedSum(rows, 'metrics', 'sentBatches'),
    callFailures: nestedSum(rows, 'metrics', 'callFailures'),
    instructions: optionalRuntimeSum(rows, 'lifetimeInstructions'), heapBytes: optionalRuntimeSum(rows, 'heapBytes'),
  };
}
// Missing runtime metrics stay unavailable through differences and JSON reports.
// They must not become zero or be inferred from cycle debits.
function optionalRuntimeSum(rows, name) {
  return rows.every(row => row.rts?.[name] !== undefined && row.rts[name] !== null)
    ? nestedSum(rows, 'rts', name) : null;
}
export function subtract(current, previous) {
  return Object.fromEntries(Object.keys(current).map(key => [key, current[key] === null || previous[key] === null ? null : current[key] - (previous[key] ?? 0)]));
}
