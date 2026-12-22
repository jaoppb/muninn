import type { ComponentChildren, VNode } from "preact";
import { useErrorBoundary } from "preact/hooks";

interface Props {
  children: ComponentChildren;
}

function report(error: unknown): void {
  console.error(error);
}

// The fallback has no text: the message catalogs and its Figma state panel do not exist yet.
export function ErrorBoundary({ children }: Props): VNode {
  const [error] = useErrorBoundary(report);
  if (error !== undefined) {
    return <div role="alert" data-error-boundary={true} />;
  }
  return <>{children}</>;
}
