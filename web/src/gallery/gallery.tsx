// Every component in every variant, for checking against the Figma component page.
import type { ComponentChildren, VNode } from "preact";
import { Actions, Feedback } from "./basics.tsx";
import { Data, Managed, Navigation } from "./data.tsx";
import { Forms } from "./forms.tsx";
import { Icons } from "./icons.tsx";

function Section({ title, children }: { title: string; children: ComponentChildren }): VNode {
  return (
    <section class="flex flex-col gap-4">
      <h2 class="text-title">{title}</h2>
      {children}
    </section>
  );
}

function Gallery(): VNode {
  return (
    <main class="mx-auto flex max-w-300 flex-col gap-12 p-4">
      <h1 class="text-display">Muninn components</h1>
      <Section title="Navigation">
        <Navigation />
      </Section>
      <Section title="Actions">
        <Actions />
      </Section>
      <Section title="Forms">
        <Forms />
      </Section>
      <Section title="Item icons">
        <Icons />
      </Section>
      <Section title="Data">
        <Data />
      </Section>
      <Section title="Managed items">
        <Managed />
      </Section>
      <Section title="Feedback">
        <Feedback />
      </Section>
    </main>
  );
}

export { Gallery };
