// Typing on a short list highlights the first option that starts with what was typed, as a native
// select does. The same letter again goes on to the next one.
import { useRef } from "preact/hooks";
import type { Option } from "../types.ts";
import { textOf } from "./option-search.ts";
import { folded } from "./use-combobox.ts";

// A pause this long starts a new word.
const pause = 500;

interface TypeAhead {
  // A word is being typed, so a space belongs to it.
  typing: () => boolean;
  // Where the highlight goes, from `active`; `undefined` when nothing starts like that.
  seek: (key: string, options: readonly Option[], active: number) => number | undefined;
}

function useTypeAhead(): TypeAhead {
  const word = useRef({ text: "", at: 0 });
  const typing = (): boolean => word.current.text !== "" && Date.now() - word.current.at < pause;
  return {
    typing,
    seek: (key, options, active): number | undefined => {
      const text = (typing() ? word.current.text : "") + key;
      word.current = { text, at: Date.now() };
      const repeated = [...text].every((letter) => letter === text[0]);
      const wanted = folded(repeated ? key : text);
      const from = repeated ? active + 1 : 0;
      const order = options.map((_, index) => (from + index) % options.length);
      return order.find((index) => {
        const option = options[index];
        return option !== undefined && textOf(option).startsWith(wanted);
      });
    },
  };
}

export { type TypeAhead, useTypeAhead };
