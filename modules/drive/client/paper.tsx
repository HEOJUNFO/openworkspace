import { kindById } from "@open-workspace/client-core/apps";
import { useCover } from "@open-workspace/client-core/covers";
import { displayNumber } from "@open-workspace/client-core/localization";
import type { WorkspaceFile } from "@open-workspace/client-core/model";
import { UserText } from "@open-workspace/client-core/text";
import { ProductIcon } from "@open-workspace/client-core/shell";
import { uploadIcon, viewerFor } from "@open-workspace/client-core/uploads";
import { fileTypeOf } from "@open-workspace/core/file-query";
import { Suspense, type ReactNode } from "react";

/*
 * A file as a sheet of paper, for the desk. Its real cover when it has one; otherwise a drawing made from the lines of
 * text the catalog keeps, so that the length of a paragraph, the figures in it and the cells of a table are the file's own.
 * Only where a file has no text yet is the drawing made up, from its id, so that it stays the same.
 */

const WIDE = /[\u1100-\u11ff\u2e80-\u9fff\uac00-\ud7af\uf900-\ufaff\uff00-\uff60]/;
const ems = (text: string) => { let width = 0; for (const letter of text) width += WIDE.test(letter) ? 1 : 0.54; return width; };

/** A small run of numbers between 0 and 1 that belongs to the file. */
function chance(id: string) {
  let state = 0x811c9dc5;
  for (const letter of id) state = Math.imul(state ^ letter.charCodeAt(0), 0x01000193);
  return () => {
    state = Math.imul(state ^ (state >>> 15), 0x2c1b3c6d);
    state = Math.imul(state ^ (state >>> 12), 0x297a2d39);
    return ((state ^= state >>> 15) >>> 0) / 0x100000000;
  };
}

const isHeading = (line: string) => ems(line) < 10 && !/[.?!,:;\u3002\uff1f\uff01\uff0c\uff1a\uff1b]$/.test(line);
const isPoint = (line: string) => !isHeading(line) && ems(line) < 24 && !/[.?!\u3002\uff1f\uff01]$/.test(line);
/** The file's own lines, without the title that stands above them already. */
export function linesOf({ preview, name }: WorkspaceFile) {
  if (!preview || preview.startsWith("data:")) return [];
  const lines = preview.split("\n").filter(line => line.trim());
  return lines[0]?.trim() === name.trim() ? lines.slice(1) : lines;
}
const rowsOf = (file: WorkspaceFile) => linesOf(file).map(line => line.split("\t").map(cell => cell.trim())).filter(row => row.some(Boolean));
const amount = (cell: string) => /^-?[\d,.]+%?$/.test(cell) ? Number(cell.replace(/[,%]/g, "")) : NaN;

/** What a page is drawn as. An upload counts as the kind that opens it. */
export function paperOf(file: WorkspaceFile) {
  const type = fileTypeOf(file);
  if (["doc", "smartdoc", "sheet", "slide", "board", "base", "pdf", "flow", "form", "site", "image"].includes(type)) return type;
  if (file.kind !== "upload") return "other";
  const viewer = viewerFor(file);
  return viewer === "video" || viewer === "audio" ? viewer : viewer === "markdown" || viewer === "text" ? "doc" : "other";
}

const Art = ({ children }: { children: ReactNode }) => <svg className="dw-ink" viewBox="0 0 120 200" preserveAspectRatio="xMidYMin meet">{children}</svg>;
const Bar = ({ x, y, w, h = 2.6, o = 0.15, c }: { x: number; y: number; w: number; h?: number; o?: number; c?: string }) =>
  <rect x={x} y={y - h / 2} width={Math.max(1, w)} height={h} rx={h / 2} opacity={c ? 0.9 : o} fill={c ?? "currentColor"}/>;

const LEFT = 11, FULL = 98, EM = 4;
const curve = (points: readonly (readonly [number, number])[]) => points.map(([x, y], index) => (index ? "L" : "M") + x.toFixed(1) + " " + y.toFixed(1)).join("");

