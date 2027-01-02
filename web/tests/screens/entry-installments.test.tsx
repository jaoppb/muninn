import { fireEvent } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { add, closed, control, fill, press, sentBody } from "./entry-card-support.tsx";
import { inDialog } from "./transfers-support.tsx";

const wrong = "Enter a number from 1 to 24.";
const preview = /statement, due|First of/u;
const firstOfThree = /First of R\$333\.34/u;

beforeEach(() => {
  localStorage.clear();
});

const count = () => control("Installments");
const type = (value: string): void => {
  fireEvent.input(count(), { target: { value } });
};
const leave = (): void => {
  fireEvent.focusOut(count(), { relatedTarget: null });
};
const button = (name: "less" | "more") =>
  inDialog().getByRole("button", { name: `One installment ${name}` });
const key = (name: string): void => {
  fireEvent.keyDown(count(), { key: name });
};

async function opened() {
  const app = await add();
  await fill("1000.00");
  return app;
}

describe("the installments of a purchase", () => {
  it("are typed on a numeric keyboard or stepped, with the unit shown", async () => {
    await opened();

    expect(count().getAttribute("inputmode")).toBe("numeric");
    fireEvent.click(button("more"));
    fireEvent.click(button("more"));

    expect(count().value).toBe("3");
    expect(count().parentElement?.textContent).toContain("×");
    expect(inDialog().getByText(firstOfThree)).toBeTruthy();
    fireEvent.click(button("less"));
    expect(count().value).toBe("2");
    expect(await violations(document.body)).toEqual([]);
  });

  it("stop at 1 and 24, where the button is disabled and does nothing", async () => {
    await opened();

    expect(button("less").getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(button("less"));
    expect(count().value).toBe("1");
    type("24");
    expect(button("more").getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(button("more"));
    expect(count().value).toBe("24");
    expect(button("less").getAttribute("aria-disabled")).toBe("false");
  });

  it("follow the arrows, Home and End", async () => {
    await opened();

    key("End");
    expect(count().value).toBe("24");
    key("ArrowDown");
    expect(count().value).toBe("23");
    key("Home");
    expect(count().value).toBe("1");
    key("ArrowUp");
    expect(count().value).toBe("2");
  });
});

describe("wrong installments", () => {
  it.each(["0", "25", "2.5", ""])("explain %j once left, keeping it", async (text) => {
    await opened();

    type(text);
    expect(inDialog().queryByText(wrong)).toBeNull();
    expect(inDialog().queryByText(preview)).toBeNull();
    leave();

    expect(inDialog().getByText(wrong)).toBeTruthy();
    expect(count().value).toBe(text);
    expect(count().getAttribute("aria-invalid")).toBe("true");
  });

  it("drop the explanation as soon as the number is right", async () => {
    await opened();
    type("30");
    leave();

    type("3");

    expect(inDialog().queryByText(wrong)).toBeNull();
  });

  it("are not saved while wrong", async () => {
    const { sent } = await opened();
    type("30");

    press("Save");

    expect(await inDialog().findByText(wrong)).toBeTruthy();
    expect(sent("POST /expenses")).toEqual([]);
  });
});

describe("stepping from a wrong number", () => {
  it("goes from a number out of range to the nearest limit", async () => {
    await opened();
    type("30");

    fireEvent.click(button("less"));
    expect(count().value).toBe("24");
    type("0");
    fireEvent.click(button("more"));
    expect(count().value).toBe("1");
  });

  it("goes back from no number to the last valid one", async () => {
    const { sent } = await opened();
    type("5");
    type("");

    fireEvent.click(button("more"));
    expect(count().value).toBe("5");
    press("Save");

    await closed();
    const body = await sentBody(sent("POST /expenses"));
    expect(body.paidFrom).toMatchObject({ installments: { count: 5 } });
  });
});
