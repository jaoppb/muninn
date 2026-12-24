// jsdom lays nothing out, so the sheet's shape is checked from the classes that give it: the live
// check covers what they draw.
import { readFileSync } from "node:fs";
import { screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ToastRegion } from "../../src/components/molecules/toast.tsx";
import { Dialog, DialogActions } from "../../src/components/organisms/dialog.tsx";
import { show } from "./support.tsx";

const nothing = (): undefined => undefined;

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

function open(roomy = false): { dialog: HTMLElement; classes: string[] } {
  show(
    <Dialog title="Void entry" onClose={nothing} roomy={roomy}>
      <DialogActions>
        <button type="button">Cancel</button>
      </DialogActions>
    </Dialog>,
  );
  const dialog = screen.getByRole("dialog", { name: "Void entry" });
  return { dialog, classes: dialog.className.split(" ") };
}

describe("a dialog on a narrow screen", () => {
  it("is a sheet on the bottom edge, as tall as its content", () => {
    const { classes } = open();

    expect(classes).toEqual(expect.arrayContaining(["mt-auto", "mb-0", "mx-0", "h-fit", "w-full"]));
    expect(classes).not.toContain("h-dvh");
  });

  it("rounds only its top corners and stops 48px below the top, scrolling inside", () => {
    const { classes } = open();

    expect(classes).toContain("rounded-t-lg");
    expect(classes).toContain("max-h-[calc(100dvh-3rem)]");
    expect(classes).toEqual(expect.arrayContaining(["overflow-y-auto", "overscroll-contain"]));
  });

  it("stays a centered 480px dialog from 768px up", () => {
    const { classes } = open();

    expect(classes).toEqual(
      expect.arrayContaining(["md:m-auto", "md:max-h-[90dvh]", "md:w-120", "md:rounded-lg"]),
    );
    expect(classes).toContain("md:p-6");
  });

  it.each([
    [false, "p-4"],
    [true, "p-6"],
  ])("keeps 16px inside, or 24px where the frame draws it (%s)", (roomy, padding) => {
    expect(open(roomy).classes).toContain(padding);
  });

  it("spreads its actions over the width, and only there", () => {
    open();

    const actions = screen.getByRole("button", { name: "Cancel" }).parentElement;

    expect(actions?.className.split(" ")).toEqual(
      expect.arrayContaining(["*:flex-1", "md:*:flex-none", "md:justify-end"]),
    );
  });

  it("takes the focus and gives it back to what opened it", async () => {
    const opener = document.body.appendChild(document.createElement("button"));
    opener.focus();
    const view = show(
      <Dialog title="Void entry" onClose={nothing}>
        <input data-initial-focus={true} aria-label="Name" />
      </Dialog>,
    );

    const name = screen.getByRole("textbox", { name: "Name" });
    await vi.waitFor(() => expect(document.activeElement).toBe(name));
    view.unmount();

    await vi.waitFor(() => expect(document.activeElement).toBe(opener));
    opener.remove();
  });
});

describe("a notification over a sheet", () => {
  it("is at the top, clear of the actions", () => {
    const { container } = show(<ToastRegion inDialog={true} />);

    const classes = container.firstElementChild?.className.split(" ");

    expect(classes).toContain("top-4");
    expect(classes).not.toContain("bottom-20");
  });

  it("stays above the bottom bar on the page", () => {
    show(<ToastRegion />);

    const region = screen.getByRole("region", { name: "Notifications" });

    expect(region.className.split(" ")).toContain("bottom-20");
  });
});

describe("the on-screen keyboard", () => {
  it("shrinks the page, so a sheet stays above it", () => {
    expect(readFileSync("index.html", "utf8")).toContain("interactive-widget=resizes-content");
  });
});
