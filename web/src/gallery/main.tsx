import { render } from "preact";
import { LocaleProvider } from "../i18n/provider.tsx";
import { browserStore } from "../preferences/store.ts";
import { ThemeProvider } from "../theme/provider.tsx";
import { Gallery } from "./gallery.tsx";
import "../styles/app.css";

const preferences = browserStore(() => globalThis.localStorage);
const root = document.querySelector("#gallery");
if (root === null) {
  throw new Error("gallery.html has no #gallery element");
}
render(
  <ThemeProvider store={preferences}>
    <LocaleProvider store={preferences}>
      <Gallery />
    </LocaleProvider>
  </ThemeProvider>,
  root,
);
