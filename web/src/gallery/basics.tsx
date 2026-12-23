import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { Button } from "../components/atoms/button.tsx";
import { Checkbox } from "../components/atoms/checkbox.tsx";
import { IconButton } from "../components/atoms/icon-button.tsx";
import { LogoLockup } from "../components/atoms/logo.tsx";
import { PlaceMark } from "../components/atoms/place-mark.tsx";
import { LoadingRegion, SkeletonCard, SkeletonRow } from "../components/atoms/skeleton.tsx";
import { TagChip } from "../components/atoms/tag-chip.tsx";
import { Alert } from "../components/molecules/alert.tsx";
import { Toast, ToastRegion } from "../components/molecules/toast.tsx";
import { Dialog, DialogActions } from "../components/organisms/dialog.tsx";
import { StatePanel } from "../components/organisms/state-panel.tsx";

const marks = [
  "Padaria",
  "Nubank",
  "Itaú",
  "Inter",
  "Banco do Brasil",
  "Bradesco",
  "Flash",
  "Netflix",
  "Spotify",
  "iCloud",
];
const variants = ["primary", "secondary", "ghost", "danger"] as const;
const nothing = (): undefined => undefined;

function Actions(): VNode {
  const [checked, setChecked] = useState(false);
  const [selected, setSelected] = useState(false);
  return (
    <>
      {variants.map((variant) => (
        <div key={variant} class="flex flex-wrap gap-4">
          <Button variant={variant}>Button</Button>
          <Button variant={variant} disabled={true}>
            Button
          </Button>
          <Button variant={variant} loading={true}>
            Button
          </Button>
        </div>
      ))}
      <div class="flex flex-wrap items-center gap-4">
        <LogoLockup />
        {marks.map((name) => (
          <PlaceMark key={name} name={name} />
        ))}
      </div>
      <div class="flex flex-wrap items-center gap-4">
        <IconButton icon="more" label="More" />
        <Checkbox label="Show voided" checked={checked} onChange={setChecked} />
        <TagChip name="mercado" />
        <TagChip name="mercado" onRemove={nothing} />
        <TagChip name="mercado" selected={selected} onToggle={() => setSelected(!selected)} />
      </div>
    </>
  );
}

function Overlay(): VNode {
  const [open, setOpen] = useState(false);
  const close = (): void => setOpen(false);
  return (
    <>
      <Button variant="secondary" onClick={() => setOpen(true)}>
        Open dialog
      </Button>
      {open ? (
        <Dialog title="Dialog title" onClose={close}>
          <p class="text-body text-text-secondary">Dialog content</p>
          <DialogActions>
            <Button variant="secondary" onClick={close}>
              Cancel
            </Button>
            <Button onClick={close}>Confirm</Button>
          </DialogActions>
        </Dialog>
      ) : null}
    </>
  );
}

function Toasts(): VNode {
  const [shown, setShown] = useState<"success" | "error">();
  const dismiss = (): void => setShown(undefined);
  return (
    <>
      <Button variant="secondary" onClick={() => setShown("success")}>
        Success toast
      </Button>
      <Button variant="secondary" onClick={() => setShown("error")}>
        Error toast
      </Button>
      <ToastRegion>
        {shown === undefined ? null : (
          <Toast
            key={shown}
            kind={shown}
            message={shown === "error" ? "Could not save. Try again." : "Expense saved"}
            onDismiss={dismiss}
          />
        )}
      </ToastRegion>
    </>
  );
}

function Feedback(): VNode {
  return (
    <>
      <div class="flex flex-wrap gap-4">
        <Overlay />
        <Toasts />
      </div>
      <Alert kind="error" message="Message" />
      <Alert kind="info" message="Message" />
      <div class="grid gap-4 md:grid-cols-2">
        <StatePanel
          kind="empty"
          title="Nothing here yet"
          body="Add your first entry to see it here."
          action={{ label: "Add", onSelect: nothing }}
        />
        <StatePanel
          kind="error"
          title="Something went wrong"
          body="We could not load this. Check your connection."
          action={{ onSelect: nothing }}
        />
      </div>
      <LoadingRegion>
        <SkeletonRow />
        <SkeletonCard />
      </LoadingRegion>
    </>
  );
}

export { Actions, Feedback };
