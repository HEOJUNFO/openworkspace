import { useState } from "react";
import { useT } from "./i18n";
import { IconButton } from "./ui/IconButton";
import { ChevronLeft, ChevronRight } from "./ui/icons";

// Use the directory picker's page size. Callers filter the complete result before paging.
const pageSize = 20;

export function useAdminList<T>(items: readonly T[] = [], filter = "") {
  const t = useT();
  const [position, setPosition] = useState({ filter, offset: 0 });
  const last = Math.max(0, Math.ceil(items.length / pageSize) - 1) * pageSize;
  const offset = position.filter === filter ? Math.min(position.offset, last) : 0;
  if (position.filter !== filter || position.offset !== offset) setPosition({ filter, offset });
  const end = Math.min(offset + pageSize, items.length);
  return {
    rows: items.slice(offset, end),
    controls: items.length > pageSize && <div className="ad-list-pages">
      <span aria-live="polite">{t("workspace.admin.range", { start: offset + 1, end, total: items.length })}</span>
      <IconButton icon={ChevronLeft} label={t("workspace.admin.previous")} disabled={!offset}
        onClick={() => setPosition({ filter, offset: offset - pageSize })}/>
      <IconButton icon={ChevronRight} label={t("workspace.admin.next")} disabled={end === items.length}
        onClick={() => setPosition({ filter, offset: end })}/>
    </div>,
  };
}
