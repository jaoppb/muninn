import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { violations } from "../components/support.tsx";
import { choose, listed, queryOf } from "./entries-support.tsx";
import { answer, refusal, status, user } from "./support.tsx";
import { inDialog, show, transfer } from "./transfers-support.tsx";

beforeEach(() => {
  localStorage.clear();
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date("2026-12-23T12:00:00Z"));
});

const row = "Conta corrente to Poupança";
const question = /Void this transfer of R\$500\.00\?/u;
const rows = () => screen.findByRole("button", { name: `Actions for ${row}` });
const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const tab = (name: string) => screen.getByRole("radio", { name });

const methodFilter = /^Method:/u;

describe("the transfers tab", () => {
  it("lists from and to with the amount, without accessibility violations", async () => {
    const { container, sent } = show();

    await rows();

    const item = within(screen.getByRole("listitem"));
    expect(item.getByText("Poupança")).toBeTruthy();
    expect(item.getByText("R$500.00")).toBeTruthy();
    expect(queryOf(sent("GET /transfers").at(-1)).get("from")).toBe("2026-12-01");
    expect(sent("GET /entries")).toHaveLength(0);
    expect(await violations(container)).toEqual([]);
  });

  it("keeps the shared filters and drops kind and method when switching", async () => {
    const filtered = ["kind=income", "method=pix", "accountId=a", "search=rent", "state=all"];
    show({}, `/entries?${filtered.join("&")}`);
    await screen.findByText("Padaria Central");

    fireEvent.click(tab("Transfers"));

    await rows();
    const address = new URLSearchParams(location.search);
    expect(address.get("tab")).toBe("transfers");
    expect(address.get("accountId")).toBe("a");
    expect(address.get("search")).toBe("rent");
    expect(address.get("state")).toBe("all");
    expect(address.has("kind")).toBe(false);
    expect(address.has("method")).toBe(false);
    expect(screen.queryByRole("combobox", { name: "Kind" })).toBeNull();
    expect(screen.queryByRole("button", { name: methodFilter })).toBeNull();

    fireEvent.click(tab("Entries"));
    await screen.findByText("Padaria Central");
    expect(new URLSearchParams(location.search).has("tab")).toBe(false);
  });
});

describe("the accounts of a transfer", () => {
  it("each show their icon beside the name", async () => {
    show();
    await rows();

    const drawn = [
      ...screen.getByRole("listitem").querySelectorAll("img[data-icon], svg[data-icon]"),
    ];

    expect(drawn.map((each) => each.getAttribute("data-icon"))).toEqual(["bank", "bank"]);
  });
});

describe("the states of the transfers tab", () => {
  it("says there are none yet and offers to add one", async () => {
    show({ "GET /transfers": listed([]) });

    expect(await screen.findByRole("heading", { name: "No transfers yet" })).toBeTruthy();
    const [, inPanel] = screen.getAllByRole("button", { name: "Add" });
    expect(inPanel).toBeTruthy();
  });

  it("says when the filters leave nothing", async () => {
    show({ "GET /transfers": [listed([]), listed([transfer("1")])] });

    expect(await screen.findByRole("heading", { name: "No transfers match" })).toBeTruthy();
  });

  it("says when the list cannot be read and tries again", async () => {
    show({ "GET /transfers": [refusal(503, "unavailable"), listed([transfer("1")])] });
    await screen.findByRole("heading", { name: "Could not load your transfers" });

    fireEvent.click(screen.getByRole("button", { name: "Try again" }));

    expect(await rows()).toBeTruthy();
  });

  it("opens Add on Transfer", async () => {
    show();
    await rows();

    fireEvent.click(screen.getAllByRole("button", { name: "Add" })[0] as HTMLElement);

    await screen.findByRole("dialog", { name: "Add entry" });
    expect(inDialog().getByRole<HTMLInputElement>("radio", { name: "Transfer" }).checked).toBe(
      true,
    );
  });

  it("speaks Portuguese", async () => {
    const session = { user: { ...user, locale: "pt-BR" }, csrfToken: "x" };
    show({ "GET /sessions/current": answer(session), "GET /transfers": listed([]) });

    expect(
      await screen.findByRole("heading", { name: "Nenhuma transferência ainda" }),
    ).toBeTruthy();
    expect(screen.getByRole("radio", { name: "Transferências" })).toBeTruthy();
  });
});

describe("voiding a transfer", () => {
  it("asks first, sends the version seen and says so", async () => {
    const { sent } = show({ "PUT /transfers/1/voided": answer({}) });
    await choose(row, "Void");

    expect(inDialog().getByText(question)).toBeTruthy();
    fireEvent.click(inDialog().getByRole("button", { name: "Void" }));

    await closed();
    expect(sent("PUT /transfers/1/voided")[0]?.headers.get("If-Match")).toBe('"1"');
    expect(screen.getByText("Transfer voided")).toBeTruthy();
  });

  it("says when it was already voided elsewhere", async () => {
    show({
      "PUT /transfers/1/voided": refusal(status.conflict, "transfer_voided"),
      "GET /transfers/1": answer(transfer("1", { voidedAt: "2026-12-20T12:00:00.000Z" })),
    });
    await choose(row, "Void");

    fireEvent.click(inDialog().getByRole("button", { name: "Void" }));

    expect((await inDialog().findByRole("alert")).textContent).toBe(
      "This transfer is voided and can no longer change.",
    );
  });
});
