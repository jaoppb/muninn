import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { answer, open, refusal, session, signedIn, user } from "./support.tsx";
import {
  groceries,
  home,
  listKey,
  names,
  page,
  press,
  tag,
  visit,
  works,
} from "./tags-support.tsx";

const serverError = 500;
const menuButton = /User menu|ana@example/u;

beforeEach(() => {
  localStorage.clear();
});

describe("the tags screen", () => {
  it("lists the active tags from A to Z and the archived ones apart", async () => {
    const { container } = visit({ [listKey]: page([groceries, works, home]) });

    await screen.findByRole("list", { name: "Tags" });

    expect(names("Tags")).toEqual(["Casa", "Mercado"]);
    expect(names("Archived")).toEqual(["Reforma"]);
    expect(await violations(container)).toEqual([]);
  });

  it("reads every page of the list", async () => {
    const { sent } = visit({ [listKey]: [page([groceries], "next"), page([home])] });

    await screen.findByRole("list", { name: "Tags" });

    expect(names("Tags")).toEqual(["Casa", "Mercado"]);
    expect(new URL(sent(listKey)[1]?.url ?? "").searchParams.get("cursor")).toBe("next");
  });

  it("says it is loading", async () => {
    visit({ [listKey]: { ...page([]), after: new Promise<void>(() => undefined) } });

    expect(await screen.findByText("Loading…")).toBeTruthy();
  });
});

describe("the tags screen without a list", () => {
  it("offers to try again when the list cannot be read", async () => {
    visit({ [listKey]: [refusal(serverError, "internal_error"), page([home])] });

    await screen.findByText("Could not load your tags");
    press("Try again");

    expect(await screen.findByRole("list", { name: "Tags" })).toBeTruthy();
  });

  it("offers to create the first tag when there is none", async () => {
    visit({ [listKey]: page([]) });

    await screen.findByText("No tags yet");
    press("New tag");

    expect(screen.getByRole("dialog", { name: "New tag" })).toBeTruthy();
  });

  it("shows only the archived section when every tag is archived", async () => {
    visit({ [listKey]: page([works]) });

    await screen.findByRole("list", { name: "Archived" });

    expect(screen.queryByRole("list", { name: "Tags" })).toBeNull();
    expect(screen.getByRole("button", { name: "New tag" })).toBeTruthy();
  });

  it("speaks the signed-in person's language", async () => {
    const portuguese = answer({ ...session, user: { ...user, locale: "pt-BR" } });
    open("/organize/tags", {
      "GET /sessions/current": portuguese,
      [listKey]: page([tag("a", "Água"), works]),
    });

    expect(await screen.findByRole("heading", { name: "Organizar" })).toBeTruthy();
    expect(await screen.findByRole("list", { name: "Etiquetas" })).toBeTruthy();
    expect(screen.getByRole("list", { name: "Arquivadas" })).toBeTruthy();
  });
});

describe("reaching the organize section", () => {
  it("links it from the sidebar and not from the bottom bar", async () => {
    open("/organize/tags", { ...signedIn(), [listKey]: page([]) });

    await screen.findByText("No tags yet");

    const links = screen.getAllByRole("link", { name: "Organize" });
    expect(links.map((link) => link.getAttribute("href"))).toEqual(["/organize/tags"]);
    expect(links[0]?.getAttribute("aria-current")).toBe("page");
  });

  it("marks the tags tab as the page shown", async () => {
    visit({ [listKey]: page([]) });

    const tabs = await screen.findByRole("navigation", { name: "Organize" });
    const tab = within(tabs).getByRole("link", { name: "Tags" });

    expect(tab.getAttribute("aria-current")).toBe("page");
    expect(tab.getAttribute("href")).toBe("/organize/tags");
  });

  it("is reached from the user menu of the top bar, which then closes", async () => {
    open("/", { ...signedIn(), [listKey]: page([]) });

    // The sidebar's button comes first, the top bar's second.
    const [sidebar, topBar] = await screen.findAllByRole("button", { name: menuButton });
    fireEvent.click(sidebar as HTMLElement);
    const inSidebar = within(screen.getByRole("dialog"));
    expect(inSidebar.queryByRole("link", { name: "Organize" })).toBeNull();
    fireEvent.click(sidebar as HTMLElement);
    fireEvent.click(topBar as HTMLElement);
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("link", { name: "Organize" }));

    await screen.findByText("No tags yet");
    expect(location.pathname).toBe("/organize/tags");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});

describe("a tag created from the Add entry dialog", () => {
  it("is read once the dialog closes, saved or not", async () => {
    const { sent } = visit({ [listKey]: [page([home]), page([home, groceries])] });
    await screen.findByRole("list", { name: "Tags" });

    const [add] = screen.getAllByRole("button", { name: "Add" });
    fireEvent.click(add as HTMLElement);
    const entry = await screen.findByRole("dialog");
    fireEvent.click(within(entry).getByRole("button", { name: "Close" }));

    await waitFor(() => expect(names("Tags")).toEqual(["Casa", "Mercado"]));
    expect(sent(listKey).length).toBeGreaterThan(1);
  });
});