function Prose({ file, tone, callout }: { file: WorkspaceFile; tone: string; callout?: boolean }) {
  const next = chance(file.id);
  const own = linesOf(file);
  const lines = own.length ? own : Array.from({ length: 9 }, (_, index) => index % 3 ? "\u4e00".repeat(Math.round(26 + next() * 40)) + "\u3002" : "\u4e00".repeat(Math.round(4 + next() * 5)));
  // A text that opens on figures shows them as one.
  const counted = !callout && /\d/.test(own[0] ?? "") && own.filter(line => /\d/.test(line)).length > 1;
  // A short text is set larger, so that its page is not left half empty.
  const rows = lines.reduce((sum, line) => sum + (isHeading(line) ? 2 : isPoint(line) ? 1.2 : Math.ceil(ems(line) * EM / FULL) + 0.4), counted ? 6 : 0);
  const airy = Math.min(1.45, Math.max(1, 15 / rows));
  const em = EM * airy;
  const step = 7.4 * (1 + (airy - 1) / 3);
  const drawn: ReactNode[] = [];
  let y = 4;
  lines.forEach((line, index) => {
    if (y > 196) return;
    const key = index * 100;
    if (isHeading(line)) {
      if (index) y += 5;
      drawn.push(<Bar key={key} x={LEFT} y={y} w={Math.min(FULL, ems(line) * 5.4)} h={3.2} o={0.42}/>);
      y += 9.4;
      return;
    }
    if (isPoint(line)) {
      drawn.push(<circle key={key} cx={LEFT + 2.4} cy={y} r={2.2} fill={tone} opacity={0.75}/>, <Bar key={key + 1} x={LEFT + 9} y={y} w={Math.min(FULL - 9, ems(line) * em)}/>);
      y += step + 1.6;
      return;
    }
    const length = ems(line) * em;
    if (callout && !index && own.length > 1) {
      const deep = Math.min(4, Math.ceil(length / (FULL - 24))) * 7.4 + 13;
      drawn.push(<rect key="callout" x={LEFT} y={y - 1} width={FULL} height={deep} rx={5} fill={tone} opacity={0.15}/>, <circle key="dot" cx={LEFT + 9} cy={y + deep / 2 - 1} r={4} fill={tone} opacity={0.6}/>);
      for (let from = 0, at = y + 8; from < length && at < y + deep; from += FULL - 24, at += 7.4) drawn.push(<Bar key={"told" + from} x={LEFT + 18} y={at} w={Math.min(FULL - 24, length - from)} o={0.3}/>);
      y += deep + 11;
      return;
    }
    const marks = [...line.matchAll(/\d[\d.,]*%?/g)].map(match => [ems(line.slice(0, match.index)) * em, ems(match[0]) * em]);
    for (let from = 0; from < length && y < 200; from += FULL) {
      drawn.push(<Bar key={key + from} x={LEFT} y={y} w={Math.min(FULL, length - from)}/>);
      for (const [at, wide] of marks) if (at >= from && at < from + FULL) drawn.push(<Bar key={`${key}${from}m${at}`} x={LEFT + at - from} y={y} w={Math.min(wide, FULL - at + from)} c={tone}/>);
      y += step;
    }
    y += 3.4;
    if (counted && index === 0) {
      const points = Array.from({ length: 6 }, (_, at) => [LEFT + 7 + at * 16.8, y + 31 - at * 3.6 - next() * 8] as const);
      drawn.push(<g key="figure" fill="none" stroke={tone}>
        <rect x={LEFT} y={y} width={FULL} height={38} rx={5} fill={tone} stroke="none" opacity={0.13}/>
        <path d={curve(points)} strokeWidth={2.4} strokeLinecap="round" strokeLinejoin="round"/>
        <circle cx={points[5][0]} cy={points[5][1]} r={3.4} fill={tone} stroke="none"/>
      </g>);
      y += 47;
    }
  });
  return <Art>{drawn}</Art>;
}

