import { configure, fireEvent, screen, within } from "@testing-library/preact";
import { looked } from "./look.ts";
import { answer, open, type Routes, signedIn } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const listKey = "GET /tags";
const createKey = "POST /tags";

function tag(id: string, name: string, more: Record<string, unknown> = {}) {
  return looked({ id, name, archivedAt: null, version: 1, ...more });
}

const groceries = tag("g", "Mercado", { icon: "supermarket" });
const home = tag("h", "Casa");
const works = tag("w", "Reforma", { archivedAt: "2026-03-10T12:30:05.007Z", version: 2 });

const page = (items: unknown[], next: string | null = null) => answer({ items, next });

function visit(routes: Routes) {
  return open("/organize/tags", { ...signedIn(), ...routes });
}

function type(label: string, value: string): void {
  fireEvent.input(screen.getByLabelText(label), { target: { value } });
}

function press(name: string, scope: HTMLElement = document.body): void {
  fireEvent.click(within(scope).getByRole("button", { name }));
}

const dialog = (): HTMLElement => screen.getByRole("dialog");

async function choose(name: string, action: string): Promise<void> {
  fireEvent.click(await screen.findByRole("button", { name: `Actions for ${name}` }));
  fireEvent.click(screen.getByRole("menuitem", { name: action }));
}

// The names of the rows of a list, in the order shown.
function names(label: string): string[] {
  const list = screen.getByRole("list", { name: label });
  return within(list)
    .getAllByRole("listitem")
    .map((item) => item.textContent ?? "");
}

export {
  choose,
  createKey,
  dialog,
  groceries,
  home,
  listKey,
  names,
  page,
  press,
  tag,
  type,
  visit,
  works,
};
