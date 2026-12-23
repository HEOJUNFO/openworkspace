import { useLayoutEffect, useRef } from "react";
import { useT } from "@open-workspace/client-core/i18n";
import { UserText } from "@open-workspace/client-core/text";
import { PassageLinks } from "@open-workspace/client-core/knowledge";
import { ProductIcon } from "@open-workspace/client-core/shell";
import { ExternalLink, Layers, Link, Lock, X } from "@open-workspace/client-core/ui/icons";
import { externalRecordLocator } from "@open-workspace/core/resource";
import type { ProjectCitationItem, RunSourceCitation } from "@open-workspace/copilot-contracts";
import { sourceKey, sourceName, type SourceOption, type useTurnSources } from "./turn-sources";

type Sources = ReturnType<typeof useTurnSources>;

export function SourceIcon({ option, size = 20 }: { option?: SourceOption; size?: number }) {
  if (option?.app) return <ProductIcon kind={option.app} size={size} menu/>;
  const Icon = option?.selection.kind === "connection" ? Link : option?.icon ?? Layers;
  return <Icon size={size}/>;
}

export function SelectedSources({ sources, disabled }: { sources: Sources; disabled: boolean }) {
  const t = useT();
  const strip = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const row = strip.current;
    if (row && row.scrollHeight > row.clientHeight) row.scrollTop = row.scrollHeight;
  }, [sources.selected.length]);
  if (!sources.selected.length) return null;
  return <div ref={strip} className="cp-selected-sources" role="group" aria-label={t("copilot.source.selected")}>
    {sources.selected.map(selection => {
      const key = sourceKey(selection), option = sources.current(selection);
      const name = option ? sourceName(option) : t(sources.catalog ? "copilot.source.unavailable" : "copilot.loading");
      return <button type="button" className="cp-selected-source" key={key} disabled={disabled}
        title={t("copilot.source.remove", { name })} aria-label={t("copilot.source.remove", { name })} onClick={() => sources.remove(selection)}>
        <SourceIcon option={option} size={16}/><span className="cp-source-name">{name}</span><X size={14}/>
      </button>;
    })}
  </div>;
}

function ProjectSource({ item }: { item: ProjectCitationItem }) {
  const t = useT();
  if (!item.quotes?.length) return <a href={item.href}><UserText>{item.label}</UserText></a>;
  const title = item.communication && item.tag ? t("copilot.source.communication", { tag: item.tag }) : item.label;
  return <div className="cp-source-excerpt">
    <a href={item.href} target="_blank" rel="noopener noreferrer"><UserText>{title}</UserText><ExternalLink size={14} aria-hidden/></a>
    {item.quotes.map((quote, index) => <blockquote key={index}>
      {quote.href && <a href={quote.href} target="_blank" rel="noopener noreferrer">
        <UserText>{quote.author || t("copilot.source.message")}</UserText></a>}
      {quote.before && "…"}<UserText>{quote.text.replace(/\r\n?/g, "\n")}</UserText>{quote.after && "…"}
    </blockquote>)}
  </div>;
}

function ProjectSources({ items, cited }: { items: ProjectCitationItem[]; cited: Set<string> }) {
  const t = useT();
  // The answer can order the verified sources, never supply their text or destinations.
  const primary = items.filter(item => item.tag && cited.has(item.tag)).slice(0, 2);
  const visible = primary.length ? primary : items.slice(0, 2);
  const more = items.filter(item => !visible.includes(item));
  const render = (item: ProjectCitationItem) => <ProjectSource key={item.tag ?? item.href} item={item}/>;
  return <>
    {visible.map(render)}
    {more.length > 0 && <details><summary>{t("copilot.source.more", { count: more.length })}</summary>{more.map(render)}</details>}
  </>;
}

export function SourceCitations({ citations, sources, answer }: {
  citations?: RunSourceCitation[]; sources?: ReadonlyMap<string, SourceOption>; answer: string;
}) {
  const t = useT();
  if (!citations?.length) return null;
  const passages = citations.flatMap(c => c.kind === "workspace" ? [c.passage] : []);
  const outside = citations.filter(c => c.kind === "connection");
  const cited = new Set(Array.from(answer.matchAll(/\[\s*(S\d+)\s*\]/g), match => match[1]));
  return <section className="cp-source-citations" aria-label={t("copilot.source.cited")}><h3>{t("copilot.source.cited")}</h3>
    {citations.filter(c => c.kind === "project").map(c => <div className="cp-project-evidence" key={c.projectId}>
      <a href={"#/projects/p/" + encodeURIComponent(c.projectId)}>{c.title}</a>
      <ProjectSources items={c.items} cited={cited}/>
      {c.reviewReferences?.map(({ document, source }) =>
        <span key={document + "/" + source} className="cp-review-attribution ag-detail">
          <Lock size={14} aria-hidden/>{t("copilot.reference.cited", { document, source })}
        </span>)}
    </div>)}
    {passages.length > 0 && <PassageLinks passages={passages} name={p => sources?.get(sourceKey({ kind: "workspace", type: p.resource.type }))?.name} newTab/>}
    {outside.length > 0 && <ul>{outside.map((c, i) => {
      const href = externalRecordLocator(c.href, true), id = externalRecordLocator(c.recordId);
      const account = sources?.get(sourceKey(c));
      const detail = [account ? sourceName(account) : c.operation, id !== href && id !== c.label ? id : undefined].filter(Boolean).join(" · ");
      return <li key={i}>{href ? <a href={href} target="_blank" rel="noopener noreferrer">{c.label}</a> : <span>{c.label}</span>}
        <small>{detail}</small></li>;
    })}</ul>}
  </section>;
}
