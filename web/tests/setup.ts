import { cleanup } from "@testing-library/preact";
import { options } from "preact";
import { afterEach, vi } from "vitest";

// Preact runs effects, and the cleanups of unmounted components, after the next frame. Those
// timers outlive jsdom when a test file ends first, so tests run them in a microtask instead.
options.requestAnimationFrame = (flush): void => {
  queueMicrotask(flush);
};

afterEach(() => {
  if (typeof document !== "undefined") {
    cleanup();
  }
  vi.restoreAllMocks();
});

// jsdom has no popover API.
if (typeof HTMLElement !== "undefined" && !("showPopover" in HTMLElement.prototype)) {
  Object.assign(HTMLElement.prototype, {
    // The top layer is the browser's; what jsdom needs is the popup shown, not hidden by its
    // default style.
    showPopover(this: HTMLElement): void {
      this.style.display = "block";
    },
    hidePopover(this: HTMLElement): void {
      this.style.removeProperty("display");
    },
  });
}

// jsdom has `<dialog>` but not its modal methods.
if (typeof HTMLDialogElement !== "undefined" && !("showModal" in HTMLDialogElement.prototype)) {
  Object.assign(HTMLDialogElement.prototype, {
    showModal(this: HTMLDialogElement): void {
      this.setAttribute("open", "");
    },
    close(this: HTMLDialogElement): void {
      this.removeAttribute("open");
    },
  });
}
