import { DepartmentSelect } from "@open-workspace/client-core/people/DepartmentPicker";
import { useState } from "react";
import {
  defaultCategoryPosition, STARTER_KINDS, type HiddenStarter, type LibraryManagement, type LibraryType, type OrgTemplateSummary, type StarterKind,
} from "@open-workspace/core/document-management";
import { describe, kindById, templateCategoryName, templateText } from "@open-workspace/client-core/apps";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { TemplatePicture } from "@open-workspace/client-core/covers";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { Miniature } from "@open-workspace/client-core/Miniature";
import { errorText, Modal, ProductIcon } from "@open-workspace/client-core/shell";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Archive, Layers, Pencil, Plus, RotateCcw, X } from "@open-workspace/client-core/ui/icons";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { CategoryEditor } from "./CategoryEditor";

export function useDestinations(library: LibraryManagement) {
  const t = useT();
  return [
    ...(library.organization ? [{ id: "organization", name: t("office.admin.library.organization") }] : []),
    ...(library.deployment ? [{ id: "deployment", name: t("office.admin.library.deployment") }] : []),
    ...library.departments.map(department => ({ id: `department/${department.id}`, name: department.name })),
  ];
}

export interface Category {
  id: string;
  name: string;
  position: number;
  defaultCategory?: string;
  type?: LibraryType;
}

export interface Starter {
  id: string;
  title: string;
  group: string;
  detail: string;
  removed: boolean;
  assigned?: LibraryType;
}

interface Props {
  library: LibraryManagement;
  templates: OrgTemplateSummary[];
  hidden: HiddenStarter[];
  refresh: (created?: LibraryType) => Promise<void>;
}

export function TemplateTypes(props: Props) {
  const { library } = props;
  const t = useT();
  const locale = useLocale();
  const destinations = useDestinations(library);
  const editors = STARTER_KINDS.filter(id => kindById(id) || library.types.some(type => type.kind === id));
  const [kind, setKind] = useState(editors[0]);
  const [target, setTarget] = useState("");
  const destination = destinations.find(item => item.id === target) ?? destinations[0];
  if (!destination || !kind) return <p className="odm-empty">{t("office.admin.library.empty")}</p>;

  return <section className="odm-section odm-types">
    <div className="odm-filters">
      <label className="odm-app-select">
        <ProductIcon kind={kind} size={24}/>
        <SelectControl aria-label={t("office.admin.library.kind")} value={kind}
          onChange={event => setKind(event.target.value as StarterKind)}>
          {editors.map(id => <option key={id} value={id}>{describe(id, locale).label}</option>)}
        </SelectControl>
      </label>
      <div className="odm-scope-select">
        <label htmlFor="odm-audience">{t("office.admin.library.audience")}</label>
        <DepartmentSelect label={t("office.admin.library.audience")} id="odm-audience" className="ad-input" value={destination.id} required
          items={destinations} onChange={setTarget}/>
      </div>
    </div>
    <CategoryBrowser key={kind + ":" + destination.id} {...props} kind={kind} destination={destination}/>
  </section>;
}