function Cells({ file, tone }: { file: WorkspaceFile; tone: string }) {
  const next = chance(file.id);
  const own = rowsOf(file);
  const rows = own.length > 1 ? own : Array.from({ length: 18 }, () => ["\u4e00".repeat(3 + Math.round(next() * 4)), String(Math.round(next() * 90000)), String(Math.round(next() * 90000))]);
  const columns = Math.min(4, Math.max(...rows.map(row => row.filter(Boolean).length)));
  const widths = columns === 4 ? [36, 28, 28, 28] : columns === 3 ? [48, 36, 36] : columns === 2 ? [66, 54] : [120];
  const last = columns - 1;
  // The largest figures of the last column stand out, except a total, which is always the largest.
  const values = rows.map(row => amount(row[last] ?? "")).filter(Number.isFinite).sort((a, b) => b - a);
  const large = values[Math.min(3, values.length - 1)] ?? Infinity;
  return <Art>
    {Array.from({ length: 18 }, (_, row) => <g key={row}>
      <path d={`M0 ${row * 11.6}H120`} stroke="currentColor" strokeWidth={0.5} opacity={0.12}/>
      {widths.map((width, column) => {
        const cell = rows[row]?.[column];
        if (!cell) return null;
        const x = widths.slice(0, column).reduce((sum, each) => sum + each, 0);
        const value = amount(cell);
        const w = Math.min(width - 9, ems(cell) * EM);
        const y = row * 11.6 + 5.9;
        const at = Number.isFinite(value) ? x + width - 5 - w : x + (column ? 5 : 8);
        return <g key={column}>
          {row > 0 && column === last && value >= large && <rect x={at - 4} y={y - 3.6} width={w + 8} height={7.2} rx={3.6} fill={tone} opacity={0.26}/>}
          <Bar x={at} y={y} w={w} h={2.4} o={!row ? 0.5 : column ? 0.24 : 0.34}/>
        </g>;
      })}
    </g>)}
    {widths.slice(1).map((_, column) => <path key={column} d={`M${widths.slice(0, column + 1).reduce((sum, each) => sum + each, 0)} 0V200`} stroke="currentColor" strokeWidth={0.5} opacity={0.12}/>)}
  </Art>;
}

function Deck({ file, tone }: { file: WorkspaceFile; tone: string }) {
  const next = chance(file.id);
  const look = Math.floor(next() * 3);
  if (look === 0) return <Art>{Array.from({ length: 5 }, (_, index) => {
    const height = 20 + index * 7.4 + next() * 9;
    return <rect key={index} x={LEFT + index * 20.6} y={66 - height} width={15.6} height={height} rx={3.4} fill={tone} opacity={index === 4 ? 1 : 0.34}/>;
  })}</Art>;
  if (look === 1) {
    const round = 2 * Math.PI * 19;
    const part = 0.45 + next() * 0.35;
    return <Art><g transform="rotate(-90 34 36)" fill="none" strokeWidth={11}><circle cx={34} cy={36} r={19} stroke={tone} opacity={0.24}/><circle cx={34} cy={36} r={19} stroke={tone} strokeDasharray={`${part * round} ${round}`}/></g>
      {[18, 30, 42, 54].map((y, index) => <Bar key={y} x={69} y={y} w={20 + next() * 20} h={index ? 2.6 : 3.6} o={index ? 0.18 : 0.42}/>)}</Art>;
  }
  const points = Array.from({ length: 7 }, (_, step) => [step * 20, 58 - step * 6.2 - next() * 12] as const);
  return <Art><path d={curve(points) + "L120 200L0 200Z"} fill={tone} opacity={0.2}/><path d={curve(points)} fill="none" stroke={tone} strokeWidth={2.8} strokeLinejoin="round"/>
    <circle cx={points[4][0]} cy={points[4][1]} r={4} fill={tone}/></Art>;
}

const HUES = [4, 2, 5, 1, 3, 0];
const hueOf = (index: number) => `var(--wk-hue-${HUES[index % 6]})`;

function Notes({ file }: { file: WorkspaceFile }) {
  const next = chance(file.id);
  const spots = [[12, 6], [68, 2], [40, 44], [84, 50], [8, 58]];
  return <Art>
    {Array.from({ length: 96 }, (_, index) => <circle key={index} cx={6 + index % 8 * 15.4} cy={6 + Math.floor(index / 8) * 15.4} r={0.8} opacity={0.2} fill="currentColor"/>)}
    <path d="M38 22C56 22 50 20 70 18M34 34C42 44 44 46 50 50M84 30C92 40 92 44 96 52" fill="none" stroke="currentColor" strokeWidth={1.3} opacity={0.32}/>
    {spots.map(([x, y], index) => <g key={index} transform={`rotate(${(next() * 9 - 4.5).toFixed(1)} ${x + 14} ${y + 13})`}>
      <rect x={x} y={y} width={29} height={27} rx={2.4} fill={hueOf(index)} opacity={0.42}/>
      <Bar x={x + 5} y={y + 8} w={12 + next() * 7} o={0.42}/><Bar x={x + 5} y={y + 14} w={9 + next() * 9} o={0.24}/>
    </g>)}
  </Art>;
}

