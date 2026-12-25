// Where a popup goes beside its button, in the window's coordinates.
interface Box {
  top: number;
  bottom: number;
  left: number;
  right: number;
}

interface Size {
  width: number;
  height: number;
}

interface Placement {
  // The edge of the popup that lines up with the button's.
  align: "start" | "end";
  // What to do when it fits neither below nor above: a list shrinks and scrolls, a calendar or a
  // menu moves inside the window, over its button.
  fit: "shrink" | "move";
}

interface Spot {
  top: number;
  left: number;
  maxHeight: number | undefined;
}

// A list under a field: as wide as it, and 240px at most.
const listPlacement = { align: "start", fit: "shrink", match: true, cap: 240 } as const;

// Between the button and the popup, and between the popup and the window's edge.
const gap = 4;
const margin = 8;

function clamp(value: number, low: number, high: number): number {
  return Math.max(low, Math.min(value, high));
}

function inside(anchor: Box, height: number, window: number): Omit<Spot, "left"> {
  const room = window - 2 * margin;
  const top = clamp(anchor.bottom + gap, margin, window - margin - height);
  return { top: Math.max(top, margin), maxHeight: height > room ? room : undefined };
}

// The side of the button with more room, filled to the window's edge.
function shrunk(anchor: Box, window: number): Omit<Spot, "left"> {
  const below = window - margin - anchor.bottom - gap;
  const above = anchor.top - gap - margin;
  return below >= above
    ? { top: anchor.bottom + gap, maxHeight: below }
    : { top: margin, maxHeight: above };
}

function vertical(anchor: Box, height: number, window: number, fit: Placement["fit"]) {
  if (anchor.bottom + gap + height <= window - margin) {
    return { top: anchor.bottom + gap, maxHeight: undefined };
  }
  if (anchor.top - gap - height >= margin) {
    return { top: anchor.top - gap - height, maxHeight: undefined };
  }
  return fit === "move" ? inside(anchor, height, window) : shrunk(anchor, window);
}

function place(anchor: Box, popup: Size, window: Size, { align, fit }: Placement): Spot {
  const wanted = align === "start" ? anchor.left : anchor.right - popup.width;
  return {
    ...vertical(anchor, popup.height, window.height, fit),
    left: clamp(wanted, margin, window.width - margin - popup.width),
  };
}

// Nothing of the button shows in one of the boxes that clip it.
function outOfSight(anchor: Box, clips: readonly Box[]): boolean {
  return clips.some((clip) => anchor.bottom <= clip.top || anchor.top >= clip.bottom);
}

export type { Box, Placement, Size, Spot };
export { listPlacement, outOfSight, place };
