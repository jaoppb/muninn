import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { today } from "../../src/i18n/date.ts";
import { violations } from "../components/support.tsx";
import { account } from "./accounts-support.tsx";
import {
  add,
  books,
  choose,
  field,
  fill,
  main,
  page,
  picker,
  press,
  ready,
  savings,
  type,
} from "./entry-support.tsx";
import { answer, open, refusal, status, user } from "./support.tsx";
import { pick } from "./transfers-support.tsx";

const unavailable = 503;
const invalid = 422;
const notFound = 404;
const uuidSeven = /^.{14}7/u;
const remember = (id: string) =>
  localStorage.setItem("muninn.preferences", JSON.stringify({ account: id }));

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

async function body(requests: Request[]): Promise<Record<string, unknown>> {
  return (await requests.at(-1)?.clone().json()) as Record<string, unknown>;
}

describe("adding an expense", () => {
  it("starts on the amount, with today and no accessibility violations", async () => {
    const { container } = await add();
    await ready();

    expect(document.activeElement).toBe(field("Amount"));
    expect(field("Paid with").value).toBe("a");
    expect(await violations(container)).toEqual([]);
  });

  it("records what was typed, says so and gives the focus back", async () => {
    const { sent, button } = await add();
    await fill();
    await choose("Tags", "merc");
    type(field("Note (optional)"), "bread");

    press("Save");

    await closed();
    expect(await body(sent("POST /expenses"))).toEqual({
      id: expect.stringMatching(uuidSeven),
      value: { minorUnits: 18_240, currency: "BRL" },
      date: today(),
      paidFrom: { type: "account", accountId: "a", method: { type: "pix" } },
      placeId: "p",
      tagIds: ["t"],
      note: "bread",
    });
    expect(screen.getByText("Expense saved")).toBeTruthy();
    expect(document.activeElement).toBe(button);
  });

  it("reads the balances on screen again", async () => {
    const after = account("a", "Conta corrente", {
      balance: { minorUnits: 100, currency: "BRL" },
    });
    await add({ "GET /accounts": [page([main]), page([main]), page([after])] }, "/accounts");
    await fill();

    press("Save");

    expect(await screen.findByText("R$1.00")).toBeTruthy();
  });

  it("says what is missing and sends nothing", async () => {
    const { sent } = await add({ "GET /accounts": page([main, savings]) });
    await ready();

    press("Save");

    expect(await screen.findByText("Enter an amount above zero.")).toBeTruthy();
    expect(screen.getByText("Choose an account.")).toBeTruthy();
    expect(screen.getByText("Enter a place.")).toBeTruthy();
    expect(document.activeElement).toBe(field("Amount"));
    expect(sent("POST /expenses")).toHaveLength(0);
  });
});

describe("the account of an entry", () => {
  it("shows the icon of its bank when it has none of its own", async () => {
    const at = account("a", "Conta corrente", {
      bank: {
        id: "n1",
        name: "Nubank",
        look: { icon: "brand-nubank", color: null },
        archivedAt: null,
      },
    });
    await add({ "GET /accounts": answer({ items: [at], next: null }) });
    await ready();

    const icon = field("Paid with").querySelector("[data-icon]");

    expect(icon?.getAttribute("data-icon")).toBe("brand-nubank");
  });

  it("preselects the account of the last entry and remembers the one used", async () => {
    remember("b");
    await add({ "GET /accounts": page([main, savings]) });
    await fill();
    expect(field("Paid with").value).toBe("b");
    pick("Paid with", "Conta corrente");

    press("Save");

    await closed();
    expect(localStorage.getItem("muninn.preferences")).toContain('"account":"a"');
  });

  it("asks for the account when the remembered one is gone", async () => {
    remember("gone");
    await add({ "GET /accounts": page([main, savings]) });
    await ready();

    expect(field("Paid with").value).toBe("");
  });
});

