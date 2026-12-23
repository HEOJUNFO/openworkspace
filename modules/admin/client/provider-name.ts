import { translateText } from "@open-workspace/client-core/i18n";

// Only built-in placements have translated titles. Keep external and administrator-supplied names intact.
const builtInProviders: Record<string, string[]> = {
  admin: ["audit"], calendar: ["events"], chat: ["messages"], copilot: ["assistant"], files: ["storage"], forms: ["store"],
  mail: ["workspace", "imap"], meet: ["sessions"], office: ["documents"], organization: ["groups"], recording: ["recorder"], rtc: ["media"], sites: ["content"],
};
export function providerName({ id, name }: { id: string; name: string }) {
  const [module, kind, ...rest] = id.split(".");
  if (rest.length || !Object.hasOwn(builtInProviders, module) || !builtInProviders[module].includes(kind)) return name;
  return translateText(`admin.admin.provider.${id}`, name);
}
