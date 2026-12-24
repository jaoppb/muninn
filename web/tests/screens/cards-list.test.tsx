import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { page, visit } from "./cards-support.tsx";
import { refusal } from "./support.tsx";

const serverError = 500;
const anaFace = /Nubank da Ana/u;
const spareFace = /Reserva/u;
const archivedRow = /Antigo.*Archived on 12\/22/u;

beforeEach(() => {
  localStorage.clear();
});

const face = (name: RegExp) => screen.findByRole("button", { name });
const heading = (name: string) => screen.findByRole("heading", { name });
const button = (name: string) => screen.queryByRole("button", { name });

describe("the cards page", () => {
  it("shows the first card in front with its terms, with no accessibility violations", async () => {
    const { container } = visit();

    const front = await face(anaFace);

    expect(front.getAttribute("aria-pressed")).toBe("true");
    expect(front.textContent).toContain("4821");
    expect(front.textContent).toContain("Ultravioleta");
    expect(front.textContent).toContain("R$5,000.00");
    expect(front.textContent).toContain("Day 23");
    expect(await violations(container)).toEqual([]);
  });

  it("brings the card pressed to the front", async () => {
    visit();
    const back = await face(spareFace);

    fireEvent.click(back);

    await waitFor(() => expect(back.getAttribute("aria-pressed")).toBe("true"));
    expect(location.search).toBe("?card=c2");
  });

  it("lists archived cards apart, which open without Edit and Archive", async () => {
    visit();
    const archived = await face(archivedRow);
    expect(button("Edit")).toBeTruthy();

    fireEvent.click(archived);

    await waitFor(() => expect(button("Edit")).toBeNull());
    expect(button("Archive")).toBeNull();
  });

  it("invites to add the first card", async () => {
    visit({ "GET /cards": page([]) });

    expect(await heading("No cards yet")).toBeTruthy();
    expect(button("Add card")).toBeTruthy();
  });

  it("offers to try again when the cards cannot be read", async () => {
    visit({ "GET /cards": refusal(serverError, "internal_error") });

    expect(await heading("Could not load your cards")).toBeTruthy();
    expect(button("Try again")).toBeTruthy();
  });

  it("is reached from the navigation", async () => {
    visit({}, "/accounts");

    const [link] = await screen.findAllByRole("link", { name: "Cards" });
    fireEvent.click(link as HTMLElement);

    expect(await heading("Cards")).toBeTruthy();
  });
});
