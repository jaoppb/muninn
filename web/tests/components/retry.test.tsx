import { cleanup, screen } from "@testing-library/preact";
import { afterEach, describe, expect, it } from "vitest";
import { StatePanel } from "../../src/components/organisms/state-panel.tsx";
import { Unreachable } from "../../src/screens/boot.tsx";
import { show, violations } from "./support.tsx";

const nothing = (): undefined => undefined;
const primary = "bg-accent-solid";

afterEach(cleanup);

describe("trying again", () => {
  it("is the primary button of an error panel", () => {
    show(<StatePanel kind="error" title="Title" body="Body" action={{ onSelect: nothing }} />);

    expect(screen.getByRole("button", { name: "Try again" }).className).toContain(primary);
  });

  it("leaves the action of an empty panel secondary", () => {
    const action = { label: "Add", onSelect: nothing };

    show(<StatePanel kind="empty" title="Title" body="Body" action={action} />);

    expect(screen.getByRole("button", { name: "Add" }).className).not.toContain(primary);
  });

  it("is offered under the raven when the server cannot be reached", async () => {
    const { container } = show(<Unreachable onRetry={nothing} />);

    expect(screen.getByRole("button", { name: "Try again" }).className).toContain(primary);
    expect(container.querySelectorAll("main svg[aria-hidden='true']").length).toBeGreaterThan(1);
    expect(await violations(container)).toEqual([]);
  });
});
