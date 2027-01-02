// When this device may fetch the other pages ahead of their first use.
const prefetchChoices = ["always", "fast", "unless-slow", "never"] as const;

type Prefetch = (typeof prefetchChoices)[number];

const defaultPrefetch: Prefetch = "unless-slow";

// What the browser says of the network, where it says anything (`navigator.connection`).
interface Network {
  readonly effectiveType?: string;
  readonly saveData?: boolean;
}

function isPrefetch(value: unknown): value is Prefetch {
  return prefetchChoices.some((choice) => choice === value);
}

// A browser that reports nothing is neither known fast nor known slow.
function mayPrefetch(choice: Prefetch, network: Network | undefined): boolean {
  const saving = network?.saveData === true;
  const speed = network?.effectiveType;
  switch (choice) {
    case "always":
      return true;
    case "fast":
      return speed === "4g" && !saving;
    case "unless-slow":
      return !(saving || (speed !== undefined && speed !== "4g"));
    default:
      return false;
  }
}

export { defaultPrefetch, isPrefetch, mayPrefetch, type Network, type Prefetch, prefetchChoices };
