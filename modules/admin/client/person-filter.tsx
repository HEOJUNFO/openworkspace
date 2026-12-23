import { useLayoutEffect, useState } from "react";
import { useT } from "@open-workspace/client-core/i18n";
import { PeoplePicker, useDirectoryEntries } from "@open-workspace/client-core/people/PeoplePicker";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { X } from "@open-workspace/client-core/ui/icons";

/** Historical actors can be service accounts or former members, so an exact ID remains an option. */
export function PersonFilter({ label, value, onChange, manualHint, onPending }: {
  label: string; value: string; onChange: (id: string) => void; manualHint?: string; onPending?: (pending: boolean) => void;
}) {
  const t = useT();
  const [query, setQuery] = useState("");
  // Console search hides the page but preserves the query. Restore the guard before actions become visible again.
  const pending = !!query.trim();
  useLayoutEffect(() => {
    onPending?.(pending);
    return () => onPending?.(false);
  }, [onPending, pending]);
  const [manual, setManual] = useState(false);
  const [entry] = useDirectoryEntries(value && !manual ? [value] : []);
  const name = entry ? [entry.name, entry.email].filter(Boolean).join(" · ") : value;
  return <div className="ad-field ad-person-filter">
    <div className="ad-person-label">
      <span>{label}</span>
      <button type="button" className="ad-text-button" onClick={() => {
        setQuery("");
        setManual(!manual);
      }}>{t(manual ? "admin.people.byName" : "admin.people.byId")}</button>
    </div>
    {manual ? <input className="ad-input" aria-label={label} maxLength={128} placeholder={manualHint ?? t("admin.audit.personHint")} value={value}
      onChange={event => onChange(event.target.value)}/>
      : value ? <div className="ad-person-selected"><bdi>{name}</bdi>
        <IconButton size="sm" icon={X} label={t("workspace.recipients.remove", { name })} onClick={() => onChange("")}/>
      </div>
      : <PeoplePicker selectOnTab={false} searchOnFocus={false} kinds={["person"]} label={label} placeholder={t("admin.people.nameHint")} floating
        value={query} onValueChange={setQuery} onPick={person => { setQuery(""); onChange(person.id); }}/>}
    {pending && <span className="ad-hint">{t("admin.people.pickFirst")}</span>}
  </div>;
}
