// The arrow keys over options laid out in rows that need not be full, as groups of a grid are.
const columns = 7;

function rowsOf<Item>(groups: readonly (readonly Item[])[]): readonly (readonly Item[])[] {
  return groups.flatMap((group) =>
    Array.from({ length: Math.ceil(group.length / columns) }, (_, row) =>
      group.slice(row * columns, (row + 1) * columns),
    ),
  );
}

// The option one row up or down, in the same column or the last one of a shorter row.
function vertical<Item>(rows: readonly (readonly Item[])[], from: Item, by: number): Item {
  const at = rows.findIndex((row) => row.includes(from));
  const column = rows[at]?.indexOf(from) ?? 0;
  const next = rows[at + by];
  return next?.[Math.min(column, next.length - 1)] ?? from;
}

function horizontal<Item>(rows: readonly (readonly Item[])[], from: Item, by: number): Item {
  const all = rows.flat();
  return all[all.indexOf(from) + by] ?? from;
}

// Where an arrow key leads, or `undefined` for any other key.
function stepFrom<Item>(
  groups: readonly (readonly Item[])[],
  from: Item,
  key: string,
): Item | undefined {
  const rows = rowsOf(groups);
  const moves = new Map<string, () => Item>([
    ["ArrowLeft", () => horizontal(rows, from, -1)],
    ["ArrowRight", () => horizontal(rows, from, 1)],
    ["ArrowUp", () => vertical(rows, from, -1)],
    ["ArrowDown", () => vertical(rows, from, 1)],
  ]);
  return moves.get(key)?.();
}

export { stepFrom };
