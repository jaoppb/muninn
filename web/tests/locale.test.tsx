import { fireEvent, render, screen } from "@testing-library/preact";
import type { VNode } from "preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useI18n } from "../src/i18n/context.ts";
import { LocaleProvider } from "../src/i18n/provider.tsx";
import { browserStore } from "../src/preferences/store.ts";

const store = browserStore(() => globalThis.localStorage);

function Screen(): VNode {
  const { t, setLocale } = useI18n();
  return (
    <>
      <p>{t("error.unauthenticated")}</p>
      <button type="button" onClick={() => setLocale("pt-BR")}>
        switch
      </button>
    </>
  );
}

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

describe("the language", () => {
  it("switches every text without a reload and is saved", async () => {
    render(
      <LocaleProvider store={store}>
        <Screen />
      </LocaleProvider>,
    );
    expect(screen.getByText("Sign in to continue.")).toBeTruthy();

    fireEvent.click(screen.getByRole("button"));

    expect(await screen.findByText("Entre para continuar.")).toBeTruthy();
    expect(document.documentElement.lang).toBe("pt-BR");
    expect(store.load()).toEqual({ locale: "pt-BR", owned: [] });
  });

  it("is the browser's until one is kept on this device", () => {
    vi.spyOn(navigator, "language", "get").mockReturnValue("pt-PT");

    render(
      <LocaleProvider store={store}>
        <Screen />
      </LocaleProvider>,
    );

    expect(screen.getByText("Entre para continuar.")).toBeTruthy();
  });

  it("is the one kept on this device over the browser's", () => {
    store.save({ locale: "pt-BR" });

    render(
      <LocaleProvider store={store}>
        <Screen />
      </LocaleProvider>,
    );

    expect(screen.getByText("Entre para continuar.")).toBeTruthy();
  });
});

describe("the preferences store", () => {
  it.each(["not json", "null", '{"locale":"fr"}'])("ignores the stored text %j", (text) => {
    globalThis.localStorage.setItem("muninn.preferences", text);

    expect(store.load()).toEqual({});
  });

  it("keeps the choice for the page when the browser refuses storage", () => {
    const report = vi.spyOn(console, "error").mockImplementation(() => undefined);
    const refused = browserStore(() => {
      throw new Error("blocked");
    });

    refused.save({ locale: "en" });

    expect(refused.load()).toEqual({ locale: "en" });
    expect(report).toHaveBeenCalled();
  });
});
