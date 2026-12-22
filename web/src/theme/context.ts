import { createContext } from "preact";
import { useContext } from "preact/hooks";
import type { Theme } from "./theme.ts";

interface ThemeChoice {
  theme: Theme;
  setTheme: (theme: Theme) => void;
}

const ThemeContext = createContext<ThemeChoice | undefined>(undefined);

function useTheme(): ThemeChoice {
  const value = useContext(ThemeContext);
  if (value === undefined) {
    throw new Error("useTheme needs a ThemeProvider");
  }
  return value;
}

export { type ThemeChoice, ThemeContext, useTheme };
