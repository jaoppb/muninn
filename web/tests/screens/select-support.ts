// A select is a button that opens a list: what a person does with it.
import { fireEvent, screen } from "@testing-library/preact";

function choose(control: HTMLElement, option: string | RegExp): void {
  fireEvent.click(control);
  fireEvent.click(screen.getByRole("option", { name: option }));
}

// What the list offers, read and closed again.
function offered(control: HTMLElement): string[] {
  fireEvent.click(control);
  const names = screen.getAllByRole("option").map((option) => option.textContent ?? "");
  fireEvent.click(control);
  return names;
}

export { choose, offered };
