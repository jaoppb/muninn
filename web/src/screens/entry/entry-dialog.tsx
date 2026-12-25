// The "Add entry" and "Amend entry" frames: one dialog for both kinds, a sheet below 768px.
import type { ComponentChildren, VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";
import { OpenDialog } from "../accounts/open-dialog.tsx";
import { CreateItemDialog } from "../items/create-item-dialog.tsx";
import { type Done, useNotify } from "../use-toasts.ts";
import { type Kind, payers } from "./draft.ts";
import { EntryFields, KindToggle } from "./entry-fields.tsx";
import type { Amending } from "./use-amend.ts";
import { type EntryForm, useEntryForm } from "./use-entry-form.ts";

const saved: Record<Kind, Done> = {
  expense: "entry.expense_saved",
  income: "entry.income_saved",
  transfer: "entry.transfer_saved",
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
        <Button onClick={lists.load}>{t("common.retry")}</Button>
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

// Why there is nothing to fill in: no account, or no two a transfer can join.
function NoAccount({ pair, onOpen }: { pair: boolean; onOpen: () => void }): VNode {
  const { t } = useI18n();
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    // Reached from the kind toggle, the focus stays on it.
    const { activeElement } = document;
    if (!(activeElement instanceof HTMLInputElement && activeElement.type === "radio")) {
      panel.current?.querySelector("button")?.focus();
    }
  }, []);
  return (
    <div ref={panel}>
      <StatePanel
        kind="empty"
        plain={true}
        title={t(pair ? "entry.no_pair_title" : "entry.no_account_title")}
        body={t(pair ? "entry.no_pair_body" : "entry.no_account_body")}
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
  // The kind a new entry starts on.
  readonly start?: Kind;
}

interface BodyProps extends Props {
  readonly onOpenAccount: (kind: Kind) => void;
}

function useForm({ onClose, onChanged, amend, start }: Props): EntryForm {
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
    { amend, start },
  );
  useNextEntry(state, count);
  return state;
}

// The accounts a new entry of the shown kind lacks.
function lacking({ lists, draft, amending }: EntryForm): "account" | "pair" | undefined {
  const { status, accounts } = lists.lists;
  if (amending !== undefined || status !== "ready") {
    return;
  }
  if (accounts.length === 0) {
    return "account";
  }
  return payers(draft.draft.kind, accounts).length === 0 ? "pair" : undefined;
}

function Form({ state, onClose }: { state: EntryForm; onClose: () => void }): VNode {
  const { form, amending } = state;
  return (
    <form ref={form.ref} noValidate={true} class="flex flex-col gap-3" onSubmit={form.onSubmit}>
      <Trouble state={state} />
      <EntryFields state={state} />
      {amending === undefined ? (
        <Actions state={state} onClose={onClose} />
      ) : (
        <AmendActions state={state} onClose={onClose} />
      )}
    </form>
  );
}

function titleOf(amend: Amending | undefined) {
  if (amend === undefined) {
    return "entry.title";
  }
  return amend.entry.type === "transfer" ? "transfers.amend_title" : "entries.amend_title";
}

// Over the form, outside it: its own form must not be nested.
function Creating({ state }: { state: EntryForm }): VNode | null {
  const { dialog, close, created } = state.creating;
  return dialog === undefined ? null : (
    <CreateItemDialog
      {...dialog}
      onClose={close}
      onCreated={(item, failure): void => created(dialog.catalog, item, failure)}
    />
  );
}

function EntryBody(props: BodyProps): VNode {
  const { onClose, toasts, onOpenAccount, amend } = props;
  const { t } = useI18n();
  const state = useForm(props);
  const lack = lacking(state);
  return (
    <>
      <Dialog title={t(titleOf(amend))} onClose={onClose}>
        <div class="flex flex-col gap-3">
          {amend === undefined && lack !== "account" ? <KindToggle state={state} /> : null}
          {lack === undefined ? (
            <Form state={state} onClose={onClose} />
          ) : (
            <NoAccount
              pair={lack === "pair"}
              onOpen={() => onOpenAccount(state.draft.draft.kind)}
            />
          )}
        </div>
        {toasts}
      </Dialog>
      <Creating state={state} />
    </>
  );
}

// With no account to use, opening one comes first; then the form returns on the same kind.
function EntryDialog(props: Props): VNode {
  const [opening, setOpening] = useState(false);
  const [start, setStart] = useState(props.start);
  const opened = (): void => {
    props.onChanged();
    setOpening(false);
  };
  const openAccount = (kind: Kind): void => {
    setStart(kind);
    setOpening(true);
  };
  return opening ? (
    <OpenDialog onClose={() => setOpening(false)} onOpened={opened} onAlreadyOpen={opened} />
  ) : (
    <EntryBody {...props} {...(start === undefined ? {} : { start })} onOpenAccount={openAccount} />
  );
}

export { EntryDialog };
