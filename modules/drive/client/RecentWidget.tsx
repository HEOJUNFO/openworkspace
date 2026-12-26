import { useSession } from "@open-workspace/client-core/account";
import { describe, kindById, type WidgetProps } from "@open-workspace/client-core/apps";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useMinute, useWidgetAction, useWidgetData, useWidgetReport, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { can, formatWhen, isContainer, isDocument, isMine, trashedIds, type Kind, type WorkspaceFile } from "@open-workspace/client-core/model";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { filePath, ProductIcon } from "@open-workspace/client-core/shell";
import { createFile, listFiles, markFreshFile, updateFile } from "@open-workspace/client-core/storage";
import { limited, NAME_LENGTH, UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Pencil, ProgressActivity, Star, StarFilled } from "@open-workspace/client-core/ui/icons";
import { EditableText, Widget } from "@open-workspace/client-core/widget-kit";
import type { CreationPolicy } from "@open-workspace/core/document-management";
import type { FileVersionsAndApprovals } from "@open-workspace/core/drive-approvals";
import { useCallback, useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { fileLabel } from "./FileName";
import { Paper, paperHue, paperOf } from "./paper";
import "./recent-widget.css";

const events = ["files.file.*"];
const NEW: Kind[] = ["doc", "sheet", "slide"];

interface Recent { files: WorkspaceFile[]; changed?: { id: string; name: string; at: number }; kinds: Kind[] }

/** When this person last had to do with a file. One of someone else's that was never opened here comes after all of those. */
const touched = (file: WorkspaceFile) => Math.max(file.openedAt ?? 0, isMine(file) ? file.modifiedAt : 0);

const HOUR = 3600000;
const lines = (...text: string[]) => text.join("\n");

function useSample(preview?: true): Recent | undefined {
  const t = useT();
  return useMemo(() => {
    if (!preview) return;
    const file = (id: string, kind: Kind, name: string, hours: number, text = "", more: Partial<WorkspaceFile> = {}): WorkspaceFile =>
      ({ id, kind, name, parentId: null, createdAt: 0, modifiedAt: Date.now() - hours * HOUR, preview: text && lines(name, text), ...more });
    const row = (...cells: (string | number)[]) => cells.join("\t");
    return {
      kinds: NEW, changed: { id: "sample-person", name: t("drive.desk.sample.person"), at: Date.now() - HOUR },
      files: [
        file("sample-a", "doc", t("drive.desk.sample.scope"), 1, t("drive.desk.sample.scopeText")),
        file("sample-b", "sheet", t("drive.desk.sample.budget"), 2, lines(row("\u4e00\u4e00", "\u4e00\u4e00", "\u4e00\u4e00"), row("\u4e00\u4e00\u4e00\u4e00", 180000, 138000), row("\u4e00\u4e00\u4e00", 96000, 64500), row("\u4e00\u4e00\u4e00\u4e00", 64000, 5800),
          row("\u4e00\u4e00", 40000, 33200), row("\u4e00\u4e00\u4e00", 25000, 25000), row("\u4e00\u4e00\u4e00\u4e00", 12000, 9000), row("\u4e00\u4e00", 417000, 275500)), { starred: true }),
        file("sample-deck", "slide", t("drive.desk.sample.launch"), 3),
        file("sample-d", "doc", t("drive.desk.sample.report"), 20, t("drive.desk.sample.reportText")),
        file("sample-e", "board", t("drive.desk.sample.walk"), 27),
        file("sample-f", "base", t("drive.desk.sample.suppliers"), 40),
      ],
    };
  }, [preview, t]);
}

/** The files a person last worked on, as the papers they are. */
export default function RecentWidget({ size, compact, preview }: WidgetProps) {
  const t = useT();
  const locale = useLocale();
  const me = useSession()?.principal?.user.id;
  useMinute();
  const sample = useSample(preview);
  // A star or a new name counts as a change, and would send the page away from under the hand. It stays until a file is opened.
  const held = useRef<{ ids: string[]; at: number }>(undefined);
  const load = useCallback(async (signal: AbortSignal): Promise<Recent> => {
    const [all, policy] = await Promise.all([listFiles(), size === "large" ? callCapability<CreationPolicy>("drive.policy.creation.get", {}, { signal }).catch(() => undefined) : undefined]);
    const trashed = trashedIds(all);
    if (held.current && all.some(({ openedAt }) => (openedAt ?? 0) > held.current!.at)) held.current = undefined;
    const place = ({ id }: WorkspaceFile) => { const index = held.current?.ids.indexOf(id) ?? -1; return index < 0 ? 99 : index; };
    const files = all.filter(({ id, kind }) => !isContainer(kind) && !trashed.has(id))
      .sort((a, b) => place(a) - place(b) || touched(b) - touched(a) || b.modifiedAt - a.modifiedAt).slice(0, 7);
    const version = size === "small" && files[0]
      ? (await callCapability<FileVersionsAndApprovals>("drive.file.versions", { id: files[0].id }, { signal }).catch(() => undefined))?.versions[0] : undefined;
    return {
      files, changed: version?.createdByName ? { id: version.createdBy, name: version.createdByName, at: version.createdAt } : undefined,
      kinds: NEW.filter(kind => kindById(kind) && policy?.allowFileCreation && !policy.disabledKinds[kind]),
    };
  }, [size]);
  const { data, failed, retry, change } = useWidgetData(load, { events, sample });
  const { busy, run } = useWidgetAction();
  const [naming, setNaming] = useState<string>();
  useWidgetReport({ empty: data?.files.length === 0 });
  if (!data) return <Widget compact={compact}><WidgetWaiting failed={failed} retry={retry}/></Widget>;

  const patch = (id: string, next: { name?: string; starred?: boolean }) => async () => {
    held.current = { ids: data.files.map(file => file.id), at: Date.now() };
    await updateFile(id, next);
    change(known => ({ ...known, files: known.files.map(file => file.id === id ? { ...file, ...next } : file) }));
  };
  const star = ({ id, starred }: WorkspaceFile) => run("star" + id, patch(id, { starred: !starred }),
    { text: t(starred ? "drive.removedFromStarred" : "drive.addedToStarred"), undo: patch(id, { starred: !!starred }) });
  const rename = ({ id, name }: WorkspaceFile, next: string) => run("name" + id, patch(id, { name: next }),
    { text: t("drive.desk.renamed", { name: next }), undo: patch(id, { name }) });
  const create = (kind: Kind) => run("new" + kind, async () => {
    const file = await createFile(kind, null, { name: t(describe(kind).title) });
    markFreshFile(file.id);
    window.location.hash = filePath(file);
  });

  // A document opens beside the desk, as it does from Drive; on a phone everything stays in the one window.
  const to = (file: WorkspaceFile) => ({ href: filePath(file), ...(isDocument(file.kind) && file.kind !== "pdf" && !compact && { target: "_blank", rel: "noopener noreferrer" }) });
  const when = (file: WorkspaceFile) => formatWhen(touched(file) || file.modifiedAt, locale);

  /** `bare` is a page whose name and actions stand beside it. */
  const page = (file: WorkspaceFile, { read, tools, bare }: { read?: number; tools?: boolean; bare?: boolean } = {}): ReactNode => {
    const paper = paperOf(file);
    const { name: label } = fileLabel(file);
    const StarIcon = file.starred ? StarFilled : Star;
    const editing = tools && naming === file.id;
    return <article key={file.id} className="dw-page" data-paper={paper} data-editing={editing || undefined}
      style={{ "--dw-tone": paperHue[paper] ?? "var(--wk-mark)" } as CSSProperties}>
      {!editing && <a className="dw-open" {...to(file)} {...(bare ? { tabIndex: -1, "aria-hidden": true } : { "aria-label": t("drive.desk.open", { name: label }), title: label })}/>}
      {!bare && <EditableText value={file.name} label={t("drive.rename")} editing={!!editing} onEdit={on => setNaming(on ? file.id : undefined)} save={text => rename(file, limited(text, NAME_LENGTH))}>
        <h3 className={read ? "dw-name wk-title" : "dw-name wk-head"} data-lines="2" aria-hidden><UserText>{label}</UserText></h3>
      </EditableText>}
      <Paper file={file} read={read}/>
      {!bare && <span className="dw-foot">
        <span className="wk-note">{when(file)}</span>
        {tools && can(file, "canEdit") && !file.source && <button type="button" className="dw-tool" aria-label={t("drive.desk.renameFile", { name: label })} title={t("drive.rename")} onClick={() => setNaming(file.id)}><i><Pencil size={18} aria-hidden/></i></button>}
        <button type="button" className="dw-tool" data-on={file.starred || undefined} aria-pressed={!!file.starred} disabled={busy === "star" + file.id}
          aria-label={t(file.starred ? "drive.desk.unstar" : "drive.desk.star", { name: label })} title={t(file.starred ? "drive.removeFromStarred" : "drive.addToStarred")} onClick={() => void star(file)}><i><StarIcon size={18} aria-hidden/></i></button>
      </span>}
    </article>;
  };

  if (size === "small") {
    const [file] = data.files;
    if (!file) return <Widget compact={compact}>{null}</Widget>;
    const by = data.changed;
    const mine = by ? by.id === me : isMine(file);
    const at = formatWhen(by?.at ?? file.modifiedAt, locale);
    return <Widget compact={compact} className="dw-one">
      <div className="dw-words">
        <a className="wk-title" data-lines="2" {...to(file)}><UserText>{fileLabel(file).name}</UserText></a>
        <p className="wk-text dw-by">{by && !mine && !compact && <PersonChip id={by.id} name={by.name} size={20} avatarOnly/>}
          <span>{by && !mine ? t("drive.desk.changedBy", { name: by.name, when: at }) : t(mine ? "drive.desk.changedByMe" : "drive.desk.changed", { when: at })}</span></p>
        {!compact && <div className="wk-do"><Button size="sm" variant="tonal" {...to(file)}>{t("drive.desk.continue")}</Button></div>}
      </div>
      <div className="dw-side">{page(file, { read: compact ? undefined : 2, bare: true })}</div>
    </Widget>;
  }
  if (size === "large") {
    const shown = data.files.slice(0, data.kinds.length ? compact ? 3 : 6 : compact ? 4 : 7);
    return <Widget compact={compact}>
      <div className="dw-wall" data-count={shown.length}>
        {shown.map((file, index) => page(file, { read: !index && !compact ? 3 : undefined, tools: true }))}
        {data.kinds.length > 0 && <div className="dw-new" role="group" aria-label={t("drive.desk.make")}>
          <span className="wk-note" aria-hidden>{t("drive.new")}</span>
          {data.kinds.map(kind => <button key={kind} type="button" disabled={!!busy} onClick={() => void create(kind)} aria-label={t("drive.desk.makeOne", { kind: describe(kind).label })}>
            {busy === "new" + kind ? <ProgressActivity size={20} className="wk-spin" aria-hidden/> : <ProductIcon kind={kind} size={20}/>}<span className="wk-text">{describe(kind).label}</span></button>)}
        </div>}
      </div>
    </Widget>;
  }
  const shown = data.files.slice(0, compact ? 3 : 5);
  return <Widget compact={compact}>
    <div className="dw-shelf" data-count={shown.length}>{shown.map(file => page(file))}</div>
  </Widget>;
}
