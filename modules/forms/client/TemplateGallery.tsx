import { use, type CSSProperties } from "react";
import type { StarterGallery } from "@open-workspace/core/document-management";
import { kindById } from "@open-workspace/client-core/apps";
import { TemplateRow, useTemplateChoices } from "@open-workspace/client-core/home/templates";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { NewMark } from "@open-workspace/client-core/shell";
import { FORM_KIND, localizeStarter, starterCatalog, templateById } from "@open-workspace/forms-contracts";
import { TemplatePreview } from "./TemplatePreview";

export function TemplateGallery({ busy, gallery, expanded, onBlank, onCreate }: {
  busy: boolean;
  gallery?: StarterGallery;
  expanded: boolean;
  onBlank: () => void;
  onCreate: (id: string, title: string) => void;
}) {
  const t = useT();
  const catalog = use(starterCatalog(useLocale()));
  const made = kindById(FORM_KIND)!;
  const { shown } = useTemplateChoices(made, gallery, undefined, "", "");
  const summary = (choice: typeof shown[number]) => t("forms.gallery.summary", {
    category: choice.label ?? choice.detail, count: templateById(choice.id)!.questions.length,
  });

  if (expanded) return <div className="ph-frame-sheet">
    <TemplateRow made={made} gallery={gallery} expanded busy={busy} caption={summary}
      create={id => {
        if (!id) return onBlank();
        const choice = shown.find(entry => entry.id === id);
        if (choice) onCreate(id, choice.title);
      }}/>
  </div>;

  return <div className="fm-templates fm-featured">
    <button type="button" className="fm-template-card" disabled={busy} onClick={onBlank}>
      <div className="fm-template-preview"><NewMark size={56} /></div>
      <span className="fm-template-title">{t("forms.home.blankForm")}</span>
      <span className="fm-template-sub">{t("forms.home.blankSubtitle")}</span>
    </button>
    {shown.slice(0, 5).map(choice => {
      const tpl = localizeStarter(templateById(choice.id)!, catalog);
      return <button
        key={choice.id}
        type="button"
        className="fm-template-card"
        style={{ "--fm-tpl-bg": tpl.theme.backgroundColor, "--fm-tpl-accent": tpl.theme.accentColor } as CSSProperties}
        disabled={busy}
        onClick={() => onCreate(choice.id, choice.title)}
      >
        <div className="fm-template-preview"><TemplatePreview template={tpl} /></div>
        <span className="fm-template-title">{choice.title}</span>
        <span className="fm-template-sub">{summary(choice)}</span>
      </button>;
    })}
  </div>;
}
