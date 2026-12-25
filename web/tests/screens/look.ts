// A record of the API from the flat `icon` and `color` a test names: they are answered as `look`.
function looked<Named extends object>(named: Named) {
  const {
    icon = null,
    color = null,
    ...record
  } = named as Named & Partial<Record<string, unknown>>;
  return { ...(record as unknown as Omit<Named, "icon" | "color">), look: { icon, color } };
}

export { looked };
