// A whole number inside a range, as typed and as stepped.
interface Range {
  readonly min: number;
  readonly max: number;
}

const whole = /^\s*-?\d+\s*$/u;

const clamp = (count: number, { min, max }: Range): number => Math.max(min, Math.min(count, max));

// `undefined` when the text is not a whole number of the range.
function countIn(text: string, range: Range): number | undefined {
  const count = whole.test(text) ? Number(text) : undefined;
  return count === undefined || clamp(count, range) !== count ? undefined : count;
}

interface Step {
  readonly text: string;
  // The last valid number.
  readonly last: number;
  readonly by: 1 | -1;
}

// From outside the range, the nearest limit; from no whole number, the last valid one.
function stepped({ text, last, by }: Step, range: Range): number {
  if (countIn(text, range) !== undefined) {
    return clamp(Number(text) + by, range);
  }
  return whole.test(text) ? clamp(Number(text), range) : last;
}

export { countIn, type Range, stepped };
