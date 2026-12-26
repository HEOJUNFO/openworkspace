import type { Surface } from "./board-surface.ts";
import type { BoardTexts } from "./board-texts.ts";
import { sailboat, blackbox, climb, interviews, festival } from "./board-workshops.ts";
import { radial, relay, fishbone, branching, branches } from "./board-maps.ts";
import { businessmodel, quadrant, outcomes, usecases, delivery } from "./board-planning.ts";
import { journey, moodboard, wireframes, monsters, chapters } from "./board-studio.ts";

const layouts: Record<keyof BoardTexts, [string, (s: Surface, text: BoardTexts) => void | Promise<void>]> = {
  sailboat: ["#e4f4f3", sailboat],
  blackbox: ["#1b1d21", blackbox],
  climb: ["#faf5ed", climb],
  interviews: ["#eff2f7", interviews],
  festival: ["#f8f5f2", festival],
  radial: ["#fff4e8", radial],
  relay: ["#f8f8fd", relay],
  fishbone: ["#f6f7fa", fishbone],
  branching: ["#f6f5fc", branching],
  branches: ["#fff4e6", branches],
  businessmodel: ["#fffefa", businessmodel],
  quadrant: ["#f7f5fc", quadrant],
  outcomes: ["#fff1db", outcomes],
  usecases: ["#f9f8ed", usecases],
  delivery: ["#eef9f0", delivery],
  journey: ["#191b22", journey],
  moodboard: ["#f3f0e9", moodboard],
  wireframes: ["#e3e8ef", wireframes],
  monsters: ["#ffe294", monsters],
  chapters: ["#fbf8f3", chapters],
};

function isLayout(id: string): id is keyof BoardTexts {
  return Object.hasOwn(layouts, id);
}

export async function populateBoard(id: string, text: BoardTexts, create: (name: string, background: string) => Surface) {
  if (!isLayout(id)) return;
  const [background, draw] = layouts[id];
  await draw(create(text[id].page, background), text);
}
