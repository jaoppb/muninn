import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { banks, fill, form, submit } from "./accounts-open-support.tsx";
import {
  account,
  bank,
  bankField,
  banksKey,
  createBankKey,
  dialog,
  openKey,
  page,
  pickBank,
  press,
  type,
} from "./accounts-support.tsx";
import { answer, refusal, status } from "./support.tsx";

const serverError = 500;
const invalid = 422;
const uuidSeven = /^[\da-f]{8}-[\da-f]{4}-7/u;
const saved = answer(account("n", "Poupança"), status.created);
const made = answer(bank("s1", "Sicoob Centro"), status.created);

beforeEach(() => {
  localStorage.clear();
});

async function askFor(name: string): Promise<HTMLElement> {
  await waitFor(() => expect(bankField().disabled).toBe(false));
  fireEvent.input(bankField(), { target: { value: name } });
  fireEvent.click(screen.getByRole("option", { name: `Create bank “${name}”` }));
  return dialog("New bank");
}

const create = (found: HTMLElement): void => press("Create bank", found);

describe("the banks of a new account", () => {
  it("are the active ones, each with its icon, searched by name", async () => {
    const { sent } = await form();
    await waitFor(() => expect(bankField().disabled).toBe(false));

    fireEvent.input(bankField(), { target: { value: "itau" } });

    const options = screen
      .getAllByRole("option")
      .filter((option) => option.closest("[role=listbox]"));
    expect(options[0]?.textContent).toBe("Itaú");
    expect(options[0]?.querySelector("[data-icon]")?.getAttribute("data-icon")).toBe("brand-itau");
    expect(new URL(sent(banksKey)[0]?.url ?? "").searchParams.get("archived")).toBe("false");
  });

  it("can be read again when they could not be", async () => {
    await form({ [banksKey]: [refusal(serverError, "internal_error"), banks()] });

    await screen.findByText("Something went wrong. Try again.");
    press("Try again");

    await pickBank("Itaú");
    expect(bankField().value).toBe("Itaú");
  });

  it("are read again, with none chosen, when the server no longer takes the one picked", async () => {
    const { sent } = await form({ [openKey]: refusal(invalid, "archived_bank") });

    await fill();
    submit();

    expect(await screen.findByText("This bank is archived.")).toBeTruthy();
    expect(bankField().getAttribute("aria-invalid")).toBe("true");
    await waitFor(() => expect(sent(banksKey)).toHaveLength(2));
    expect(bankField().value).toBe("");
  });
});

describe("a bank the person does not have", () => {
  it("is named and given an icon, then created and chosen", async () => {
    const { sent } = await form({ [createBankKey]: made, [openKey]: saved });
    type("Name", "Poupança");

    const found = await askFor("Sicoob Centro");
    expect(within(found).getByLabelText<HTMLInputElement>("Name").value).toBe("Sicoob Centro");
    expect(await violations(found)).toEqual([]);
    create(found);

    await waitFor(() => expect(screen.queryByRole("dialog", { name: "New bank" })).toBeNull());
    expect(bankField().value).toBe("Sicoob Centro");
    const body = await sent(createBankKey)[0]?.json();
    expect(body).toMatchObject({ name: "Sicoob Centro", look: { icon: null } });
    expect(body.id).toMatch(uuidSeven);
    submit();
    await screen.findByText("Account opened");
    expect(await sent(openKey)[0]?.json()).toMatchObject({ bankId: "s1" });
  });

  it("is suggested the brand of its name", async () => {
    const answered = answer(bank("x1", "XP", "brand-xp"), status.created);
    const { sent } = await form({ [createBankKey]: answered });

    create(await askFor("XP"));

    await waitFor(() => expect(sent(createBankKey)).toHaveLength(1));
    expect(await sent(createBankKey)[0]?.json()).toMatchObject({ look: { icon: "brand-xp" } });
  });
});

describe("a new bank that is not simply saved", () => {
  it.each([
    ["name_taken", "This name is already in use."],
    ["invalid_name", "This name is empty or too long."],
  ])("says on its name why the server refused it: %s", async (code, message) => {
    await form({ [createBankKey]: refusal(invalid, code) });

    const found = await askFor("Sicoob Centro");
    create(found);

    expect(await within(found).findByText(message)).toBeTruthy();
    expect(within(found).getByLabelText("Name").getAttribute("aria-invalid")).toBe("true");
  });

  it("is chosen when the first answer was lost and the server already has it", async () => {
    await form({
      [banksKey]: [banks(), page([bank("s1", "Sicoob Centro")])],
      [createBankKey]: refusal(status.conflict, "already_exists"),
    });

    create(await askFor("Sicoob Centro"));

    await waitFor(() => expect(screen.queryByRole("dialog", { name: "New bank" })).toBeNull());
    await waitFor(() => expect(bankField().value).toBe("Sicoob Centro"));
  });

  it("leaves the account as it was when given up", async () => {
    const { sent } = await form();

    press("Cancel", await askFor("Sicoob Centro"));

    expect(screen.getByRole("dialog", { name: "Open account" })).toBeTruthy();
    expect(bankField().value).toBe("");
    expect(sent(createBankKey)).toEqual([]);
  });
});
