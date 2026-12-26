import { useRef, type ReactNode } from "react";
import { Dialog } from "@open-workspace/client-core/home/dialogs";
import { useT } from "@open-workspace/client-core/i18n";

/** Keep the live state unchanged while the administrator reviews an organization-wide action. */
export function ImpactDialog({ title, children, action, busy, onCancel, onConfirm }: {
  title: string; children: ReactNode; action: string; busy: boolean; onCancel(): void; onConfirm(): void;
}) {
  const t = useT();
  const cancel = useRef<HTMLButtonElement>(null);
  return <Dialog title={title} focus={cancel} onClose={() => { if (!busy) onCancel(); }}>
    <div className="ad-impact" aria-busy={busy}>{children}</div>
    <div className="ad-actions">
      <button type="button" className="ad-button" ref={cancel} disabled={busy} onClick={onCancel}>{t("admin.cancel")}</button>
      <button type="button" className="ad-button primary" disabled={busy} onClick={onConfirm}>{busy ? t("admin.review.saving") : action}</button>
    </div>
  </Dialog>;
}
