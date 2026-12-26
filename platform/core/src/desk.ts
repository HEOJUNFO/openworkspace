/*
 * The Workbench desk (decision 0141): widgets of the installed apps, arranged by each person. A module declares its
 * widgets in its server manifest, as it declares its settings and events, so that the page, a program and the person's
 * agent choose from the same list. The page's side of the module draws them (`AppManifest.widgets`).
 *
 * The arrangement is an ordered list without coordinates. The page puts each widget in the first free place, so one
 * list serves six columns, four columns and a phone.
 */

/** The sizes a widget can offer, smallest first. */
export const widgetSizes = ["icon", "small", "medium", "large", "xlarge"] as const;
export type WidgetSize = (typeof widgetSizes)[number];

/** `<module>.<name>`, such as `workbench.rhythm`. */
export const WIDGET_ID = /^[a-z][a-z0-9]*\.[a-z][A-Za-z0-9]*$/;

/** One widget, as its module declares it in `ModuleManifest.widgets`. */
export interface WidgetDeclaration {
  /** `<module>.<name>`, the module's id first. Stable: saved arrangements hold it. */
  id: string;
  /** English, for programs. The page says both in the module's messages, `<module>.widget.<name>`. */
  label: string;
  /** What it shows, in one sentence. */
  description: string;
  /** The sizes it has a drawing of its own for. A size that only repeats a smaller one is left out. */
  sizes: readonly WidgetSize[];
  /** The size it has when it is added. One of `sizes`. */
  first: WidgetSize;
  /** Listed apart from the apps' own, such as colleagues' time. */
  general?: true;
}

/** A widget in its place. A desk holds each widget once. */
export interface DeskWidget {
  widget: string;
  size: WidgetSize;
}

/** The most widgets one desk holds. */
export const MAX_DESK_WIDGETS = 40;

/** What a desk stands on. `calm` is the quiet ground of the interface, `own` a picture of the person's; the others are pictures the client ships. */
export const deskBackdrops = ["calm", "alps", "dusk", "fjord", "lake", "peak", "sea", "dunes", "own"] as const;
export type DeskBackdrop = typeof deskBackdrops[number];

/** What a person's own picture can be: a file of theirs in Drive, which stays there. The largest is what Google Meet takes for a background. */
export const deskPictureTypes = ["image/jpeg", "image/png", "image/webp"] as const;
export const MAX_DESK_PICTURE_BYTES = 16 * 1024 * 1024;

/** A desk someone can start from. Taking one is an ordinary change of the desk. */
export interface DeskTemplate {
  id: string;
  /** English, for programs. The page says both in the Workbench's messages, `workbench.template.<id>`. */
  label: string;
  /** Whose day it suits, in one sentence. */
  description: string;
  widgets: DeskWidget[];
}

/** A person's desk, as `workbench.desk.get` answers it. */
export interface Desk {
  /** In the person's order. One whose app is off or gone stays here and is not in `available`. */
  widgets: DeskWidget[];
  /** Read with the desk and given back with a change, so that two windows do not overwrite each other. */
  version: number;
  /** Whether the person has not arranged it yet, or went back to the default. */
  isDefault: boolean;
  backdrop: DeskBackdrop;
  /** The Drive file of the person's own picture. It is remembered while the desk stands on something else. */
  picture?: string;
  /** The version of its content, for a copy kept by the page. Left out when the person cannot read it now: then `own` shows the calm backdrop. */
  pictureVersion?: number;
  /** Whether the cards let a picture behind them shine through, blurred. On until the person turns it off, which then holds for every picture. On the calm backdrop there is nothing to see. */
  glass: boolean;
  /** The widgets that can be on the desk now. */
  available: WidgetDeclaration[];
  /** The desks to start from. The first is the one everyone has until they arrange their own. */
  templates: DeskTemplate[];
}
