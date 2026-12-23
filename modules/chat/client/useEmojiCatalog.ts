import { useLocale } from "@open-workspace/client-core/i18n";
import { useEffect, useState } from "react";
import type { emojiCatalog } from "./emoji-catalog";

type Catalog = Awaited<ReturnType<typeof emojiCatalog>>;

export function useEmojiCatalog(open: boolean) {
  const locale = useLocale();
  const [loaded, setLoaded] = useState<Catalog>();
  const [failed, setFailed] = useState<string>();
  const catalog = loaded?.locale === locale ? loaded : undefined;
  useEffect(() => {
    if (!open || catalog) return;
    let active = true;
    setFailed(undefined);
    void import("./emoji-catalog").then(module => module.emojiCatalog(locale)).then(
      value => { if (active) setLoaded(value); },
      () => { if (active) setFailed(locale); },
    );
    return () => { active = false; };
  }, [open, locale, catalog]);
  return failed === locale ? null : catalog;
}
