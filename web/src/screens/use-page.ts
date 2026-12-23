// What the pages with a list and its dialogs share.
import type { RefObject } from "preact";
import { useEffect, useRef } from "preact/hooks";

// What had the focus may be gone once something was done: give it to the heading.
function useKeptFocus(after: number): RefObject<HTMLHeadingElement | null> {
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (after > 0 && document.activeElement === document.body) {
      heading.current?.focus();
    }
  }, [after]);
  return heading;
}

// What is listed may change elsewhere on the page: read it again when told to.
function useFollowed(revision: number, refresh: () => Promise<void>): void {
  const seen = useRef(revision);
  useEffect(() => {
    if (seen.current !== revision) {
      seen.current = revision;
      refresh();
    }
  }, [revision, refresh]);
}

export { useFollowed, useKeptFocus };
