import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type RefObject } from "react";
import { gridTarget, PickerCard, PickerSearch, PickerTypes } from "@open-workspace/client-core/files/PickerControls";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayDateFormatter, formatWhen, trashedIds, type WorkspaceFile } from "@open-workspace/client-core/model";
import { Button } from "@open-workspace/client-core/ui/Button";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { routes } from "@open-workspace/core/api";
import { isPresentableKind, presentableKinds, type PresentableKind } from "@open-workspace/core/call-presentation";
import { matchingFiles } from "./presentation-helpers";

const FILES_PER_BATCH = 24;

interface PresentationFilesProps {
  search: RefObject<HTMLInputElement | null>;
  initialTitle?: string;
  selected?: string;
  disabled: boolean;
  onSelect(file?: WorkspaceFile): void;
}

/** Search the presenter's own files. Even a single exact match needs explicit selection. */
export function PresentationFiles({ search, initialTitle, selected, disabled, onSelect }: PresentationFilesProps) {
  const t = useT();
  const list = useRef<HTMLUListElement>(null);
  const locale = useLocale();
  const modified = displayDateFormatter(locale, { dateStyle: "short", timeStyle: "short" });
  const [files, setFiles] = useState<WorkspaceFile[]>();
  const [attempt, setAttempt] = useState(0);
  const [failed, setFailed] = useState(false);
  const [query, setQuery] = useState(initialTitle ?? "");
  const [kind, setKind] = useState<PresentableKind>();
  const matches = useMemo(() => files && matchingFiles(files, query, kind), [files, query, kind]);
  const [drawn, setDrawn] = useState<{ matches: WorkspaceFile[]; count: number }>();
  const count = drawn && drawn.matches === matches ? drawn.count : FILES_PER_BATCH;
  const [cursor, setCursor] = useState<string>();
  const shown = matches?.slice(0, count);
  const reached = shown?.some(file => file.id === cursor) ? cursor : shown?.[0]?.id;
  const duplicates = useMemo(() => {
    const names = new Set<string>(), repeated = new Set<string>();
    for (const file of matches ?? []) {
      if (names.has(file.name)) repeated.add(file.name);
      names.add(file.name);
    }
    return repeated;
  }, [matches]);
  useEffect(() => {
    if (list.current) list.current.scrollTop = 0;
    setCursor(undefined);
  }, [matches]);
  useEffect(() => {
    if (selected && !matches?.some(file => file.id === selected)) onSelect(undefined);
  }, [matches, selected, onSelect]);

  useEffect(() => {
    const controller = new AbortController();
    void fetch(routes.files, { credentials: "same-origin", signal: controller.signal })
      .then(async (res) => {
        if (!res.ok) throw new Error(res.statusText);
        return (await res.json()) as WorkspaceFile[];
      })
      .then((catalog) => {
        if (controller.signal.aborted) return;
        const trashed = trashedIds(catalog);
        setFiles(catalog.filter((file) => !trashed.has(file.id) && isPresentableKind(file.kind))
          .sort((a, b) => (b.modifiedAt ?? 0) - (a.modifiedAt ?? 0)));
      })
      .catch(() => { if (!controller.signal.aborted) setFailed(true); });
    return () => controller.abort();
  }, [attempt]);

  function navigate(event: KeyboardEvent<HTMLButtonElement>, index: number) {
    const grid = list.current;
    if (!grid || !event.key.startsWith("Arrow")) return;
    event.preventDefault();
    const next = gridTarget(grid, event.key, index);
    if (next === undefined) return;
    if (event.key === "ArrowUp" && next < 0) search.current?.focus();
    else grid.children[next]?.querySelector("button")?.focus();
  }

  return <>
    <PickerSearch input={search} label={t("meet.present.search")} query={query} disabled={disabled} onChange={setQuery}
      onDown={() => list.current?.querySelector<HTMLButtonElement>("button:enabled")?.focus()}/>
    <PickerTypes<PresentableKind> types={presentableKinds} label={type => t(`meet.present.kind.${type}`)}
      value={kind} disabled={disabled} onChange={setKind}/>
    {failed && <p className="mc-present-dialog-error" role="alert">{t("meet.present.loadFailed")}
      <Button size="sm" onClick={() => { setFailed(false); setAttempt(value => value + 1); }}>{t("workspace.tryAgain")}</Button>
    </p>}
    {!files && !failed && <LoadingBar label={t("meet.present.loadingFiles")}/>}
    {files && files.length === 0 && <p className="mc-present-dialog-empty" role="status">{t("meet.present.noFiles")}</p>}
    {!!files?.length && !matches?.length && <div className="mc-present-dialog-empty">
      <p role="status">{t("meet.present.noMatch")}</p>
      <Button onClick={() => { setQuery(""); setKind(undefined); search.current?.focus(); }}>{t("workspace.search.clearFilters")}</Button>
    </div>}
    {matches && !!shown?.length && <ul ref={list} className="mc-present-file-list" onScroll={({ currentTarget }) => {
      const { scrollHeight, scrollTop, clientHeight } = currentTarget;
      if (count < matches.length && scrollHeight - scrollTop < clientHeight * 2) {
        setDrawn({ matches, count: count + FILES_PER_BATCH });
      }
    }}>
      {shown.map((file, index) => <li key={file.id} aria-setsize={matches.length} aria-posinset={index + 1}>
        <button type="button" className="fp-card" data-file-id={file.id}
          disabled={disabled} aria-pressed={selected === file.id}
          tabIndex={file.id === reached ? 0 : -1} onFocus={() => setCursor(file.id)}
          onKeyDown={event => navigate(event, index)}
          onClick={() => onSelect(file)}>
          <PickerCard file={file} selected={selected === file.id}>
            {t(`meet.present.kind.${file.kind}`)}
            {duplicates.has(file.name) ? <span>{modified(file.modifiedAt)} · {file.id.slice(-8)}</span>
              : <span title={modified(file.modifiedAt)}>{formatWhen(file.modifiedAt, locale)}</span>}
          </PickerCard>
        </button>
      </li>)}
    </ul>}
  </>;
}
