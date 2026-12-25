import { widgetSource, widgetText } from "@open-workspace/client-core/desk";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { FilePicker } from "@open-workspace/client-core/files/FilePicker";
import { translateText, useLocale, useT } from "@open-workspace/client-core/i18n";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Dialog } from "@open-workspace/client-core/ui/Dialog";
import { ImagePlus } from "@open-workspace/client-core/ui/icons";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Switch } from "@open-workspace/client-core/ui/Switch";
import { deskBackdrops, deskPictureTypes, MAX_DESK_PICTURE_BYTES, type DeskBackdrop, type DeskTemplate, type DeskWidget, type WidgetDeclaration } from "@open-workspace/core/desk";
import { contentRevision } from "@open-workspace/core/files";
import { useLayoutEffect, useState, type CSSProperties } from "react";
import { Backdrop, builtIn, Glass, thumbnail } from "./Backdrop";
import { place, type Columns } from "./layout";
import { appColor, spanStyle, WidgetBody } from "./Tile";
import type { DeskLook } from "./useDesk";
import type { Grid } from "./useDrag";
import { useOwn } from "./useOwn";

export const same = (left: readonly DeskWidget[], right: readonly DeskWidget[]) => left.length === right.length && left.every(({ widget, size }, index) => widget === right[index].widget && size === right[index].size);

/** The arrangement as a small plan: every widget in its place, by its app's color and icon. */
function Plan({ widgets, columns }: { widgets: DeskWidget[]; columns: Columns }) {
  const { places, rows } = place(widgets, columns);
  return <span className="wd-plan" aria-hidden style={{ gridTemplate: `repeat(${rows}, 1fr) / repeat(${columns}, 1fr)`, aspectRatio: `${columns * 20} / ${rows * 11}` }}>
    {widgets.map(({ widget }) => {
      const { x, y, w, h } = places.get(widget)!;
      const app = widgetSource(widget)!;
      const Icon = app.widgets![widget].icon ?? app.icon;
      return <i key={widget} style={{ ...appColor(widget), gridArea: `${y + 1} / ${x + 1} / span ${h} / span ${w}` }}><Icon size={14}/></i>;
    })}
  </span>;
}

