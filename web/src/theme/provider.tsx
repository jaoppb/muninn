import type { ComponentChildren, VNode } from "preact";
import { useLayoutEffect, useMemo } from "preact/hooks";
import { choosing, type PreferencesStore } from "../preferences/store.ts";
import { useStored } from "../preferences/use-stored.ts";
import { type ThemeChoice, ThemeContext } from "./context.ts";

interface Props {
  store: PreferencesStore;
  children: ComponentChildren;
}

function ThemeProvider({ store, children }: Props): VNode {
  const theme = useStored(store).theme ?? "system";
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
        store.save(choosing(store.load(), { name: "theme", value: next }, false));
      },
    }),
    [theme, store],
  );
  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}

export { ThemeProvider };