function Records({ file }: { file: WorkspaceFile }) {
  const next = chance(file.id);
  return <Art>{Array.from({ length: 12 }, (_, row) => {
    const y = 6 + row * 14.5;
    return <g key={row}>
      <circle cx={LEFT + 4.4} cy={y} r={4.4} fill={hueOf(row + Math.floor(next() * 3))} opacity={0.5}/>
      <Bar x={LEFT + 14} y={y} w={20 + next() * 18} o={0.34}/>
      <rect x={71} y={y - 4} width={16 + next() * 20} height={8} rx={4} fill={hueOf(Math.floor(next() * 6))} opacity={0.32}/>
      <path d={`M0 ${y + 7.2}H120`} stroke="currentColor" strokeWidth={0.5} opacity={0.12}/>
    </g>;
  })}</Art>;
}

function Steps({ file, tone }: { file: WorkspaceFile; tone: string }) {
  // The preview of a flow names its steps in order.
  const steps = linesOf(file)[0]?.split("\u2192").map(step => step.trim()) ?? [];
  const widths = (steps.length > 1 ? steps : ["12345678", "123456789012", "1234567890"]).slice(0, 5).map(step => Math.min(74, Math.max(30, ems(step) * 5 + 16)));
  return <Art>{widths.map((width, index) => {
    const y = 10 + index * 26;
    return <g key={index}>
      {index > 0 && <path d={`M60 ${y - 17}V${y - 9}`} stroke="currentColor" strokeWidth={1.6} opacity={0.3}/>}
      <rect x={60 - width / 2} y={y - 9} width={width} height={18} rx={9} fill={tone} opacity={index ? 0.18 : 0.85}/>
      {index > 0 && <circle cx={60 - width / 2 + 9} cy={y} r={3.4} fill={tone}/>}
      <rect x={60 - width / 2 + (index ? 16 : 11)} y={y - 1.4} width={width - (index ? 26 : 22)} height={2.8} rx={1.4} fill={index ? "currentColor" : "var(--dw-paper)"} opacity={index ? 0.4 : 0.95}/>
    </g>;
  })}</Art>;
}

function Questions({ file, tone }: { file: WorkspaceFile; tone: string }) {
  const next = chance(file.id);
  return <Art>{[0, 1, 2, 3].map(index => {
    const y = 6 + index * 44;
    const chosen = Math.floor(next() * 3);
    return <g key={index}><Bar x={LEFT} y={y} w={46 + next() * 36} h={3.2} o={0.42}/>
      {[0, 1, 2].map(option => <g key={option}>
        <circle cx={LEFT + 3.6} cy={y + 11 + option * 9.4} r={3} fill={option === chosen ? tone : "none"} stroke={option === chosen ? tone : "currentColor"} strokeOpacity={option === chosen ? 1 : 0.35} strokeWidth={1.2}/>
        <Bar x={LEFT + 11} y={y + 11 + option * 9.4} w={24 + next() * 40}/>
      </g>)}
    </g>;
  })}</Art>;
}

function Web({ file, tone }: { file: WorkspaceFile; tone: string }) {
  const next = chance(file.id);
  return <Art>
    <rect width={120} height={52} fill={tone} opacity={0.2}/><path d={`M0 52L${30 + next() * 20} 26L62 46L${84 + next() * 14} 20L120 44V52Z`} fill={tone} opacity={0.42}/>
    <Bar x={LEFT} y={10} w={40 + next() * 20} h={4} o={0.5}/><Bar x={LEFT} y={18} w={34} o={0.26}/>
    {[0, 1, 2].map(index => <g key={index}><rect x={LEFT + index * 34} y={62} width={30} height={26} rx={3} fill={tone} opacity={0.16}/><Bar x={LEFT + index * 34} y={95} w={16 + next() * 12} o={0.3}/></g>)}
    {[108, 116, 124, 132].map(y => <Bar key={y} x={LEFT} y={y} w={60 + next() * 38}/>)}
  </Art>;
}

const Wave = ({ file, tone }: { file: WorkspaceFile; tone: string }) => {
  const next = chance(file.id);
  return <Art>{Array.from({ length: 17 }, (_, index) => { const height = 8 + next() * 44 * Math.sin((index + 1) / 18 * Math.PI) ; return <rect key={index} x={LEFT + index * 5.8} y={38 - height / 2} width={3} height={height} rx={1.5} fill={tone} opacity={index < 7 ? 1 : 0.35}/>; })}</Art>;
};

