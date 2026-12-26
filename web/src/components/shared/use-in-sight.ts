// A list that scrolls keeps the option the arrows reached in view.
import type { RefObject } from "preact";
import { useEffect } from "preact/hooks";

// `shown` is false while the list is closed, so a list opened again scrolls to its option.
function useInSight(list: RefObject<HTMLElement | null>, active: number, shown: boolean): void {
  useEffect(() => {
    if (shown) {
      const option = list.current?.querySelectorAll("[role=option]")[active];
      option?.scrollIntoView?.({ block: "nearest" });
    }
  }, [list, active, shown]);
}

export { useInSight };
