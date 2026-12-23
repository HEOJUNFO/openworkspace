import { useSyncExternalStore } from "react";
import { loadLocale, locales } from "./i18n";

type Commit = () => void | Promise<void>;
type Change = { locale: string; state: "loading" | "saving" } | { locale: string; state: "failed"; retry: () => void };

let current: Change | undefined;
let saving: Promise<void> | undefined;
const listeners = new Set<() => void>();
function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

function publish(change?: Change) {
  current = change;
  listeners.forEach(listener => listener());
}

export const useLanguageChange = () => useSyncExternalStore(subscribe, () => current);

export function cancelLanguageChange() {
  if (current) publish();
}

/**
 * Keep displaying the last working language until the requested catalogs arrive.
 * Concurrent picks share downloads. Only the current pick can write a preference.
 */
export async function changeLanguage(locale: string, commit: Commit, prepare?: () => Promise<void>) {
  if (!locales.includes(locale)) return;
  const loading = { locale, state: "loading" } as const;
  publish(loading);
  const retry = () => void changeLanguage(locale, commit, prepare);
  try {
    // A menu can make a new choice while an earlier preference write is in flight.
    await Promise.all([loadLocale(locale, { strict: true }), prepare?.(), saving?.catch(() => {})]);
  } catch {
    if (current === loading) publish({ locale, state: "failed", retry });
    return;
  }
  if (current !== loading) return;
  const writing = { locale, state: "saving" } as const;
  publish(writing);
  const result = Promise.resolve().then(commit);
  saving = result;
  try {
    await result;
    if (current === writing) publish();
  } catch {
    if (current === writing) publish({ locale, state: "failed", retry });
  } finally {
    if (saving === result) saving = undefined;
  }
}
