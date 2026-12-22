import { fireEvent, screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import {
  answer,
  open,
  type Routes,
  refusal,
  session,
  signedOut,
  status,
  user,
} from "./support.tsx";

const unprocessable = 422;
const menuButton = /User menu|ana@example/u;
const uuidV7 = /^[\da-f]{8}-[\da-f]{4}-7[\da-f]{3}-[89ab][\da-f]{3}-[\da-f]{12}$/u;

beforeEach(() => {
  localStorage.clear();
});

function fill(label: string, value: string): void {
  fireEvent.input(screen.getByLabelText(label), { target: { value } });
}

async function submit(password = "correct horse battery"): Promise<void> {
  await screen.findByLabelText("Email");
  fill("Email", "ana@example.com");
  fill("Password", password);
  fireEvent.click(screen.getByRole("button", { name: "Create account" }));
}

const accepted = (registration: "setup" | "open"): Routes => ({
  ...signedOut(registration),
  "POST /users": answer(user, status.created),
  "POST /sessions": answer(session, status.created),
});

describe("setting up a new server", () => {
  it("sends the setup token and signs the first person in", async () => {
    const { container, sent } = open("/sign-up", accepted("setup"));
    await screen.findByRole("heading", { name: "Set up this server" });
    expect(await violations(container)).toEqual([]);

    fill("Setup token", " the-token ");
    await submit();

    await screen.findByRole("heading", { name: "Month" });
    const body = await sent("POST /users")[0]?.json();
    expect(body).toMatchObject({ setupToken: "the-token", locale: "en" });
    expect(body.id).toMatch(uuidV7);
    expect(sent("POST /sessions")).toHaveLength(1);
  });

  it("does not ask for setup again after the first person signs out", async () => {
    const routes = accepted("setup");
    routes["POST /sessions/current/sign-out"] = answer(session);
    open("/sign-up", routes);
    await screen.findByLabelText("Setup token");
    fill("Setup token", "the-token");
    await submit();
    await screen.findByRole("heading", { name: "Month" });

    const [menu] = screen.getAllByRole("button", { name: menuButton });
    fireEvent.click(menu as HTMLElement);
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Sign out" }));

    expect(await screen.findByRole("heading", { name: "Sign in to Muninn" })).toBeTruthy();
  });

  it("marks a wrong token on its field", async () => {
    const routes = signedOut("setup");
    routes["POST /users"] = refusal(status.forbidden, "invalid_setup_token");
    open("/sign-up", routes);

    await screen.findByLabelText("Setup token");
    fill("Setup token", "wrong");
    await submit();

    expect(
      await screen.findByText("This token is not valid. Check the server output."),
    ).toBeTruthy();
    expect(screen.getByLabelText("Setup token").getAttribute("aria-invalid")).toBe("true");
  });
});

describe("signing up", () => {
  it("asks for no token when registration is open", async () => {
    const { sent } = open("/sign-up", accepted("open"));

    await submit();

    await screen.findByRole("heading", { name: "Month" });
    expect(screen.queryByLabelText("Setup token")).toBeNull();
    expect(await sent("POST /users")[0]?.json()).not.toHaveProperty("setupToken");
  });

  it("refuses a short password without sending it", async () => {
    const { sent } = open("/sign-up", accepted("open"));

    await submit("short");

    expect(await screen.findByText("Use at least 12 characters.")).toBeTruthy();
    expect(sent("POST /users")).toEqual([]);
  });

  it.each([
    [status.conflict, "email_taken", "Email", "This email is already taken."],
    [unprocessable, "password_is_email", "Password", "The password cannot be your email."],
  ])("puts a %s %s on its field", async (code, error, label, message) => {
    open("/sign-up", { ...signedOut(), "POST /users": refusal(code, error) });

    await submit();

    expect(await screen.findByText(message)).toBeTruthy();
    expect(screen.getByLabelText(label).getAttribute("aria-invalid")).toBe("true");
  });

  it("shows why signing in failed after the account was made", async () => {
    const routes = accepted("setup");
    routes["POST /sessions"] = refusal(status.unauthorized, "invalid_credentials");
    routes["GET /registration"] = [answer({ status: "setup" }), answer({ status: "closed" })];
    open("/sign-up", routes);

    await screen.findByLabelText("Setup token");
    fill("Setup token", "token");
    await submit();

    await screen.findByRole("heading", { name: "Sign in to Muninn" });
    expect(screen.getByRole("alert").textContent).toBe("Email or password is incorrect.");
  });
});

describe("registration closed", () => {
  it("shows the closed screen, with a way back to sign-in", async () => {
    const { container } = open("/sign-up", signedOut("closed"));

    await screen.findByRole("heading", { name: "Registration closed" });
    expect(await violations(container)).toEqual([]);
    fireEvent.click(screen.getByRole("button", { name: "Back to sign in" }));

    expect(await screen.findByRole("heading", { name: "Sign in to Muninn" })).toBeTruthy();
  });

  it("shows the closed screen when registration closed while typing", async () => {
    const routes = signedOut();
    routes["GET /registration"] = [answer({ status: "open" }), answer({ status: "closed" })];
    routes["POST /users"] = refusal(status.forbidden, "registration_closed");
    open("/sign-up", routes);

    await submit();

    expect(await screen.findByRole("heading", { name: "Registration closed" })).toBeTruthy();
  });
});
