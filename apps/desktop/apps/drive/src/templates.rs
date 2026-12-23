//! The templates the organization published: one makes a new file where the person is. The page's
//! `OrgTemplatesModal.tsx`.

use crate::{Drive, file::look};
use gpui::{
    AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use ows_api::{
    drive::PolicyCreationGetOutput as Creation,
    office::{
        TemplateOrgList, TemplateOrgListInput, TemplateOrgUse, TemplateOrgUseInput,
        template_org_list::Org as Template,
    },
};
use ows_ui::{
    Calls, Loaded, Named, Route, Words,
    fields::{panel, problem},
    open,
    parts::{column, failed, quiet, row, symbol, waiting_rows},
};

struct Templates {
    drive: Entity<Drive>,
    folder: Option<String>,
    creation: Option<Creation>,
    known: Loaded<Vec<Template>>,
    busy: bool,
    problem: Option<SharedString>,
}

impl Drive {
    pub fn choose_template(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let drive = cx.entity();
        let folder = self.folder().map(|folder| folder.id.clone());
        let creation = self.creation.ready().cloned();
        let view = cx.new(|cx| {
            let mut this = Templates {
                drive,
                folder,
                creation,
                known: Loaded::Waiting,
                busy: false,
                problem: None,
            };
            this.read(cx);
            this
        });
        panel(
            |cx| cx.text("drive.orgTemplates.title"),
            560.,
            view,
            window,
            cx,
        );
    }
}

impl Templates {
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<TemplateOrgList>("", TemplateOrgListInput::default(), |this, answer, _| {
            this.known.take(answer);
        });
    }

    /// Why no file of a kind may be made, where the organization forbids it.
    fn refusal(&self, kind: &str) -> Option<String> {
        let creation = self.creation.as_ref()?;
        if !creation.allow_file_creation {
            return Some(creation.reason.clone().unwrap_or_default());
        }
        creation.disabled_kinds.get(kind).cloned()
    }

    fn make(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = TemplateOrgUseInput {
            id,
            folder: self.folder.clone().map(Some),
            ..Default::default()
        };
        (self.busy, self.problem) = (true, None);
        cx.call_in::<TemplateOrgUse>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(file) => {
                    this.drive.update(cx, |drive, cx| drive.read(cx));
                    window.close_dialog(cx);
                    open(Route::of(["file", &file.id]), window, cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        cx.notify();
    }

    fn draw(&self, template: &Template, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (icon, color) = look(&template.kind);
        let kind = cx.text(&format!("drive.kind.{}", template.kind));
        let mut about = vec![kind.to_string(), template.category.clone()];
        about.extend(match (&template.department_name, &template.scope) {
            (Some(name), Some(_)) => Some(name.clone()),
            (None, Some(scope)) => Some(cx.text(&format!("drive.template.{scope}")).to_string()),
            _ => None,
        });
        about.retain(|part| !part.is_empty());
        let refusal = self.refusal(&template.kind);
        let id = template.id.clone();
        row()
            .items_start()
            .gap(px(12.))
            .py(px(8.))
            .child(symbol(icon).size(px(22.)).text_color(color))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(template.title.clone()))
                    .child(quiet(about.join(" \u{b7} "), cx))
                    .children((!template.description.is_empty()).then(|| {
                        div()
                            .line_clamp(2)
                            .child(quiet(template.description.clone(), cx))
                    }))
                    .children(refusal.clone().map(|reason| quiet(reason, cx))),
            )
            .child(
                Button::new(SharedString::from(format!("use {id}")))
                    .primary()
                    .small()
                    .label(cx.text("drive.orgTemplates.use"))
                    .disabled(self.busy || refusal.is_some())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.make(id.clone(), window, cx);
                    }))
                    .named(format!("use {}", template.title)),
            )
    }
}

impl Render for Templates {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = match &self.known {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(known) if known.is_empty() => {
                quiet(cx.text("drive.orgTemplates.empty"), cx)
                    .named("no-templates")
                    .into_any_element()
            }
            Loaded::Ready(known) => {
                let lines: Vec<_> = known.iter().map(|one| self.draw(one, cx)).collect();
                column().children(lines).into_any_element()
            }
        };
        column()
            .gap(px(10.))
            .min_h(px(120.))
            .children(self.problem.clone().map(|text| problem(text, cx)))
            .child(list)
    }
}
