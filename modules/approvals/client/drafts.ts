import { currentSession, useSession } from "@open-workspace/client-core/account";
import { defaultCurrency } from "@open-workspace/client-core/localization";
import { startCurrency, type ApprovalTemplateView } from "@open-workspace/core/approvals";

/** The currency a template's new requests start in, as the server worked it out for this person. */
export const startOf = (template: ApprovalTemplateView) => template.requestCurrency ?? startCurrency(template.formSchema, defaultCurrency());

/** Keep unfinished forms in this tab only, isolated by workspace, user and template version. */
export function useApprovalScope() {
  const session = useSession();
  const principal = (session === undefined ? currentSession() : session)?.principal;
  return principal?.workspace?.id && principal.user?.id
    ? "ows.approvals." + principal.workspace.id + "." + principal.user.id : "";
}

export function readDraft<T>(key: string): T | undefined {
  if (!key) return;
  try {
    const value = sessionStorage.getItem(key);
    if (value) return JSON.parse(value) as T;
  } catch { /* Private browsing may disable storage. */ }
}

export function writeDraft(key: string, value?: unknown) {
  if (!key) return false;
  try {
    if (value === undefined) sessionStorage.removeItem(key);
    else sessionStorage.setItem(key, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}

export function savedChoices(key: string): string[] {
  if (!key) return [];
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? "[]");
    if (Array.isArray(saved)) return saved.filter(value => typeof value === "string");
  } catch { /* Ignore invalid preferences, including those left by an older client. */ }
  return [];
}

export function rememberChoices(key: string, ids: string[]) {
  if (!key) return;
  try { localStorage.setItem(key, JSON.stringify(ids)); } catch { /* Optional local preferences. */ }
}
