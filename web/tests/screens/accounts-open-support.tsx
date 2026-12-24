import { fireEvent, screen } from "@testing-library/preact";
import {
  bank,
  banksKey,
  dialog,
  listKey,
  main,
  page,
  pickBank,
  press,
  type,
  visit,
} from "./accounts-support.tsx";
import type { Routes } from "./support.tsx";

const banks = () =>
  page([
    bank("i1", "Itaú", "brand-itau"),
    bank("n1", "Nubank", "brand-nubank"),
    bank("c1", "Cooperativa", "wallet"),
  ]);

async function form(routes: Routes = {}) {
  const found = visit({ [listKey]: page([main]), [banksKey]: banks(), ...routes });
  fireEvent.click(await screen.findByRole("button", { name: "Open account" }));
  return found;
}

async function fill(): Promise<void> {
  type("Name", "Poupança");
  await pickBank("Itaú");
}

const submit = (): void => press("Open account", dialog("Open account"));

export { banks, fill, form, submit };
