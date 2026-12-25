// Lays a popup over everything, in the browser's top layer, so no table or dialog clips it or
// grows with it. The popup's parent is its button's box: it opens beside that box, follows it
// when something scrolls, and asks to close once it is out of sight.
import type { RefObject } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { type Box, outOfSight, type Placement, place } from "./place.ts";

interface Popover extends Placement {
  open: boolean;
  // The button scrolled out of sight.
  onHidden: () => void;
  // As wide as the button's box: the lists under a field.
  match?: boolean;
  // The most a list shows before it scrolls.
  cap?: number;
}

// The `overflow` values that clip what reaches past a box.
const clipping = /auto|scroll|hidden|clip/u;

function clipsOf(element: Element): Box[] {
  const { clientWidth, clientHeight } = document.documentElement;
  const window: Box = {
    top: 0,
    left: 0,
    right: clientWidth || globalThis.innerWidth,
    bottom: clientHeight || globalThis.innerHeight,
  };
  const clips = [window];
  for (let box = element.parentElement; box !== null; box = box.parentElement) {
    if (clipping.test(getComputedStyle(box).overflowY)) {
      clips.push(box.getBoundingClientRect());
    }
  }
  return clips;
}

function setLength(popup: HTMLElement, name: string, value: number | undefined): void {
  if (value === undefined) {
    popup.style.removeProperty(name);
  } else {
    popup.style.setProperty(name, `${value}px`);
  }
}

function position(popup: HTMLElement, anchor: Box, options: Popover): void {
  const { match = false, cap = Number.POSITIVE_INFINITY } = options;
  setLength(popup, "--popup-width", match ? anchor.right - anchor.left : undefined);
  // The height it would take with all of its content, whatever it is shrunk to now.
  const content = popup.scrollHeight + popup.offsetHeight - popup.clientHeight;
  const size = { width: popup.offsetWidth, height: Math.min(content, cap) };
  const [window] = clipsOf(popup);
  const view = { width: window?.right ?? 0, height: window?.bottom ?? 0 };
  const { top, left, maxHeight } = place(anchor, size, view, options);
  const limit = Math.min(maxHeight ?? cap, cap);
  setLength(popup, "--popup-top", top);
  setLength(popup, "--popup-left", left);
  setLength(popup, "--popup-max", Number.isFinite(limit) ? limit : undefined);
}

// Calls `follow` when the window, or anything that scrolls, moves or resizes the popup.
function watch(popup: HTMLElement, follow: () => void): () => void {
  const scrolled = (event: Event): void => {
    // Its own scrolling moves nothing.
    if (!(event.target instanceof Node && popup.contains(event.target))) {
      follow();
    }
  };
  const resized = globalThis.ResizeObserver && new ResizeObserver(follow);
  resized?.observe(popup);
  window.addEventListener("scroll", scrolled, true);
  window.addEventListener("resize", follow);
  return (): void => {
    resized?.disconnect();
    window.removeEventListener("scroll", scrolled, true);
    window.removeEventListener("resize", follow);
  };
}

function usePopover(popup: RefObject<HTMLElement | null>, options: Popover): void {
  const latest = useRef(options);
  latest.current = options;
  const { open } = options;
  useLayoutEffect(() => {
    const element = popup.current;
    const anchor = element?.parentElement;
    if (!(open && element && anchor)) {
      return;
    }
    element.showPopover();
    position(element, anchor.getBoundingClientRect(), latest.current);
    const stop = watch(element, (): void => {
      const box = anchor.getBoundingClientRect();
      if (outOfSight(box, clipsOf(anchor))) {
        latest.current.onHidden();
      } else {
        position(element, box, latest.current);
      }
    });
    return (): void => {
      stop();
      if (element.isConnected) {
        element.hidePopover();
      }
    };
  }, [open, popup]);
  // Its content changed, such as the answers of a search.
  useLayoutEffect(() => {
    const element = popup.current;
    const anchor = element?.parentElement;
    if (latest.current.open && element && anchor) {
      position(element, anchor.getBoundingClientRect(), latest.current);
    }
  });
}

export type { Popover };
export { usePopover };
