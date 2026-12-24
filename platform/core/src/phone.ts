// Positions belong to one installed team. Removing a colleague never renumbers the others.
export const starterExtension = (position: number) => String(8001 + position);

export const phoneCodecs = ["auto", "pcmu", "pcma", "g722", "opus"] as const;
export type PhoneCodec = typeof phoneCodecs[number];

/** National shortcuts require an explicit dialing region. Never reinterpret short extensions. */
export function publicNumber(input: string, region: string) {
  const digits = input.trim().replace(/[() .-]/g, "");
  if (digits.startsWith("+")) return digits;
  if (/^00[1-9]\d{6,14}$/.test(digits)) return "+" + digits.slice(2);
  if (region === "US" && /^[2-9]\d{2}[2-9]\d{6}$/.test(digits)) return "+1" + digits;
  if (region === "CN" && /^1[3-9]\d{9}$/.test(digits)) return "+86" + digits;
  return /^[1-9]\d{8,14}$/.test(digits) ? "+" + digits : digits;
}
