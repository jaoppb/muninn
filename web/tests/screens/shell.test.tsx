import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { answer, open, refusal, session, signedIn, signedOut, status, user } from "./support.tsx";

const serverError = 500;
const signOutKey = "POST /sessions/current/sign-out";
const menuButton = /User menu|ana@example/u;

beforeEach(() => {
  localStorage.clear();
});

async function signOut(): Promise<void> {
  const [menu] = await screen.findAllByRole("button", { name: menuButton });
  fireEvent.click(menu as HTMLElement);
  fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Sign out" }));
}

describe("the signed-in shell", () => {
  it("links the sections, with no accessibility violations", async () => {
    const { container } = open("/accounts", signedIn());

    await screen.findByRole("heading", { name: "Accounts" });

    const current = screen.getAllByRole("link", { current: "page" });
    expect(current.map((link) => link.getAttribute("href"))).toEqual(["/accounts", "/accounts"]);
    expect(await violations(container)).toEqual([]);
  });

  it("speaks the signed-in person's language", async () => {
    const portuguese = answer({ ...session, user: { ...user, locale: "pt-BR" } });
    open("/", { "GET /sessions/current": portuguese });

    expect(await screen.findByRole("heading", { name: "Mês" })).toBeTruthy();
  });

  it("sends a signed-in person away from sign-in", async () => {
    open("/sign-in", signedIn());

    await screen.findByRole("heading", { name: "Month" });
    expect(location.pathname).toBe("/");
  });
});

describe("signing out", () => {
  it("returns to sign-in, says so and forgets where the person was", async () => {
    const routes = { ...signedIn(), [signOutKey]: answer(session) };
    const { sent } = open("/entries", {
      ...routes,
      "POST /sessions": answer(session, status.created),
    });

    await signOut();

    // The page left behind has a status of its own while it loads.
    const said = await screen.findByText("You signed out.");
    expect(said.closest("[role=status]")).toBeTruthy();
    expect(sent(signOutKey)[0]?.headers.get("X-CSRF-Token")).toBe(session.csrfToken);
    fireEvent.input(screen.getByLabelText("Email"), { target: { value: user.email } });
    fireEvent.input(screen.getByLabelText("Password"), { target: { value: "password" } });
    fireEvent.click(screen.getByRole("button", { name: "Sign in" }));
    await screen.findByRole("heading", { name: "Month" });
  });

  it("says so when the server could not do it", async () => {
    open("/", { ...signedIn(), [signOutKey]: refusal(serverError, "internal_error") });

    await signOut();

    const failure = await screen.findByText("Could not sign out. Try again.");
    expect(failure.closest('[role="alert"]')).toBeTruthy();
  });

  it("takes the new token and repeats when another tab signed in again", async () => {
    const renewed = answer({ ...session, csrfToken: "renewed" });
    const { sent } = open("/", {
      "GET /sessions/current": [answer(session), renewed],
      [signOutKey]: [refusal(status.forbidden, "invalid_csrf_token"), answer(session)],
    });

    await signOut();

    await screen.findByText("You signed out.");
    expect(sent(signOutKey)[1]?.headers.get("X-CSRF-Token")).toBe("renewed");
  });
});

describe("a session that ended", () => {
  it("is noticed when moving between pages and leads back after signing in", async () => {
    const routes = {
      ...signedOut(),
      "GET /sessions/current": [answer(session), refusal(status.unauthorized, "unauthenticated")],
      "POST /sessions": answer(session, status.created),
    };
    open("/", routes);
    await screen.findByRole("heading", { name: "Month" });

    const [entries] = screen.getAllByRole("link", { name: "Entries" });
    fireEvent.click(entries as HTMLElement);

    await screen.findByText("Your session ended. Sign in again.");
    await waitFor(() => expect(location.pathname).toBe("/sign-in"));
    fireEvent.input(screen.getByLabelText("Email"), { target: { value: user.email } });
    fireEvent.input(screen.getByLabelText("Password"), { target: { value: "password" } });
    fireEvent.click(screen.getByRole("button", { name: "Sign in" }));
    await screen.findByRole("heading", { name: "Entries" });
  });
});
