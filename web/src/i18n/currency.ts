// The minor-unit digits of ISO 4217. `Intl` is not used for this: it shows HUF, IDR, COP and others
// without decimals, which would misread their minor units.
const usualDigits = 2;
const threeDigits = 3;
const fourDigits = 4;

const exceptions: ReadonlyMap<number, string> = new Map([
  [0, "BIF CLP DJF GNF ISK JPY KMF KRW PYG RWF UGX UYI VND VUV XAF XOF XPF"],
  [threeDigits, "BHD IQD JOD KWD LYD OMR TND"],
  [fourDigits, "CLF UYW"],
]);

function minorDigits(currency: string): number {
  for (const [digits, codes] of exceptions) {
    if (codes.split(" ").includes(currency)) {
      return digits;
    }
  }
  return usualDigits;
}

export { minorDigits };
