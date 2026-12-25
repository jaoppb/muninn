import { configure, fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { account } from "./accounts-support.tsx";
import { looked } from "./look.ts";
import { answer, open, type Reply, type Routes, signedIn, status } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const main = account("a", "Conta corrente");
const savings = account("b", "Poupança");

const page = (items: unknown[]) => answer({ items, next: null });

const named = (id: string, name: string) =>
  looked({ id, name, archivedAt: null, version: 1 }) as unknown as Stocked;

const plain = (text: string): string =>
  text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();

interface Stocked {
  readonly name: string;
  readonly archivedAt: string | null;
}

// A list as the server answers it: `archived`, `search` and `limit` apply.
const stocked =
  (...items: Stocked[]) =>
  (request: Request): Reply => {
    const query = new URL(request.url).searchParams;
    const archived = query.get("archived");
    const wanted = plain(query.get("search") ?? "");
    const found = items.filter(
      (item) =>
        (archived === null || String(item.archivedAt !== null) === archived) &&
        plain(item.name).includes(wanted),
    );
    return page(found.slice(0, Number(query.get("limit") ?? "50")));
  };

const bakery = named("p", "Padaria Central");
const employer = named("s", "Empresa Ltda");
const market = named("t", "mercado");

// A server with one account, one of each name and that accepts what is sent.
const books = (): Routes => ({
  ...signedIn(),
  "GET /accounts": page([main]),
  "GET /cards": page([]),
  "GET /places": stocked(bakery),
  "GET /sources": stocked(employer),
  "GET /tags": stocked(market),
  "POST /expenses": answer({}, status.created),
  "POST /incomes": answer({}, status.created),
});

async function add(routes: Routes = {}, path = "/accounts") {
  const app = open(path, { ...books(), ...routes });
  const [button] = await screen.findAllByRole("button", { name: "Add" });
  (button as HTMLElement).focus();
  fireEvent.click(button as HTMLElement);
  await screen.findByRole("dialog", { name: "Add entry" });
  return { ...app, button: button as HTMLElement };
}

const field = (label: string): HTMLInputElement =>
  within(screen.getByRole("dialog")).getByLabelText<HTMLInputElement>(label);

const picker = (name: string): HTMLInputElement =>
  within(screen.getByRole("dialog")).getByRole<HTMLInputElement>("combobox", { name });

// The lists have arrived once the form can be sent.
async function ready(): Promise<void> {
  const save = await screen.findByRole<HTMLButtonElement>("button", { name: "Save" });
  await waitFor(() => {
    if (save.disabled) {
      throw new Error("the lists are still loading");
    }
  });
}

function type(input: HTMLElement, value: string): void {
  fireEvent.input(input, { target: { value } });
}

// As the keyboard does it: type, then Enter on what is highlighted.
async function choose(name: string, typed: string): Promise<void> {
  type(picker(name), typed);
  await screen.findAllByRole("option");
  fireEvent.keyDown(picker(name), { key: "Enter" });
}

function press(name: string): void {
  fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name }));
}

async function fill(amount = "182.40"): Promise<void> {
  await ready();
  type(field("Amount"), amount);
  await choose("Place", "padaria central");
}

export {
  add,
  bakery,
  books,
  choose,
  employer,
  field,
  fill,
  main,
  market,
  named,
  page,
  picker,
  press,
  ready,
  savings,
  stocked,
  type,
};
