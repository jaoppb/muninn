import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { answer, open, refusal, session, signedOut, status } from "./support.tsx";

const tooMany = 429;
const serverError = 500;

beforeEach(() => {
  localStorage.clear();
});

function fill(label: string, value: string): void {
  fireEvent.input(screen.getByLabelText(label), { target: { value } });
}

async function submit(email = "ana@example.com", password = "correct horse"): Promise<void> {
  await screen.findByRole("heading", { name: "Sign in to Muninn" });
  fill("Email", email);
  fill("Password", password);
  fireEvent.click(screen.getByRole("button", { name: "Sign in" }));
}

describe("arriving without a session", () => {
  it("shows sign-in at its own address, with no accessibility violations", async () => {
    const { container } = open("/", signedOut());

    await screen.findByRole("heading", { name: "Sign in to Muninn" });

    expect(location.pathname).toBe("/sign-in");
    expect(screen.queryByRole("alert")).toBeNull();
    expect(await violations(container)).toEqual([]);
  });

  it("is sent to set up a server that has no user", async () => {
    open("/sign-in", signedOut("setup"));

    await screen.findByRole("heading", { name: "Set up this server" });

    expect(location.pathname).toBe("/sign-up");
  });

  it("is offered to try again when the server does not answer", async () => {
    const routes = signedOut();
    routes["GET /sessions/current"] = [
      { status: serverError, body: { code: "internal_error", params: {} } },
      refusal(status.unauthorized, "unauthenticated"),
    ];
    open("/", routes);

    fireEvent.click(await screen.findByRole("button", { name: "Try again" }));

    expect(await screen.findByRole("heading", { name: "Sign in to Muninn" })).toBeTruthy();
  });

  it("changes language from the switch under the card", async () => {
    open("/sign-in", signedOut());

    fireEvent.click(await screen.findByRole("button", { name: "Português" }));

    expect(await screen.findByRole("heading", { name: "Entre no Muninn" })).toBeTruthy();
  });
});

describe("signing in", () => {
  it("asks for both fields before sending anything", async () => {
    const { container, sent } = open("/sign-in", signedOut());

    await submit(" ", "");

    expect(await screen.findByText("Enter your email.")).toBeTruthy();
    expect(screen.getByText("Enter your password.")).toBeTruthy();
    expect(sent("POST /sessions")).toEqual([]);
    await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText("Email")));
    expect(await violations(container)).toEqual([]);
  });

  it.each([
    [refusal(status.unauthorized, "invalid_credentials"), "Email or password is incorrect."],
    [
      refusal(tooMany, "too_many_requests", { "Retry-After": "30" }),
      "Too many attempts. Try again in 30 seconds.",
    ],
    [refusal(serverError, "internal_error"), "Something went wrong. Try again."],
    ["unreachable" as const, "Something went wrong. Try again."],
  ])("says why it was refused", async (reply, message) => {
    open("/sign-in", { ...signedOut(), "POST /sessions": reply });

    await submit();

    expect((await screen.findByRole("alert")).textContent).toBe(message);
    expect(screen.queryByText("Your session ended. Sign in again.")).toBeNull();
  });

  it("opens the month view and keeps the CSRF token out of storage", async () => {
    open("/sign-in", { ...signedOut(), "POST /sessions": answer(session, status.created) });

    await submit();

    await screen.findByRole("heading", { name: "Month" });
    expect(location.pathname).toBe("/");
    expect(JSON.stringify(localStorage)).not.toContain(session.csrfToken);
  });

  it("returns to the page that was asked for", async () => {
    open("/entries", { ...signedOut(), "POST /sessions": answer(session, status.created) });

    await submit();

    await screen.findByRole("heading", { name: "Entries" });
    expect(location.pathname).toBe("/entries");
  });
});
