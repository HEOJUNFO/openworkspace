import assert from "node:assert/strict";
import { test } from "node:test";
import {
  matchingFiles, cellAddress, columnToLetters, intersectFollowerCapabilities, openInEditorHash,
  presenterSheetPosition, presenterSlideNumber,
} from "./presentation-helpers.ts";

import { lectureFileTitle, lecturePhrases, presentableKinds } from "@open-workspace/core/call-presentation";
import { interfaceLanguages } from "@open-workspace/core/localization";
import messages from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

async function meetCatalog(tag: string): Promise<Record<string, string>> {
  if (tag === "en-US") return messages;
  if (tag === "zh-CN") return chinese;
  return (await import(`./locales/${tag}.ts`)).default;
}

test("every Meet voice hint matches the actual commands and preserves file names", async () => {
  for (const { tag } of interfaceLanguages) {
    const catalog = await meetCatalog(tag);
    const hint = catalog["meet.present.voiceHint"];
    const { present, pauseLecture, resumeLecture } = lecturePhrases[tag];
    const example = tag === "zh-CN" ? "季度规划" : "Q4 Brief";
    assert.ok(hint.includes(present.replace("{file}", example)), tag);
    assert.ok(hint.includes(pauseLecture), tag);
    assert.ok(hint.includes(resumeLecture), tag);
    const title = "Microsoft OpenAI Ｑ４ – Équipe.xlsx";
    const command = present.replace("{file}", title);
    assert.equal(lectureFileTitle(command), title, tag);
    assert.equal(lectureFileTitle("Why " + command + "?"), undefined, tag);
    assert.equal(lectureFileTitle(present.replace("{file}", "")), undefined, tag);
  }
});

test("a named lecture filters locally, ranks exact names first and keeps ambiguous matches", () => {
  assert.equal(lectureFileTitle("打开《季度规划》并开始演讲。"), "季度规划");
  assert.equal(lectureFileTitle("please open Q4 Brief and start the lecture"), "Q4 Brief");
  assert.equal(lectureFileTitle("present Q4 Brief"), "Q4 Brief");
  assert.equal(lectureFileTitle("start lecture"), undefined);
  assert.equal(lectureFileTitle("why did you present Q4 Brief?"), undefined);
  const files = [
    { kind: "slide", name: "Q4 Brief draft" }, { kind: "doc", name: "Q4-Brief" },
    { kind: "slide", name: "Q3 Brief" }, { kind: "slide", name: "Q4 Brief" },
  ];
  assert.deepEqual(matchingFiles(files, "Ｑ４ brief"), [files[1], files[3], files[0]]);
  assert.deepEqual(matchingFiles(files, "Ｑ４ brief", "slide"), [files[3], files[0]]);
  assert.deepEqual(matchingFiles(files, "", "slide"), [files[0], files[2], files[3]]);
  assert.deepEqual(matchingFiles(files, "Q3", "doc"), []);
  assert.deepEqual(matchingFiles(files, "Q5"), []);
});

test("the presentation picker labels every file type and confirmation in every language", async () => {
  for (const { tag } of interfaceLanguages) {
    const catalog = await meetCatalog(tag);
    for (const kind of presentableKinds) {
      assert.ok(catalog[`meet.present.kind.${kind}`]?.trim(), `${tag} ${kind}`);
    }
    assert.ok(catalog["meet.present.startPresenting"]?.trim(), tag);
    assert.ok(catalog["meet.present.loadFailed"]?.trim(), tag);
    assert.ok(catalog["meet.present.takeoverNote"]?.includes("{name}"), tag);
  }
});

test("columnToLetters and cellAddress format A1 spreadsheet coordinates", () => {
  assert.equal(columnToLetters(0), "A");
  assert.equal(columnToLetters(2), "C");
  assert.equal(columnToLetters(25), "Z");
  assert.equal(columnToLetters(26), "AA");
  assert.equal(columnToLetters(27), "AB");
  assert.equal(cellAddress(0, 0), "A1");
  assert.equal(cellAddress(11, 2), "C12");
});