/** The desks to start from and what a desk can stand on, seen on a whole desk of sample content before either is taken. */
export function Looks({ now, templates, known, grid, close, choose }: {
  now: DeskLook; templates: DeskTemplate[]; known: ReadonlyMap<string, WidgetDeclaration>; grid: Grid & { compact: boolean };
  close(): void; choose(look: Omit<DeskLook, "widgets"> & { template?: DeskTemplate }): void;
}) {
  const t = useT();
  const locale = useLocale();
  // A widget whose app is off is not promised.
  const offers = templates.map(template => ({ template, widgets: template.widgets.filter(({ widget }) => known.has(widget)) })).filter(({ widgets }) => widgets.length);
  const present = offers.find(({ widgets }) => same(widgets, now.widgets));
  const [chosen, setChosen] = useState<string>(present?.template.id ?? "mine");
  // A picture that cannot be read any more is not offered: the desk looks clean, and so does its choice here.
  const [picked, setPicked] = useState(now.pictureVersion === undefined ? undefined : { picture: now.picture!, pictureVersion: now.pictureVersion });
  const [backdrop, setBackdrop] = useState(now.backdrop === "own" && !picked ? "calm" : now.backdrop);
  const [picking, setPicking] = useState(false);
  const [refusal, setRefusal] = useState<"tooLarge">();
  const own = useOwn(picked?.picture, picked?.pictureVersion);
  const [glass, setGlass] = useState(now.glass);
  const offer = offers.find(({ template }) => template.id === chosen);
  const widgets = offer?.widgets ?? now.widgets;
  const [stage, setStage] = useState<HTMLElement | null>(null);
  const [room, setRoom] = useState<[number, number]>();
  useLayoutEffect(() => {
    if (!stage) return;
    const observer = new ResizeObserver(() => setRoom([stage.clientWidth, stage.clientHeight]));
    observer.observe(stage);
    return () => observer.disconnect();
  }, [stage]);
  const { compact } = grid;
  const pad = compact ? 12 : 24;
  const columns: Columns = compact ? 4 : 6;
  const width = compact ? 366 : 1236;
  const gap = compact ? 10 : 14;
  const { places, rows } = place(widgets, columns);
  const row = compact ? (width - 3 * gap) / 4 : 92;
  const height = rows * (row + gap) - gap;
  // Wide enough to be read, and cut at the foot like any page that goes on.
  const scale = room ? Math.min((room[0] - 2 * pad) / width, 1) : 1;
  const name = (id: string, field: "label" | "description", text: string) => translateText(`workbench.template.${id}.${field}`, text, locale);
  const label = offer ? name(offer.template.id, "label", offer.template.label) : t("workbench.desk.mine");
  // Only another one takes the place of the desk: what is hidden while its app is off has no place in a template.
  const other = offer === present ? undefined : offer?.template;
  const unchanged = backdrop === now.backdrop && (backdrop !== "own" || picked?.picture === now.picture) && glass === now.glass && !other;
  const mine = backdrop === "own";
  const scene = mine ? own.scene : builtIn(backdrop);
  const problem = refusal ?? (mine && own.state === "failed" ? "unreadable" : undefined);
  const tile = (each: DeskBackdrop) => <label key={each} title={t(`workbench.backdrop.${each}`)}>
    <input type="radio" name="wd-backdrop" checked={backdrop === each} onChange={() => { setBackdrop(each); setRefusal(undefined); }} aria-label={t(`workbench.backdrop.${each}`)}/>
    <i style={each === "calm" ? undefined : { backgroundImage: `url("${each === "own" ? own.scene?.url ?? "" : thumbnail(each)}")` }}/>
  </label>;
  return <Dialog open onOpenChange={open => { if (!open) close(); }} className="wd-looks" title={t("workbench.desk.looks")} closeLabel={t("workspace.close")}
    actions={<Button variant="filled" disabled={unchanged || mine && !scene} onClick={() => choose({ template: other, backdrop, ...picked, glass })}>{t(unchanged ? "workbench.desk.inUse" : "workbench.desk.use")}</Button>}>
    <fieldset className="wd-templates">
      <legend>{t("workbench.desk.templates")}</legend>
      {!present && <label className="wd-template">
        <input type="radio" name="wd-template" checked={chosen === "mine"} onChange={() => setChosen("mine")}/>
        <Plan widgets={now.widgets} columns={6}/><span><b>{t("workbench.desk.mine")}</b><small>{t("workbench.desk.mineText")}</small></span>
      </label>}
      {offers.map(({ template, widgets }) => <label key={template.id} className="wd-template">
        <input type="radio" name="wd-template" checked={chosen === template.id} onChange={() => setChosen(template.id)}/>
        <Plan widgets={widgets} columns={6}/><span><b>{name(template.id, "label", template.label)}</b><small>{name(template.id, "description", template.description)}</small></span>
      </label>)}
    </fieldset>
    <div className="wd-look">
      <div ref={setStage} className="wd-scene" data-picture={scene ? "" : undefined} style={scene?.style} role="img"
        aria-label={t("workbench.desk.preview", { template: label, widgets: widgets.map(({ widget }) => widgetText(known.get(widget)!, "label", locale)).join(", ") })}>
        {mine && own.state === "loading" && <LoadingBar placement="overlay" label={t("workbench.desk.pictureLoading")}/>}
        <Backdrop scene={scene}/>
        {room && <div key={chosen} className="wd-model" inert style={{ width: width * scale, height: height * scale }}>
          <div className="wd-board" data-compact={compact || undefined} data-picture={scene ? "" : undefined}
            style={{ "--columns": columns, "--rows": rows, "--gap": gap + "px", width, scale,
              "--gw": room[0] / scale + "px", "--gh": room[1] / scale + "px", "--gx": pad / scale + "px", "--gy": pad / scale + "px" } as CSSProperties}>
            {widgets.map(({ widget, size }) => <div key={widget} className="wd-tile" data-size={size} style={{ ...appColor(widget), ...spanStyle(places.get(widget)!) }}>
              <div className="wd-body">{scene && glass && <Glass scene={scene}/>}<WidgetBody id={widget} size={size} columns={columns} compact={compact} preview/></div>
            </div>)}
          </div>
        </div>}
      </div>
      <fieldset className="wd-backdrops">
        <legend>{t("workbench.desk.backdrop")}</legend>
        {tile("calm")}
        {own.state !== "none" && tile("own")}
        <button type="button" className="wd-pick" onClick={() => setPicking(true)}><ImagePlus size={20} aria-hidden/>{t("workbench.desk.pick")}</button>
        {deskBackdrops.filter(each => each !== "calm" && each !== "own").map(tile)}
      </fieldset>
      {problem && <p className="wd-problem" role="alert">{t(`workbench.desk.${problem}`)}</p>}
      <Switch className="wd-frost" checked={glass && !!scene} disabled={!scene} onCheckedChange={setGlass} label={<span>{t("workbench.desk.glass")}<small>{t(scene ? "workbench.desk.glassText" : "workbench.desk.glassNone")}</small></span>}/>
      {picking && <FilePicker title={t("workbench.desk.pickTitle")} kinds={["upload"]} mediaTypes={deskPictureTypes}
        uploadFolder={async () => (await callCapability<{ folder: string }>("workbench.upload.prepare", {})).folder}
        onClose={() => setPicking(false)} onPick={({ files: [file] }) => {
          setPicking(false);
          if ((file.size ?? 0) > MAX_DESK_PICTURE_BYTES) return setRefusal("tooLarge");
          setRefusal(undefined);
          setPicked({ picture: file.id, pictureVersion: contentRevision(file) });
          setBackdrop("own");
        }}/>}
    </div>
  </Dialog>;
}
