import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { useTheme } from "../../theme/context.ts";
import { themes } from "../../theme/theme.ts";
import { Button } from "../atoms/button.tsx";
import { Icon } from "../atoms/icon.tsx";
import { IconButton } from "../atoms/icon-button.tsx";
import { Alert } from "../molecules/alert.tsx";
import { SegmentedToggle } from "../molecules/segmented-toggle.tsx";
import { focusRing } from "../shared/classes.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";

interface Props {
  email: string;
  onSignOut: () => void;
  signingOut?: boolean;
  signOutFailed?: boolean;
  // The Organize section, linked where the navigation does not show it.
  organizeHref?: string | undefined;
  onNavigate?: () => void;
}

function OrganizeLink({ href, onNavigate }: { href: string; onNavigate: () => void }): VNode {
  const { t } = useI18n();
  return (
    <a
      href={href}
      class={`inline-flex h-10 items-center justify-center rounded-md text-body-strong text-accent-text hover:bg-accent-subtle ${focusRing}`}
      onClick={onNavigate}
    >
      {t("nav.organize")}
    </a>
  );
}

function Choices(): VNode {
  const { locale, setLocale, t } = useI18n();
  const { theme, setTheme } = useTheme();
  return (
    <>
      <SegmentedToggle
        label={t("menu.language")}
        compact={true}
        value={locale}
        onChange={setLocale}
        options={[
          { value: "en", label: t("menu.english") },
          { value: "pt-BR", label: t("menu.portuguese") },
        ]}
      />
      <SegmentedToggle
        label={t("menu.theme")}
        compact={true}
        value={theme}
        onChange={setTheme}
        options={themes.map((value) => ({ value, label: t(`menu.${value}`) }))}
      />
    </>
  );
}

// Language, theme and sign out.
function UserMenu(props: Props): VNode {
  const { email, onSignOut, signingOut = false, signOutFailed = false } = props;
  const { organizeHref, onNavigate = (): void => undefined } = props;
  const { t } = useI18n();
  return (
    <div class="flex w-65 flex-col gap-3 rounded-lg border border-border-control bg-bg-surface p-3">
      <p class="break-all text-label text-text-secondary">{email}</p>
      <Choices />
      {organizeHref === undefined ? null : (
        <OrganizeLink href={organizeHref} onNavigate={onNavigate} />
      )}
      {signOutFailed ? <Alert kind="error" message={t("menu.sign_out_failed")} /> : null}
      <Button variant="ghost" block={true} loading={signingOut} onClick={onSignOut}>
        {t(signingOut ? "menu.signing_out" : "menu.sign_out")}
      </Button>
    </div>
  );
}

// The user menu behind its button: the email row of the sidebar, or the icon of the top bar.
function UserMenuButton({ place, ...menu }: Props & { place: "sidebar" | "top-bar" }): VNode {
  const { t } = useI18n();
  const popup = useDisclosure();
  const trigger = { "aria-haspopup": "dialog", "aria-expanded": popup.open } as const;
  return (
    <div ref={popup.root} class="relative">
      {place === "top-bar" ? (
        <IconButton icon="user" label={t("menu.open")} {...trigger} onClick={popup.toggle} />
      ) : (
        <button
          type="button"
          {...trigger}
          class={`flex w-full cursor-pointer items-center gap-3 rounded-md px-3 py-2 text-label text-text-primary hover:bg-bg-subtle ${focusRing}`}
          onClick={popup.toggle}
        >
          <Icon name="user" />
          <span class="min-w-0 truncate">{menu.email}</span>
        </button>
      )}
      {popup.open ? (
        <dialog
          open={true}
          aria-label={t("menu.open")}
          class={`motion-enter absolute z-10 m-0 bg-transparent p-0 ${place === "top-bar" ? "top-full right-0 left-auto" : "bottom-full left-0"}`}
        >
          <UserMenu {...menu} onNavigate={popup.close} />
        </dialog>
      ) : null}
    </div>
  );
}

export { UserMenu, UserMenuButton };
