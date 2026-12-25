import { cleanup, render } from "@testing-library/preact";
import { useEffect } from "preact/hooks";
import { describe, expect, it, vi } from "vitest";

const cleanedUp = vi.fn();

function Listening(): null {
  useEffect(() => cleanedUp, []);
  return null;
}

describe("the effects of an unmounted component", () => {
  it("are cleaned up without waiting for a timer that could outlive jsdom", async () => {
    render(<Listening />);

    cleanup();
    await Promise.resolve();

    expect(cleanedUp).toHaveBeenCalledOnce();
  });
});
