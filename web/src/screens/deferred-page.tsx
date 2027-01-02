// The page of a section, fetched on first use: its own skeleton until it arrives.
import type { VNode } from "preact";
import { StatePanel } from "../components/organisms/state-panel.tsx";
import type { Section } from "../components/shared/navigation.ts";
import { useI18n } from "../i18n/context.ts";
import type { Chunk } from "../modules/chunk.ts";
import { Deferred } from "./deferred.tsx";
import { PageSkeleton } from "./loading/page-skeleton.tsx";
import { useModules } from "./modules.ts";

function PageFailed({ section, onRetry }: { section: Section; onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <div class="flex min-h-full items-center justify-center p-4">
      <h1 class="sr-only">{t(`nav.${section}`)}</h1>
      <div class="w-full max-w-100">
        <StatePanel
          kind="error"
          title={t("load.page_title")}
          body={t("load.body")}
          action={{ onSelect: onRetry }}
        />
      </div>
    </div>
  );
}

interface Props {
  section: Section;
  // Moves when something was recorded from the dialog.
  revision: number;
  // Moves when the dialog closes, having perhaps created a collection item.
  closed: number;
  onAdd: () => void;
}

function DeferredPage({ section, revision, closed, onAdd }: Props): VNode {
  const { chunks } = useModules();
  const shown = <Value,>(chunk: Chunk<Value>, page: (value: Value) => VNode): VNode => (
    <Deferred
      key={section}
      chunk={chunk}
      pending={<PageSkeleton section={section} />}
      failed={(retry): VNode => <PageFailed section={section} onRetry={retry} />}
    >
      {page}
    </Deferred>
  );
  switch (section) {
    case "month":
      return shown(chunks.month, (Page) => <Page revision={revision} onAdd={onAdd} />);
    case "entries":
      return shown(chunks.entries, (Page) => <Page revision={revision} onAdd={onAdd} />);
    case "accounts":
      return shown(chunks.accounts, (Page) => <Page revision={revision} />);
    case "cards":
      return shown(chunks.cards, (Page) => <Page revision={revision} />);
    case "organize":
      return shown(chunks.organize, (Page) => <Page revision={revision + closed} />);
    default:
      return shown(chunks.settings, (Page) => <Page />);
  }
}

export { DeferredPage };
