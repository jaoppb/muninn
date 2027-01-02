// Adding an expense paid with a card.
import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { expect } from "vitest";
import { card, page } from "./cards-support.tsx";
import { show } from "./entries-support.tsx";
import { answer, status } from "./support.tsx";
import { inDialog, pick } from "./transfers-support.tsx";

const ana = card("c1", "Nubank da Ana", { closingDay: 23, dueDay: 30 });

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const press = (name: string): void => {
  fireEvent.click(inDialog().getByRole("button", { name }));
};
const control = (label: string) => inDialog().getByLabelText<HTMLInputElement>(label);
const sentBody = async (requests: Request[]) =>
  (await requests.at(-1)?.clone().json()) as Record<string, unknown>;

async function ready(): Promise<void> {
  await waitFor(() =>
    expect(inDialog().getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(
      false,
    ),
  );
}

async function add(cards: unknown[] = [ana]) {
  const app = show({ "GET /cards": page(cards), "POST /expenses": answer({}, status.created) });
  const [button] = await screen.findAllByRole("button", { name: "Add" });
  fireEvent.click(button as HTMLElement);
  await screen.findByRole("dialog", { name: "Add entry" });
  await ready();
  pick("Payment method", "Credit card");
  return app;
}

async function fill(amount: string, date = "12/22/2026"): Promise<void> {
  fireEvent.input(control("Amount"), { target: { value: amount } });
  fireEvent.input(control("Date"), { target: { value: date } });
  const place = inDialog().getByRole("combobox", { name: "Place" });
  fireEvent.input(place, { target: { value: "padaria central" } });
  await inDialog().findAllByRole("option");
  fireEvent.keyDown(place, { key: "Enter" });
}

export { add, ana, closed, control, fill, press, ready, sentBody };
