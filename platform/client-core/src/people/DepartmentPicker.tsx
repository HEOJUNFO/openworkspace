import { useId, useMemo, useRef, useState } from "react";
import { useT } from "../i18n";
import { Button } from "../ui/Button";
import { Checkbox } from "../ui/Checkbox";
import { SelectControl } from "../ui/Select";
import { Dialog } from "../ui/Dialog";
import { IconButton } from "../ui/IconButton";
import { Building, ChevronDown, ChevronRight, Search, X } from "../ui/icons";
import { PersonChip } from "./PersonCard";
import "./department-picker.css";

export interface DepartmentChoice {
  id: string;
  name: string;
  parentId?: string | null;
  code?: string;
  displayPath?: string;
  heads?: { memberId: string; name?: string; picture?: string; email?: string }[];
}

interface Props {
  id?: string;
  required?: boolean;
  label: string;
  items: readonly DepartmentChoice[];
  ids: string[];
  multiple?: boolean;
  disabled?: boolean;
  empty?: string;
  minimumHeads?: number;
  onChange: (ids: string[]) => void;
}

const path = (item: DepartmentChoice) => item.displayPath?.replace(/^\//, "") || item.name;
const pageSize = 50;

/** Keep short lists inline. A large directory gets the same searchable tree as department assignments. */
export function DepartmentSelect({ id, className, value, onChange, ...props }: Omit<Props, "ids" | "onChange" | "multiple" | "minimumHeads"> & {
  className?: string; value: string; onChange: (id: string) => void;
}) {
  const { items, disabled, required, label, empty } = props;
  if (items.length <= pageSize) return <SelectControl id={id} className={className} disabled={disabled} required={required}
    aria-label={label} value={value} onChange={event => onChange(event.target.value)}>
    {empty !== undefined && <option value="">{empty}</option>}
    {items.map(item => <option key={item.id} value={item.id}>{item.displayPath ?? item.name}</option>)}
  </SelectControl>;
  return <DepartmentPicker {...props} id={id} ids={value ? [value] : []} onChange={ids => onChange(ids[0] ?? "")}/>;
}

/** The host supplies only authorized choices. A parent is always an exact selection. */
export function DepartmentPicker({ id, required, items, label, ids, onChange, disabled, empty, multiple, minimumHeads = 0 }: Props) {
  const t = useT();
  const radio = useId();
  const [open, setOpen] = useState(false);
  const [selected, select] = useState<string[]>([]);
  const [query, search] = useState("");
  const [sibling, setSibling] = useState<string>();
  const [expanded, expand] = useState<Set<string>>(new Set());
  const [limit, setLimit] = useState(pageSize);
  const input = useRef<HTMLInputElement>(null);
  const { lookup, children } = useMemo(() => {
    const lookup = new Map(items.map(item => [item.id, item]));
    const children = new Map<string | null, DepartmentChoice[]>();
    for (const item of items) {
      const parent = item.parentId && lookup.has(item.parentId) ? item.parentId : null;
      if (!children.has(parent)) children.set(parent, []);
      children.get(parent)!.push(item);
    }
    return { lookup, children };
  }, [items]);
  function begin() {
    const ancestors = new Set<string>();
    for (const id of ids) {
      let parent = lookup.get(id)?.parentId;
      while (parent && !ancestors.has(parent)) {
        ancestors.add(parent);
        parent = lookup.get(parent)?.parentId;
      }
    }
    if (children.get(null)?.length === 1) ancestors.add(children.get(null)![0].id);
    expand(ancestors);
    select(ids);
    search("");
    setSibling(undefined);
    setLimit(pageSize);
    setOpen(true);
  }

  const peer = lookup.get(sibling ?? selected[0]);
  const term = query.trim().toLocaleLowerCase();
  const flat = !!term || sibling !== undefined;
  const visible: { item: DepartmentChoice; depth: number }[] = [];
  function visit(parent: string | null, depth: number) {
    for (const item of children.get(parent) ?? []) {
      if (visible.length > limit) break;
      visible.push({ item, depth });
      if (expanded.has(item.id)) visit(item.id, depth + 1);
    }
  }
  if (open && flat) {
    for (const item of items) {
      if (sibling !== undefined && item.parentId !== peer?.parentId) continue;
      if (term && ![item.name, item.code ?? "", path(item), ...(item.heads ?? []).map(h => h.name ?? "")].some(s => s.toLocaleLowerCase().includes(term))) continue;
      visible.push({ item, depth: 0 });
      if (visible.length > limit) break;
    }
  } else if (open) visit(null, 0);
  const count = new Set(selected.flatMap(id => lookup.get(id)?.heads?.map(head => head.memberId) ?? [])).size;
  const invalid = selected.some(id => !lookup.has(id) || (minimumHeads && !lookup.get(id)?.heads?.length));
  const insufficient = minimumHeads > 0 && (multiple || selected.length > 0) && (selected.length < minimumHeads || count < minimumHeads);
  function toggle(id: string) {
    select(selected.includes(id) ? selected.filter(v => v !== id) : multiple ? [...selected, id] : [id]);
  }
  function title(id: string) {
    const item = lookup.get(id);
    return item ? path(item) : t("workspace.departments.unavailable");
  }
  return <>
    <button id={id} type="button" className="ow-dept-trigger" aria-label={label} aria-haspopup="dialog" disabled={disabled} onClick={begin}>
      <Building size={20}/><span>{ids.length ? ids.map(title).join(t("workspace.departments.separator")) : empty ?? t("workspace.departments.select")}</span><ChevronRight size={20}/>
    </button>
    <Dialog className="ow-dept-dialog" title={label} open={open} onOpenChange={setOpen} closeLabel={t("workspace.close")} initialFocus={input}
      actions={<>
        <Button variant="text" onClick={() => setOpen(false)}>{t("workspace.cancel")}</Button>
        <Button variant="filled" disabled={!!invalid || !!insufficient || (required && !selected.length)} onClick={() => { onChange(selected); setOpen(false); }}>{t("workspace.share.done")}</Button>
      </>}>
      <label className="ow-dept-search"><Search size={20}/><input type="search" ref={input} placeholder={t("workspace.departments.search")}
        aria-label={t("workspace.departments.search")} value={query} onChange={event => { search(event.target.value); setLimit(pageSize); }}/></label>
      <div className="ow-dept-meta" role="status">{minimumHeads ? t("workspace.departments.heads", { count: selected.length, heads: count })
        : t("workspace.departments.selected", { count: selected.length })}</div>
      {!!selected.length && <div className="ow-dept-tags">{selected.map(id =>
        <button type="button" key={id} onClick={() => toggle(id)} aria-label={t("workspace.recipients.remove", { name: title(id) })}>
          {title(id)}<X size={16}/>
        </button>)}</div>}
      <div className="ow-dept-tabs">
        <Button size="sm" variant={sibling === undefined ? "tonal" : "outlined"} onClick={() => { setSibling(undefined); search(""); setLimit(pageSize); }}>
          {t("workspace.departments.tree")}
        </Button>
        {peer && peer.parentId !== undefined && <Button size="sm" variant={sibling !== undefined ? "tonal" : "outlined"}
          onClick={() => { setSibling(peer.id); search(""); setLimit(pageSize); }}>
          {t("workspace.departments.siblings", { name: peer.name })}
        </Button>}
      </div>
      <div className="ow-dept-results" key={query + "/" + sibling}>
        {visible.slice(0, limit).map(({ item, depth }) => {
          const checked = selected.includes(item.id);
          const disabled = !!minimumHeads && !item.heads?.length && !checked;
          const branch = !flat && children.has(item.id);
          return <div key={item.id} className="ow-dept-row" data-picked={checked} style={{ paddingInlineStart: Math.min(depth, 5) * 14 }}>
            {branch ? <IconButton icon={expanded.has(item.id) ? ChevronDown : ChevronRight}
              label={t(expanded.has(item.id) ? "workspace.departments.fold" : "workspace.departments.expand", { name: item.name })}
              onClick={() => {
                const next = new Set(expanded);
                if (next.has(item.id)) next.delete(item.id); else next.add(item.id);
                expand(next);
              }}/> : !flat && <span className="ow-dept-indent"/>}
            <label>{multiple ? <Checkbox checked={checked} disabled={disabled} onChange={() => toggle(item.id)}/>
              : <input type="radio" name={radio} disabled={disabled} checked={checked} onChange={() => select([item.id])}/>}
              <span>{item.name}{flat && item.code && <small>{item.code}</small>}{flat && path(item) !== item.name && <small>{path(item)}</small>}</span>
            </label>
            {minimumHeads > 0 && <div className="ow-dept-heads">{item.heads?.length ? item.heads.map(h =>
              <PersonChip key={h.memberId} id={h.memberId} name={h.name} picture={h.picture} size={20}/>) : t("workspace.departments.noHead")}</div>}
          </div>;
        })}
        {!visible.length && <p>{t("workspace.departments.none")}</p>}
        {visible.length > limit && <Button variant="text" onClick={() => setLimit(limit + pageSize)}>{t("workspace.departments.more")}</Button>}
      </div>
      {(invalid || insufficient) && <div className="ow-dept-problem" role="status">
        {t(invalid ? "workspace.departments.gone" : "workspace.departments.minimum", { count: minimumHeads })}
      </div>}
    </Dialog>
  </>;
}
