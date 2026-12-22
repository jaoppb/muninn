import { type RenderResult, render } from "@testing-library/preact";
import axe from "axe-core";
import type { ComponentChildren, VNode } from "preact";
import { LocaleProvider } from "../../src/i18n/provider.tsx";
import { browserStore } from "../../src/preferences/store.ts";
import { ThemeProvider } from "../../src/theme/provider.tsx";

const store = browserStore(() => globalThis.localStorage);

function Providers({ children }: { children: ComponentChildren }): VNode {
  return (
    <ThemeProvider store={store}>
      <LocaleProvider store={store}>{children}</LocaleProvider>
    </ThemeProvider>
  );
}

// The component inside the app's providers, in English unless a language was saved.
function show(node: VNode): RenderResult {
  return render(node, { wrapper: Providers });
}

// jsdom lays nothing out, so colour contrast is checked from the tokens (contrast.test.ts), and
// both navigations exist at once although CSS shows one per width (`landmark-unique`).
async function violations(container: Element): Promise<string[]> {
  const results = await axe.run(container, {
    rules: {
      "color-contrast": { enabled: false },
      region: { enabled: false },
      "landmark-unique": { enabled: false },
    },
  });
  return results.violations.map(({ id, nodes }) => `${id}: ${nodes[0]?.html ?? ""}`);
}

export { show, store, violations };
