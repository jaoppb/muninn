import { render, screen } from "@testing-library/preact";
import axe from "axe-core";
import { describe, expect, it, vi } from "vitest";
import { App } from "../src/app.tsx";
import { ErrorBoundary } from "../src/error-boundary.tsx";

function Broken(): never {
  throw new Error("broken screen");
}

describe("the app shell", () => {
  it("renders one empty main landmark", () => {
    render(<App />);

    expect(screen.getByRole("main").textContent).toBe("");
  });

  it("has no accessibility violations", async () => {
    const { container } = render(<App />);

    // jsdom lays nothing out, so colour contrast cannot be computed here.
    const results = await axe.run(container, { rules: { "color-contrast": { enabled: false } } });

    expect(results.violations).toEqual([]);
  });
});

describe("the error boundary", () => {
  it("replaces a broken child with a textless alert and reports the error", async () => {
    const report = vi.spyOn(console, "error").mockImplementation(() => undefined);

    render(
      <ErrorBoundary>
        <Broken />
      </ErrorBoundary>,
    );

    const alert = await screen.findByRole("alert");
    expect(alert.hasAttribute("data-error-boundary")).toBe(true);
    expect(alert.textContent).toBe("");
    expect(report).toHaveBeenCalledWith(expect.objectContaining({ message: "broken screen" }));
  });

  it("renders its children while nothing fails", () => {
    render(
      <ErrorBoundary>
        <p>fine</p>
      </ErrorBoundary>,
    );

    expect(screen.queryByRole("alert")).toBeNull();
  });
});