function CategoryBrowser({ library, hidden, templates, refresh, kind, destination }: Props & {
  kind: StarterKind; destination: { id: string; name: string };
}) {
  const t = useT();
  const locale = useLocale();
  const [selected, setSelected] = useState("");
  const [dialog, setDialog] = useState<"create" | "edit" | "toggle">();
  const [preview, setPreview] = useState<Starter | OrgTemplateSummary>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const departmentId = destination.id.startsWith("department/") ? destination.id.slice("department/".length) : undefined;
  const scope = departmentId ? "department" : destination.id;
  const inScope = (item: Pick<LibraryType, "scope" | "departmentId" | "kind">) =>
    item.kind === kind && item.scope === scope && item.departmentId === departmentId;
  const types = library.types.filter(inScope);
  const removed = new Set(hidden.filter(inScope).map(item => item.id));
  const original = new Set<string>();
  const starters: Starter[] = [];
  for (const entry of kindById(kind)?.templates ?? []) {
    if (!entry.category) continue;
    original.add(entry.category);
    starters.push({
      id: entry.id, title: templateText(kind, entry, "name", locale),
      detail: entry.subtitle ? templateText(kind, entry, "subtitle", locale) : "",
      group: entry.category, removed: removed.has(entry.id), assigned: types.find(type => type.starterIds?.includes(entry.id)),
    });
  }

  // A default needs a stored record only after its first edit. Its identity survives a rename or an empty group.
  const categories: Category[] = types.map(type => ({ ...type, type, name: templateCategoryName(type, locale) }));
  for (const [index, category] of [...original].entries()) {
    if (types.some(type => type.defaultCategory === category)) continue;
    categories.push({
      id: "default:" + category, name: t(`workspace.templates.category.${category}`),
      position: defaultCategoryPosition(index), defaultCategory: category,
    });
  }
  const rows = categories.sort((a, b) => a.position - b.position).map(category => {
    const members = starters.filter(entry => entry.assigned ? entry.assigned.id === category.id : entry.group === category.defaultCategory);
    const shared = templates.filter(item => item.kind === kind && item.typeId === category.id);
    const count = members.filter(item => !item.removed).length + shared.filter(item => item.status === "published").length;
    return { category, members, shared, count };
  });
  const current = rows.find(row => row.category.id === selected) ?? rows[0];
  const active = current?.category;
  const retired = active?.type?.archived;
  const frame = kindById(kind)?.frame ?? "page";

  function open(action: typeof dialog) {
    setNotice("");
    setError("");
    setDialog(action);
  }

  async function change(details: { name: string; position: number; starterIds?: string[]; archived?: boolean }) {
    if (busy) return;
    setBusy(true);
    setError("");
    const category = dialog === "create" ? undefined : active;
    const type = category?.type;
    const defaultCategory = category?.defaultCategory;
    if (category && defaultCategory && details.name === category.name) {
      details = { ...details, name: type?.name ?? defaultCategory };
    }
    try {
      const result = type
        ? await callCapability<LibraryType>("office.template.type.update", { id: type.id, expectedVersion: type.version, ...details })
        : await callCapability<LibraryType>("office.template.type.create", {
          ...details, kind, scope, departmentId, defaultCategory,
        });
      await refresh(dialog === "create" ? result : undefined);
      setSelected(result.id);
      setDialog(undefined);
      setNotice(t("office.admin.library.success"));
    } catch (err) {
      setError(t(errorText(err)));
    } finally {
      setBusy(false);
    }
  }

  return <>
    <Button variant="filled" icon={Plus} className="odm-new-category" onClick={() => open("create")}>
      {t("office.admin.library.newCategory")}
    </Button>
    {notice && <p className="ad-message" role="status">{notice}</p>}
    <div className="odm-browser">
      <div className="odm-rail" role="group" aria-label={t("office.admin.library.manage")}>
        <h2>{t("office.admin.library.manage")}</h2>
        {rows.map(({ category, count }) =>
          <button key={category.id} type="button" aria-pressed={category === active} onClick={() => { setSelected(category.id); setNotice(""); }}>
            <UserText>{category.name}</UserText>
            {category.type?.archived ? <small>{t("office.admin.library.retired")}</small> : <span>{count}</span>}
          </button>)}
      </div>
      {current && <div className="odm-collection">
        <div className="odm-collection-head">
          <div>
            <h2><UserText>{active.name}</UserText></h2>
            <div className="odm-muted">{t(active.defaultCategory ? "office.admin.library.defaultCategory" : "office.admin.library.customCategory")}
              {" · "}{t("office.admin.library.count", { count: current.count })}</div>
          </div>
          <div className="odm-inline">
            <Button variant="outlined" size="sm" icon={Pencil} onClick={() => open("edit")}>{t("office.admin.library.edit")}</Button>
            <Button size="sm" icon={retired ? RotateCcw : Archive} onClick={() => open("toggle")}>
              {t(retired ? "office.admin.library.restore" : "office.admin.library.retire")}
            </Button>
          </div>
        </div>
        {(retired || !current.count) && <div className="odm-empty-category">
          <Layers size={24}/>
          <p>{t(retired ? "office.admin.library.retiredHint" : "office.admin.library.emptyHint")}</p>
        </div>}
        <div className="odm-gallery">
          {[...current.members, ...current.shared].map(item => {
            const shared = "status" in item;
            const hidden = shared ? item.status === "archived" : item.removed;
            return <button type="button" className="odm-tile" key={(shared ? "published:" : "builtin:") + item.id}
              onClick={() => setPreview(item)}>
              <span className="odm-picture" data-frame={frame}>
                {shared ? <TemplatePicture template={item} manage/> : <Miniature kind={kind} templateId={item.id}/>}
              </span>
              <strong><UserText>{item.title}</UserText></strong>
              {hidden ? <small>{t("office.admin.library.hidden")}</small> : shared ? <small>{t("office.admin.library.shared")}</small>
                : item.detail && <small><UserText>{item.detail}</UserText></small>}
            </button>;
          })}
        </div>
      </div>}
    </div>
    {(dialog === "edit" || dialog === "create") && <CategoryEditor kind={kind} destination={destination.name}
      category={dialog === "edit" ? active : undefined} starters={starters} busy={busy} error={error}
      onClose={() => setDialog(undefined)} save={change}/>}
    {dialog === "toggle" && <Modal className="odm-confirm" labelledBy="odm-confirm-title" onClose={() => { if (!busy) setDialog(undefined); }}>
      <h2 id="odm-confirm-title">{t(retired ? "office.admin.library.restoreTitle" : "office.admin.library.retireTitle", { name: active.name })}</h2>
      <p>{t(retired ? "office.admin.library.restoreHint" : "office.admin.library.retireHint", { audience: destination.name })}</p>
      {error && <p className="ad-error" role="alert">{error}</p>}
      <div className="dialog-actions">
        <Button onClick={() => setDialog(undefined)} disabled={busy}>{t("workspace.cancel")}</Button>
        <Button variant="filled" disabled={busy} onClick={() => void change({ name: active.name, position: active.position, archived: !retired })}>
          {t(retired ? "office.admin.library.restore" : "office.admin.library.retire")}
        </Button>
      </div>
    </Modal>}
    {preview && <Modal className="odm-inspect" labelledBy="odm-preview-title" onClose={() => setPreview(undefined)}>
      <div className="odm-list-head">
        <h2 id="odm-preview-title"><UserText>{preview.title}</UserText></h2>
        <button type="button" className="odm-icon" aria-label={t("workspace.close")} onClick={() => setPreview(undefined)}><X size={20}/></button>
      </div>
      <div className="odm-large"><span className="odm-picture" data-frame={frame}>
        {"status" in preview ? <TemplatePicture template={preview} manage/> : <Miniature kind={kind} templateId={preview.id}/>}
      </span></div>
    </Modal>}
  </>;
}
