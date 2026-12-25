// The arrow keys over options laid out in rows that need not be full, as groups of a grid are.
interface Layout<Item> {
  readonly groups: readonly (readonly Item[])[];
  // How many options a full row holds, which only the rendered grid knows.
  readonly columns: number;
}

// The columns CSS laid out: the computed template lists one track each. 1 while nothing is laid out.
function columnsOf(grid: Element | null): number {
  const tracks = grid === null ? "" : getComputedStyle(grid).gridTemplateColumns;
  return tracks.split(" ").filter((track) => track.endsWith("px")).length || 1;
}

function rowsOf<Item>({ groups, columns }: Layout<Item>): readonly (readonly Item[])[] {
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
function stepFrom<Item>(layout: Layout<Item>, from: Item, key: string): Item | undefined {
  const rows = rowsOf(layout);
  const moves = new Map<string, () => Item>([
    ["ArrowLeft", () => horizontal(rows, from, -1)],
    ["ArrowRight", () => horizontal(rows, from, 1)],
    ["ArrowUp", () => vertical(rows, from, -1)],
    ["ArrowDown", () => vertical(rows, from, 1)],
  ]);
  return moves.get(key)?.();
}

export { columnsOf, stepFrom };
