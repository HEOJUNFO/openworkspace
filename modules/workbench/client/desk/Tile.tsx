import { WidgetBoundary, widgetSource } from "@open-workspace/client-core/desk";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import type { WidgetSize } from "@open-workspace/core/desk";
import { memo, Suspense, type CSSProperties } from "react";
import { spanOf, type Columns, type Place } from "./layout";

/** Drawn once for its size and place on the page: moving it, or the others, does not draw it again. */
export const WidgetBody = memo(function WidgetBody({ id, size, columns, compact, preview }: {
  id: string; size: WidgetSize; columns: Columns; compact: boolean; preview?: true;
}) {
  const View = widgetSource(id)!.widgets![id].View;
  return <WidgetBoundary size={size}>
    <Suspense fallback={<LoadingBar/>}><View size={size} columns={columns} compact={compact} preview={preview}/></Suspense>
  </WidgetBoundary>;
});

/** The app's color, from which the widget kit takes every ink and tint of the tile. */
export function appColor(id: string) {
  const app = widgetSource(id)!;
  return { "--wk-app": app.widgets![id].color ?? app.color } as CSSProperties;
}

export const spanStyle = ({ x, y, w, h }: Place) => ({ "--x": x, "--y": y, "--w": w, "--h": h }) as CSSProperties;

/** The outline of a size on the grid it will stand on. */
export function Shape({ size, columns }: { size: WidgetSize; columns: Columns }) {
  const [w, h] = spanOf(size, columns);
  return <span className="wd-shape" aria-hidden><i style={{ width: w * 4 + 2, height: h * 3 + 3 }}/></span>;
}
