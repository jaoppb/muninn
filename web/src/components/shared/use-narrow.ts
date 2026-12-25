import { useEffect, useState } from "preact/hooks";

// Below Tailwind's `md`.
const query = "(max-width: 767.98px)";

// Whether popups are bottom sheets. jsdom has no `matchMedia`, and counts as wide.
function useNarrow(): boolean {
  const [narrow, setNarrow] = useState(() => globalThis.matchMedia?.(query).matches ?? false);
  useEffect(() => {
    const media = globalThis.matchMedia?.(query);
    const changed = (): void => setNarrow(media?.matches ?? false);
    media?.addEventListener("change", changed);
    return (): void => media?.removeEventListener("change", changed);
  }, []);
  return narrow;
}

export { useNarrow };
