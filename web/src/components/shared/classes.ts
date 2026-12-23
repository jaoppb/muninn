// Class lists shared by several components, from the Figma anatomy.
const focusRing =
  "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-graphic";

// The 40px control of fields, selects and pickers. The 2px focus and error lines replace the border
// without moving the content.
const frame =
  "flex min-h-10 w-full items-center gap-2 rounded-md border border-border-control bg-bg-surface px-3 text-body text-text-primary focus-within:outline-2 focus-within:-outline-offset-1 focus-within:outline-accent-graphic has-[[aria-invalid=true]]:outline-2 has-[[aria-invalid=true]]:-outline-offset-1 has-[[aria-invalid=true]]:outline-danger-solid";
// A disabled control takes the subtle fill; the tag picker dims as a whole instead.
const control = `${frame} has-[input:disabled,select:disabled]:bg-bg-subtle`;

// The bare input or select inside a control.
const bare =
  "w-full min-w-0 flex-1 bg-transparent outline-none placeholder:text-text-secondary disabled:text-text-secondary";

const card = "rounded-lg border border-border-default p-4";

// A floating list or menu.
const popup = "motion-enter absolute z-10 rounded-md border bg-bg-surface p-1";

export { bare, card, control, focusRing, frame, popup };
