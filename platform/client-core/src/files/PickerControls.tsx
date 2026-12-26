import { useEffect, useRef, useState, type ReactNode, type RefObject } from "react";
import { CatalogThumbnail, coverMargins } from "../covers";
import { useT } from "../i18n";
import type { WorkspaceFile } from "../model";
import { ProductIcon } from "../shell";
import { UserText } from "../text";
import { Chip } from "../ui/Chip";
import { Check, Search } from "../ui/icons";
import { TextField } from "../ui/TextField";
import "./picker-controls.css";

interface SearchProps {
  input: RefObject<HTMLInputElement | null>;
  label: string;
  query: string;
  disabled?: boolean;
  onChange(value: string): void;
  onDown(): void;
}

export function PickerSearch({ input, label, query, disabled, onChange, onDown }: SearchProps) {
  return <label className="fp-query">
    <Search size={20} aria-hidden/>
    <TextField inputRef={input} type="search" aria-label={label} placeholder={label}
      value={query} disabled={disabled} onChange={event => onChange(event.target.value)}
      onKeyDown={event => {
        if (event.nativeEvent.isComposing) return;
        if (event.key === "Escape" && query) {
          event.stopPropagation();
          onChange("");
        }
        if (event.key === "ArrowDown") {
          event.preventDefault();
          onDown();
        }
      }}/>
  </label>;
}

interface TypeProps<T extends string> {
  types: readonly T[];
  label(type: T): string;
  value?: T;
  disabled?: boolean;
  onChange(type?: T): void;
}

export function PickerTypes<T extends string>({ types, label, value, disabled, onChange }: TypeProps<T>) {
  const t = useT();
  return <div className="fp-types" role="group" aria-label={t("workspace.search.fileType")}>
    <Chip selected={!value} disabled={disabled} onClick={() => onChange(undefined)}>{t("workspace.search.anyType")}</Chip>
    {types.map(type => <Chip key={type} selected={type === value} disabled={disabled}
      onClick={() => onChange(type === value ? undefined : type)}>{label(type)}</Chip>)}
  </div>;
}

/** Read the rendered columns so a resize or RTL layout also changes arrow navigation. */
export function gridTarget(grid: HTMLElement, key: string, index: number) {
  const { gridTemplateColumns, direction } = getComputedStyle(grid);
  const columns = gridTemplateColumns.split(" ").length;
  const right = direction === "rtl" ? -1 : 1;
  switch (key) {
    case "ArrowRight": return index + right;
    case "ArrowLeft": return index - right;
    case "ArrowDown": return index + columns;
    case "ArrowUp": return index - columns;
  }
}

// Do not enqueue the entire catalog for rendering when the picker opens.
function PickerCover({ file, fallback }: { file: WorkspaceFile; fallback?: ReactNode }) {
  const frame = useRef<HTMLSpanElement>(null);
  const [visible, setVisible] = useState(false);
  useEffect(() => {
    const observer = new IntersectionObserver(entries => {
      if (!entries.some(entry => entry.isIntersecting)) return;
      observer.disconnect();
      setVisible(true);
    });
    observer.observe(frame.current!);
    return () => observer.disconnect();
  }, []);
  return <span ref={frame} className="fp-cover" data-padded={coverMargins(file)} aria-hidden>
    {visible && <CatalogThumbnail file={file}>
      <span className="file-cover-icon">{fallback ?? <ProductIcon kind={file.kind} size={40}/>}</span>
    </CatalogThumbnail>}
  </span>;
}

interface CardProps {
  file: WorkspaceFile;
  selected: boolean;
  icon?: ReactNode;
  fallback?: ReactNode;
  children: ReactNode;
}

/** The owning list supplies the interactive element and its selection semantics. */
export function PickerCard({ file, selected, icon, fallback, children }: CardProps) {
  return <>
    <span className="fp-card-name" title={file.name}>
      {icon ?? <ProductIcon kind={file.kind} size={20}/>}<UserText>{file.name}</UserText>
      {selected && <span className="fp-card-check" aria-hidden><Check size={16}/></span>}
    </span>
    <PickerCover file={file} fallback={fallback}/>
    <small>{children}</small>
  </>;
}
