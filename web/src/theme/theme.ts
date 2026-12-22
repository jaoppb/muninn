// The theme choice. `system` follows the device; the other two override it (see tokens.css).
type Theme = "light" | "dark" | "system";

const themes: readonly Theme[] = ["light", "dark", "system"];

function isTheme(value: unknown): value is Theme {
  return themes.some((theme) => theme === value);
}

export { isTheme, type Theme, themes };
