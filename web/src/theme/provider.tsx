import type { ComponentChildren, VNode } from "preact";
import { useLayoutEffect, useMemo, useState } from "preact/hooks";
import type { PreferencesStore } from "../preferences/store.ts";
import { type ThemeChoice, ThemeContext } from "./context.ts";

interface Props {
  store: PreferencesStore;
  children: ComponentChildren;
}

function ThemeProvider({ store, children }: Props): VNode {
  const [theme, setChosen] = useState(() => store.load().theme ?? "system");
  useLayoutEffect(() => {
    const root = document.documentElement;
    if (theme === "system") {
      root.removeAttribute("data-theme");
    } else {
      root.setAttribute("data-theme", theme);
    }
  }, [theme]);
  const value = useMemo<ThemeChoice>(
    () => ({
      theme,
      setTheme(next): void {
        store.save({ ...store.load(), theme: next });
        setChosen(next);
      },
    }),
    [theme, store],
  );
  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}

export { ThemeProvider };
