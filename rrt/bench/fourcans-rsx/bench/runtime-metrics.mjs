export const instructions = rows => rows.every(row => row.rts?.lifetimeInstructions !== undefined)
  ? rows.reduce((sum, row) => sum + row.rts.lifetimeInstructions, 0n) : null;
