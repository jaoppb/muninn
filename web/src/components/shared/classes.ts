// Class lists shared by several components, from the Figma anatomy.
const focusRing =
  "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-graphic";

// The 40px control of fields, selects and pickers. The 2px focus and error lines replace the border
// without moving the content.
const frame =
  "flex min-h-10 w-full items-center gap-2 rounded-md border border-border-control bg-bg-surface px-3 text-body text-text-primary focus-within:outline-2 focus-within:-outline-offset-1 focus-within:outline-accent-graphic has-[[aria-invalid=true]]:outline-2 has-[[aria-invalid=true]]:-outline-offset-1 has-[[aria-invalid=true]]:outline-danger-solid";
// A disabled control takes the subtle fill; the tag picker dims as a whole instead.
const control = `${frame} has-[input:disabled]:bg-bg-subtle`;

// The bare input inside a control.
const bare =
  "w-full min-w-0 flex-1 bg-transparent outline-none placeholder:text-text-secondary disabled:text-text-secondary";

const card = "rounded-lg border border-border-default p-4";

// An option of a list: the one the arrows reached keeps its look under the pointer, and the
// others take a lighter one. `hover` asks for a pointer that hovers, so a touch leaves none.
const optionState = (active: boolean): string =>
  active
    ? "bg-accent-subtle outline-2 -outline-offset-2 outline-accent-graphic"
    : "hover:bg-bg-subtle";

// A sheet on the bottom edge: as tall as its content, never closer than 48px to the top.
const sheet =
  "mx-0 mt-auto mb-0 h-fit max-h-[calc(100dvh-3rem)] w-full max-w-none overflow-y-auto overscroll-contain rounded-t-lg";

// A page of the signed-in app, and its title: read out only on a phone, where the top bar shows it.
const pageFrame = "relative flex min-h-full flex-col gap-3 p-4 md:gap-4 md:p-8";
const pageTitle =
  "sr-only text-text-primary outline-none md:not-sr-only md:flex md:min-h-10 md:items-center md:text-title";

// The accounts, and the skeletons they replace.
const accountsGrid = "grid gap-3 md:grid-cols-2 md:gap-4 lg:grid-cols-3";

// A popup in the top layer, where `usePopover` puts it.
const floating =
  "motion-enter fixed inset-auto top-(--popup-top) left-(--popup-left) m-0 max-h-(--popup-max) overflow-y-auto text-text-primary";

// The box of a floating list or menu.
const popup = `${floating} rounded-md border bg-bg-surface p-1`;

export {
  accountsGrid,
  bare,
  card,
  control,
  floating,
  focusRing,
  frame,
  optionState,
  pageFrame,
  pageTitle,
  popup,
  sheet,
};
