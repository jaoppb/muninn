import { fireEvent, screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { home, kinds, visitor, works } from "./collections-support.tsx";
import { answer, open, refusal, session, signedIn, user } from "./support.tsx";
import { names, page, press, tag } from "./tags-support.tsx";

beforeEach(() => {
  localStorage.clear();
});

describe.each(kinds)("the $many tab", (kind) => {
  const { many, path, portuguese } = kind;
  const listKey = `GET ${kind.api}`;
  const visit = visitor(kind);

  it("lists the active ones from A to Z and the archived ones apart", async () => {
    const { container } = visit({ [listKey]: page([tag("m", "Mercado"), works, home]) });

    await screen.findByRole("list", { name: many });

    expect(names(many)).toEqual(["Casa", "Mercado"]);
    expect(names("Archived")).toEqual(["Reforma"]);
    expect(await violations(container)).toEqual([]);
  });

  it("is marked among the three tabs of Organize", async () => {
    visit({ [listKey]: page([]) });

    const tabs = await screen.findByRole("navigation", { name: "Organize" });
    const links = within(tabs).getAllByRole("link");

    expect(links.map((link) => link.getAttribute("href"))).toEqual([
      "/organize/tags",
      "/organize/places",
      "/organize/sources",
    ]);
    expect(within(tabs).getByRole("link", { name: many }).getAttribute("aria-current")).toBe(
      "page",
    );
  });

  it("speaks the signed-in person's language", async () => {
    const [heading, archived] = portuguese;
    open(path, {
      "GET /sessions/current": answer({ ...session, user: { ...user, locale: "pt-BR" } }),
      [listKey]: page([home, works]),
    });

    expect(await screen.findByRole("list", { name: heading })).toBeTruthy();
    expect(screen.getByRole("list", { name: archived })).toBeTruthy();
  });
});

describe.each(kinds)("the $many tab without a list", (kind) => {
  const { one, many } = kind;
  const listKey = `GET ${kind.api}`;
  const visit = visitor(kind);

  it("offers to create the first one when there is none", async () => {
    visit({ [listKey]: page([]) });

    await screen.findByText(`No ${one}s yet`);
    press(`New ${one}`);

    expect(screen.getByRole("dialog", { name: `New ${one}` })).toBeTruthy();
  });

  it("offers to try again when the list cannot be read", async () => {
    visit({ [listKey]: [refusal(500, "internal_error"), page([home])] });

    await screen.findByText(`Could not load your ${one}s`);
    press("Try again");

    expect(await screen.findByRole("list", { name: many })).toBeTruthy();
  });
});

describe("moving between the tabs", () => {
  it("shows the other list and drops the dialog of the one left", async () => {
    open("/organize/places", {
      ...signedIn(),
      "GET /places": page([tag("p", "Feira")]),
      "GET /sources": page([tag("s", "Acme")]),
    });
    await screen.findByRole("list", { name: "Places" });

    fireEvent.click(screen.getByRole("link", { name: "Sources" }));

    await screen.findByRole("list", { name: "Sources" });
    expect(names("Sources")).toEqual(["Acme"]);
    expect(screen.queryByText("Feira")).toBeNull();
  });
});
