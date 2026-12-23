import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { localeNames, useT } from "./i18n";
import { cancelLanguageChange, useLanguageChange } from "./language-change";
import { LoadingBar } from "./ui/LoadingBar";
import { Snackbar } from "./ui/Snackbar";

/** One announcement for every entry point, including the editor's language menu. */
export function LanguageProgress() {
  const change = useLanguageChange();
  const locale = change?.locale;
  const [slow, setSlow] = useState<string>();
  const t = useT();
  useEffect(() => {
    if (!locale) return;
    const timer = window.setTimeout(() => setSlow(locale), 1000);
    return () => { clearTimeout(timer); setSlow(undefined); };
  }, [locale]);
  useEffect(() => {
    window.addEventListener("hashchange", cancelLanguageChange);
    return () => window.removeEventListener("hashchange", cancelLanguageChange);
  }, []);
  if (!change) return null;
  const language = localeNames[change.locale];
  const label = t("workspace.languageChange.loading", { language });
  // Keep retry reachable inside the active modal's focus boundary.
  const target = document.querySelector('[role="dialog"]:not([aria-hidden="true"])') ?? document.body;
  return createPortal(<div className="ow-language-progress">
    {change.state === "failed"
      ? <Snackbar message={t("workspace.languageChange.failed", { language })}
        actionLabel={t("workspace.languageChange.retry")} onAction={change.retry}/>
      : <>
        <LoadingBar label={label}/>
        {slow === locale && <Snackbar message={label}/>}
      </>}
  </div>, target);
}
