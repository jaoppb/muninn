// UUID v7 (RFC 9562): the id the client chooses for what it creates (ADR 0017).
const hexByte = 2;
const hexRadix = 16;
const timeDigits = 12;
const randomBytes = 10;
const variants = "89ab";
// The random digits around the variant nibble, and the five groups of the written form.
const randomLayout = /^(?<first>.{3})(?<rest>.{15}).*$/u;
const written = /^(?<a>.{8})(?<b>.{4})(?<c>.{4})(?<d>.{4})(?<e>.{12})$/u;

function uuidV7(now: number = Date.now()): string {
  const time = now.toString(hexRadix).padStart(timeDigits, "0");
  const random = [...crypto.getRandomValues(new Uint8Array(randomBytes))];
  const hex = random.map((byte) => byte.toString(hexRadix).padStart(hexByte, "0")).join("");
  const variant = variants[(random[0] ?? 0) % variants.length] ?? "";
  const digits = hex.replace(randomLayout, `${time}7$<first>${variant}$<rest>`);
  return digits.replace(written, "$<a>-$<b>-$<c>-$<d>-$<e>");
}

export { uuidV7 };
