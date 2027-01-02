// A card takes a purchase in 1 to 24 installments.
import { countIn } from "../../components/shared/count.ts";

const installmentRange = { min: 1, max: 24 };

const mistyped = (text: string | undefined): boolean =>
  text !== undefined && countIn(text, installmentRange) === undefined;

export { installmentRange, mistyped };
