import type { DeskBackdrop } from "@open-workspace/core/desk";
import { useLayoutEffect, type CSSProperties, type RefObject } from "react";

const images = import.meta.glob<string>("./backdrops/*.webp", { eager: true, query: "?url&no-inline", import: "default" });
/** Where a backdrop's picture is, if it has one. Only the address is known here: the picture is fetched once it is painted. */
const picture = (backdrop: DeskBackdrop, kind: "" | "-thumb" | "-blur" = ""): string | undefined => images[`./backdrops/${backdrop}${kind}.webp`];

/** What is painted under a desk: the picture, the same one small and blurred for the glass, and how much it is veiled where that is not the usual. */
export interface Scene { url: string; blur: string; style?: CSSProperties }
export const builtIn = (backdrop: DeskBackdrop): Scene | undefined => {
  const [url, blur] = [picture(backdrop), picture(backdrop, "-blur")];
  return url && blur ? { url, blur } : undefined;
};
export const thumbnail = (backdrop: DeskBackdrop) => picture(backdrop, "-thumb");

/** The picture under the desk. It stays while the page scrolls over it, and a veil keeps the words on it readable. */
export function Backdrop({ scene }: { scene?: Scene }) {
  return scene ? <div className="wd-picture" aria-hidden><i style={{ backgroundImage: `url("${scene.url}")` }}/></div> : null;
}

/**
 * A card's own share of the backdrop, blurred. The blur is in the picture, a small one of a few kilobytes, so that a
 * widget is dragged over the desk without anything being blurred again: the picture only stands still under the card.
 */
export function Glass({ scene }: { scene: Scene }) {
  return <span className="wd-glass" aria-hidden><img src={scene.blur} alt="" draggable={false}/></span>;
}

/** Tells the cards where the backdrop is: it does not scroll, and they do. */
export function useGlass(board: RefObject<HTMLElement | null>, on: boolean) {
  useLayoutEffect(() => {
    const element = board.current;
    const scene = element?.closest(".wd")?.querySelector(".wd-picture > i");
    if (!on || !element || !scene) return;
    const fit = () => {
      const [under, over] = [scene.getBoundingClientRect(), element.getBoundingClientRect()];
      const start = getComputedStyle(element).direction === "rtl" ? under.right - over.right : over.left - under.left;
      for (const [name, value] of [["--gw", under.width], ["--gh", under.height], ["--gx", start], ["--gy", over.top - under.top]] as const) element.style.setProperty(name, value + "px");
    };
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(scene);
    observer.observe(element);
    window.addEventListener("scroll", fit, { capture: true, passive: true });
    return () => { observer.disconnect(); window.removeEventListener("scroll", fit, { capture: true }); };
  }, [board, on]);
}
