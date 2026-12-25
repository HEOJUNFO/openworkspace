import { currentSession, sessionScope } from "@open-workspace/client-core/account";
import { routes } from "@open-workspace/core/api";
import { useEffect, useState } from "react";
import type { Scene } from "./Backdrop";
import { soften, tones } from "./own";
import { dropPicture, keepPicture, keptPicture, type Kept } from "./own-store";

/** Wide enough for a large screen; a photograph has several times as many pixels. */
const WIDEST = 2560;
const SMALL = 160;

function drawn(source: ImageBitmap, widest: number) {
  const scale = Math.min(1, widest / Math.max(source.width, source.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(source.width * scale));
  canvas.height = Math.max(1, Math.round(source.height * scale));
  const context = canvas.getContext("2d")!;
  // What is transparent in the file is white, as it is on paper.
  context.fillStyle = "#fff";
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.imageSmoothingQuality = "high";
  context.drawImage(source, 0, 0, canvas.width, canvas.height);
  return { canvas, context };
}

/** Everything the desk paints with, made once in the browser: a smaller picture, a blurred one of a few kilobytes, and its tones. */
async function prepared(source: Blob): Promise<Pick<Kept, "image" | "blur" | "tones">> {
  const bitmap = await createImageBitmap(source);
  try {
    const { canvas } = drawn(bitmap, WIDEST);
    const image = await new Promise<Blob>((resolve, reject) => canvas.toBlob(blob => blob ? resolve(blob) : reject(new Error("The picture could not be drawn.")), "image/jpeg", .86));
    const small = drawn(bitmap, SMALL);
    const pixels = small.context.getImageData(0, 0, small.canvas.width, small.canvas.height);
    soften(pixels.data, pixels.width, pixels.height);
    small.context.putImageData(pixels, 0, 0);
    return { image, blur: small.canvas.toDataURL("image/jpeg", .7), tones: tones(pixels.data) };
  } finally {
    bitmap.close();
  }
}

export type Own = { state: "none" | "loading" | "failed"; scene?: undefined } | { state: "ready"; scene: Scene };
interface Loaded { kept: Kept; scene: Scene }
/** The pictures of this visit, by file and version, for the desk and for the dialog that offers them. */
const loaded = new Map<string, Promise<Loaded>>();
const nothing: Own = { state: "none" }, loading: Own = { state: "loading" }, failed: Own = { state: "failed" };

function load(file: string, version: number): Promise<Loaded> {
  const scope = sessionScope(currentSession());
  const key = JSON.stringify([scope, file, version]);
  let answer = loaded.get(key);
  if (!answer) {
    answer = (async () => {
      let kept = scope && await keptPicture(scope, file, version);
      if (!kept) {
        const response = await fetch(routes.fileContent(encodeURIComponent(file)));
        if (!response.ok) throw new Error(`The picture answered ${response.status}.`);
        kept = { file, version, ...await prepared(await response.blob()) };
      }
      const percent = (share: number) => Math.round(share * 100) + "%";
      const { dark, card } = kept.tones;
      return { kept, scene: { url: URL.createObjectURL(kept.image), blur: kept.blur,
        style: { "--wd-veil-dark": percent(dark), "--wd-card": card.toFixed(2) } as Scene["style"] } };
    })();
    loaded.set(key, answer);
    // One that failed can be tried again; one that worked stays until the page goes.
    answer.catch(() => loaded.delete(key));
  }
  return answer;
}

/**
 * The person's own picture, once it is ready to be painted. `keep` is the desk's own use of it: the device then has it
 * the next time, and gives up one the desk no longer has.
 */
export function useOwn(file: string | undefined, version: number | undefined, keep?: boolean): Own {
  const [own, setOwn] = useState<Own>(nothing);
  useEffect(() => {
    if (file === undefined || version === undefined) {
      setOwn(nothing);
      return;
    }
    let here = true;
    setOwn(loading);
    load(file, version).then(({ kept, scene }) => {
      if (here) setOwn({ state: "ready", scene });
      const scope = sessionScope(currentSession());
      if (keep && here && scope) void keptPicture(scope, file, version).then(before => before ? undefined : keepPicture(scope, kept));
    }, () => {
      if (here) setOwn(failed);
      if (keep) void dropPicture();
    });
    return () => { here = false; };
  }, [file, version, keep]);
  return own;
}