test("presenterSlideNumber, presenterSheetPosition and openInEditorHash derive live position and deep links", () => {
  const slideView = {
    operations: {
      "slide.operation.set-active-slide": { id: "slide.operation.set-active-slide", params: { unitId: "d1", subUnitId: "s-2" } },
    },
    revision: 2,
    updatedAt: 100,
  };
  const deck = {
    slides: [
      { id: "s-1", index: 0, title: "Intro", speakerNotes: "" },
      { id: "s-2", index: 1, title: "Budget", speakerNotes: "" },
    ],
    activeId: "s-1",
    activeIndex: 0,
  };
  assert.equal(presenterSlideNumber(slideView, deck), 2);
  assert.equal(openInEditorHash("d1", "slide", slideView), "#/file/d1?slide=s-2");

  const sheetScrollView = {
    operations: {
      "sheet.operation.set-worksheet-active": { id: "sheet.operation.set-worksheet-active", params: { unitId: "sh1", subUnitId: "tab-2" } },
      "sheet.operation.set-scroll": {
        id: "sheet.operation.set-scroll",
        params: { unitId: "sh1", sheetId: "tab-2", offsetX: 0, offsetY: 0, sheetViewStartRow: 11, sheetViewStartColumn: 2 },
      },
    },
    revision: 3,
    updatedAt: 200,
  };
  assert.deepEqual(presenterSheetPosition(sheetScrollView), { cell: "C12", range: "C12", sheetId: "tab-2" });
  assert.equal(openInEditorHash("sh1", "sheet", sheetScrollView), "#/file/sh1?range=C12&sheet=tab-2");

  const sheetRangeView = {
    operations: {
      "sheet.operation.scroll-to-range": {
        id: "sheet.operation.scroll-to-range",
        params: { unitId: "sh1", range: { startRow: 1, startColumn: 1, endRow: 3, endColumn: 3 } },
      },
    },
    revision: 4,
    updatedAt: 300,
  };
  assert.deepEqual(presenterSheetPosition(sheetRangeView), { cell: "B2", range: "B2:D4" });
  assert.equal(openInEditorHash("sh1", "sheet", sheetRangeView), "#/file/sh1?range=B2%3AD4");
  assert.equal(openInEditorHash("doc1", "doc", undefined), "#/file/doc1");
});

test("intersectFollowerCapabilities enforces temporary lockdown and intersects own Drive rights with view-only overrides", () => {
  const temp = intersectFollowerCapabilities({
    access: "temporary", role: "viewer", canEdit: false, canComment: false,
    canCopy: false, canPrint: false, canDownload: false, canViewHistory: false, viewOnlyReason: "temporary",
  });
  assert.equal(temp.canRead, true);
  assert.equal(temp.canEdit, false);
  assert.equal(temp.canCopy, false);
  assert.equal(temp.canPrint, false);
  assert.equal(temp.canDownload, false);

  const ownEditorForcedViewOnly = intersectFollowerCapabilities(
    {
      access: "own", role: "editor", canEdit: false, canComment: false,
      canCopy: true, canPrint: true, canDownload: true, canViewHistory: true, viewOnlyReason: "presenter",
    },
    {
      canRead: true, canEdit: true, canComment: true, canCreateChild: true,
      canMove: false, canTrash: false, canDelete: false, canSeeAccess: true, canShare: true, canManageAccess: false,
      canCopy: true, canDuplicate: true, canPrint: false, canDownload: true, canExport: true, canReadHistory: true,
    },
  );
  assert.equal(ownEditorForcedViewOnly.canEdit, false);
  assert.equal(ownEditorForcedViewOnly.canComment, false);
  assert.equal(ownEditorForcedViewOnly.canCopy, true);
  assert.equal(ownEditorForcedViewOnly.canPrint, false, "never raises Drive capability");
  assert.equal(ownEditorForcedViewOnly.canDownload, true);
});