describe("saving and adding another", () => {
  it("keeps the date and account and clears the rest", async () => {
    const { sent } = await add({ "GET /accounts": page([main, savings]) });
    await ready();
    pick("Paid with", "Poupança");
    type(field("Date"), "01/05/2026");
    await fill();
    await choose("Tags", "merc");

    press("Save and add another");

    expect(await screen.findByText("Expense saved")).toBeTruthy();
    await waitFor(() => expect(field("Amount").value).toBe(""));
    expect(field("Date").value).toBe("01/05/2026");
    expect(field("Paid with").value).toBe("b");
    expect(picker("Place").value).toBe("");
    expect(screen.queryByRole("button", { name: "Remove tag mercado" })).toBeNull();
    await vi.waitFor(() => expect(document.activeElement).toBe(field("Amount")));
    await fill("5");
    press("Save");
    await closed();
    const [first, second] = sent("POST /expenses");
    const ids = await Promise.all([first?.json(), second?.json()]);
    expect(new Set(ids.map((entry) => (entry as { id: string }).id)).size).toBe(2);
  });
});

describe("a save the server refuses", () => {
  it("says so and sends the same id again", async () => {
    const answers = [refusal(unavailable, "unavailable"), answer({}, status.created)];
    const { sent } = await add({ "POST /expenses": answers });
    await fill();

    press("Save");
    expect((await screen.findByRole("alert")).textContent).toBe("Something went wrong. Try again.");
    press("Save");

    await closed();
    const [first, second] = sent("POST /expenses");
    const bodies = await Promise.all([first?.json(), second?.json()]);
    expect(bodies[1]).toEqual(bodies[0]);
  });

  it("takes an entry the server already has as saved", async () => {
    await add({ "POST /expenses": refusal(status.conflict, "already_exists") });
    await fill();

    press("Save");

    await closed();
    expect(screen.getByText("Expense saved")).toBeTruthy();
  });

  it("drops a place archived elsewhere and says why", async () => {
    const { sent } = await add({
      "GET /places": [page([{ id: "p", name: "Padaria Central", archivedAt: null }]), page([])],
      "GET /places/p": answer({
        id: "p",
        name: "Padaria Central",
        archivedAt: "2026-03-10T12:30:05.007Z",
      }),
      "POST /expenses": refusal(invalid, "place_archived"),
    });
    await fill();

    press("Save");

    expect((await screen.findByRole("alert")).textContent).toBe("This place is archived.");
    await waitFor(() => expect(picker("Place").value).toBe(""));
    expect(sent("GET /places")).toHaveLength(2);
  });
});

describe("a save in flight", () => {
  it("keeps each tag's remove button, disabled until the save ends", async () => {
    const held = Promise.withResolvers<void>();
    const refused = { ...refusal(unavailable, "unavailable"), after: held.promise };
    await add({ "POST /expenses": refused });
    await fill();
    await choose("Tags", "merc");
    const remove = () =>
      screen.getByRole<HTMLButtonElement>("button", { name: "Remove tag mercado" });

    press("Save");

    await waitFor(() => expect(remove().disabled).toBe(true));
    held.resolve();
    await waitFor(() => expect(remove().disabled).toBe(false));
    fireEvent.click(remove());
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: "Remove tag mercado" })).toBeNull(),
    );
  });
});

describe("lists that cannot load", () => {
  it("holds saving until trying again works", async () => {
    await add({ "GET /tags": [refusal(notFound, "not_found"), page([])] });
    expect((await screen.findByRole("alert")).textContent).toBe(
      "Could not load the form. Check your connection.",
    );
    expect(screen.getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(true);

    press("Try again");

    await ready();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

describe("in Portuguese", () => {
  it("speaks the person's language", async () => {
    const session = { user: { ...user, locale: "pt-BR" }, csrfToken: "x" };
    open("/entries", { ...books(), "GET /sessions/current": answer(session) });
    const [button] = await screen.findAllByRole("button", { name: "Adicionar" });
    button?.click();

    expect(await screen.findByRole("dialog", { name: "Novo lançamento" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Salvar e adicionar outro" })).toBeTruthy();
  });
});
