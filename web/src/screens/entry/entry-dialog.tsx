// The "Add entry" and "Amend entry" frames: one dialog for both kinds, a sheet below 768px.
import type { ComponentChildren, VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";
import { OpenDialog } from "../accounts/open-dialog.tsx";
import { type Done, useNotify } from "../use-toasts.ts";
import type { Kind } from "./draft.ts";
import { EntryFields, KindToggle } from "./entry-fields.tsx";
import type { Amending } from "./use-amend.ts";
import { type EntryForm, useEntryForm } from "./use-entry-form.ts";

const saved: Record<Kind, Done> = {
  expense: "entry.expense_saved",
  income: "entry.income_saved",
};

// The "Amend entry" frames keep Cancel beside Save at every width.
function AmendActions({ state, onClose }: { state: EntryForm; onClose: () => void }): VNode {
  const { t } = useI18n();
  const { form, lists } = state;
  return (
    <DialogActions>
      <Button variant="secondary" onClick={onClose}>
        {t("common.cancel")}
      </Button>
      <Button type="submit" disabled={lists.lists.status !== "ready"} loading={form.busy}>
        {t(form.busy ? "common.saving" : "common.save")}
      </Button>
    </DialogActions>
  );
}

// Save comes first on a narrow sheet, which has no Cancel: the close button is enough there.
function Actions({ state, onClose }: { state: EntryForm; onClose: () => void }): VNode {
  const { t } = useI18n();
  const { form, lists, another, press } = state;
  const unready = lists.lists.status !== "ready";
  const addAnother = (): void => {
    press(true);
    form.ref.current?.requestSubmit();
  };
  return (
    <div class="flex flex-col-reverse gap-2 md:flex-row md:justify-end">
      <div class="hidden md:block">
        <Button variant="ghost" onClick={onClose}>
          {t("common.cancel")}
        </Button>
      </div>
      <Button
        variant="secondary"
        disabled={unready || (form.busy && !another)}
        loading={form.busy && another}
        onClick={addAnother}
      >
        {t(form.busy && another ? "common.saving" : "entry.save_add")}
      </Button>
      <Button
        type="submit"
        disabled={unready || (form.busy && another)}
        loading={form.busy && !another}
        onClick={(): void => press(false)}
      >
        {t(form.busy && !another ? "common.saving" : "common.save")}
      </Button>
    </div>
  );
}

function Trouble({ state }: { state: EntryForm }): VNode | null {
  const { t } = useI18n();
  const { lists, problems } = state;
  if (lists.lists.status === "failed") {
    return (
      <>
        <Alert kind="error" message={t("entry.load_failed")} />
        <Button variant="secondary" onClick={lists.load}>
          {t("common.retry")}
        </Button>
      </>
    );
  }
  return problems.alert === undefined ? null : <Alert kind="error" message={problems.alert} />;
}

// Ready for the next entry once the fields are enabled again.
function useNextEntry(state: EntryForm, count: number): void {
  const { ref, busy } = state.form;
  useEffect(() => {
    if (count > 0 && !busy) {
      ref.current?.querySelector<HTMLElement>("[data-initial-focus]")?.focus();
    }
  }, [count, busy, ref]);
}

function NoAccount({ onOpen }: { onOpen: () => void }): VNode {
  const { t } = useI18n();
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    panel.current?.querySelector("button")?.focus();
  }, []);
  return (
    <div ref={panel}>
      <StatePanel
        kind="empty"
        plain={true}
        title={t("entry.no_account_title")}
        body={t("entry.no_account_body")}
        action={{ label: t("account.open"), onSelect: onOpen }}
      />
    </div>
  );
}

interface Props {
  readonly onClose: () => void;
  // Balances may have moved.
  readonly onChanged: () => void;
  readonly toasts?: ComponentChildren;
  // The entry to amend; a new one is added without it.
  readonly amend?: Amending;
}

function EntryBody(props: Props & { onOpenAccount: () => void }): VNode {
  const { onClose, onChanged, toasts, onOpenAccount, amend } = props;
  const { t } = useI18n();
  const notify = useNotify();
  const [count, setCount] = useState(0);
  const state = useEntryForm(
    {
      onSaved: (kind, another): void => {
        notify(saved[kind]);
        onChanged();
        if (another) {
          setCount((before) => before + 1);
        } else {
          onClose();
        }
      },
    },
    amend,
  );
  useNextEntry(state, count);
  const { lists, form } = state;
  const none =
    amend === undefined && lists.lists.status === "ready" && lists.lists.accounts.length === 0;
  return (
    <Dialog
      title={t(amend === undefined ? "entry.title" : "entries.amend_title")}
      onClose={onClose}
    >
      {none ? (
        <NoAccount onOpen={onOpenAccount} />
      ) : (
        <form ref={form.ref} noValidate={true} class="flex flex-col gap-3" onSubmit={form.onSubmit}>
          {amend === undefined ? <KindToggle state={state} /> : null}
          <Trouble state={state} />
          <EntryFields state={state} />
          {amend === undefined ? (
            <Actions state={state} onClose={onClose} />
          ) : (
            <AmendActions state={state} onClose={onClose} />
          )}
        </form>
      )}
      {toasts}
    </Dialog>
  );
}

// With no account yet, opening one comes first; then the form returns.
function EntryDialog(props: Props): VNode {
  const [opening, setOpening] = useState(false);
  const opened = (): void => {
    props.onChanged();
    setOpening(false);
  };
  return opening ? (
    <OpenDialog onClose={() => setOpening(false)} onOpened={opened} onAlreadyOpen={opened} />
  ) : (
    <EntryBody {...props} onOpenAccount={() => setOpening(true)} />
  );
}

export { EntryDialog };