/** The hue each kind of paper is drawn in. */
export const paperHue: Record<string, string> = {
  doc: "var(--wk-hue-5)", smartdoc: "var(--wk-hue-1)", sheet: "var(--wk-hue-3)", slide: "var(--wk-hue-4)", pdf: "var(--wk-hue-2)", board: "var(--wk-hue-4)",
  base: "var(--wk-hue-1)", flow: "var(--wk-hue-0)", form: "var(--wk-hue-1)", site: "var(--wk-hue-0)", audio: "var(--wk-hue-2)",
};

function Drawing({ file, paper }: { file: WorkspaceFile; paper: string }) {
  const tone = paperHue[paper] ?? "var(--wk-mark)";
  if (paper === "sheet") return <Cells file={file} tone={tone}/>;
  if (paper === "slide") return <Deck file={file} tone={tone}/>;
  if (paper === "board") return <Notes file={file}/>;
  if (paper === "base") return <Records file={file}/>;
  if (paper === "flow") return <Steps file={file} tone={tone}/>;
  if (paper === "form") return <Questions file={file} tone={tone}/>;
  if (paper === "site") return <Web file={file} tone={tone}/>;
  if (paper === "audio") return <Wave file={file} tone={tone}/>;
  if (paper === "doc" || paper === "smartdoc" || paper === "pdf") return <Prose file={file} tone={tone} callout={paper === "smartdoc"}/>;
  const Icon = file.kind === "upload" ? uploadIcon(file) : undefined;
  return <span className="dw-mark">{Icon ? <Icon size={52}/> : <ProductIcon kind={file.kind} size={52}/>}</span>;
}

/** The first lines themselves, where the page is large enough to read them. */
function Reading({ file, paper, wide }: { file: WorkspaceFile; paper: string; wide: number }) {
  if (paper === "slide") {
    const [title, ...rest] = linesOf(file);
    return <><span className="dw-slide"><b data-lines="2"><UserText>{title}</UserText></b>{rest[0] && <span data-lines="1"><UserText>{rest[0]}</UserText></span>}</span>
      <span className="dw-next"><Deck file={file} tone={paperHue.slide}/></span></>;
  }
  if (paper === "sheet") {
    const rows = rowsOf(file).slice(0, 12);
    const columns = Math.min(wide, Math.max(...rows.map(row => row.filter(Boolean).length)));
    return <table className="dw-table"><tbody>{rows.map((row, index) => <tr key={index}>{Array.from({ length: columns }, (_, column) => {
      const value = amount(row[column] ?? "");
      return <td key={column} data-number={Number.isFinite(value) || undefined}>{Number.isFinite(value) && !row[column].includes("%") ? displayNumber(value) : row[column]}</td>;
    })}</tr>)}</tbody></table>;
  }
  return <div className="dw-prose">{linesOf(file).slice(0, 14).map((line, index) => isHeading(line) ? <b key={index}><UserText>{line}</UserText></b>
    : <span key={index} data-point={isPoint(line) || undefined}><UserText>{line}</UserText></span>)}</div>;
}

/** The body of a page, with its text legible where `read` says how many columns of a table fit. Decoration: the file's name beside it is what a screen reader hears. */
export function Paper({ file, read }: { file: WorkspaceFile; read?: number }) {
  const cover = useCover(file);
  const paper = paperOf(file);
  const kind = kindById(file.kind);
  const readable = read && (["doc", "smartdoc", "pdf", "slide"].includes(paper) ? linesOf(file).length > 0 : paper === "sheet" && rowsOf(file).length > 1);
  const drawn = readable ? <Reading file={file} paper={paper} wide={read}/> : <Drawing file={file} paper={paper}/>;
  const picture = !file.protected && (cover?.url ?? (file.preview?.startsWith("data:image/") ? file.preview : undefined));
  const Saved = file.protected ? undefined : kind?.SavedCover;
  return <span className="dw-art" aria-hidden>
    {picture ? <img src={picture} alt="" draggable={false}/> : Saved ? <Suspense fallback={drawn}><Saved file={file}>{drawn}</Saved></Suspense> : drawn}
  </span>;
}
