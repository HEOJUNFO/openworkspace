//! A request while it is written: a new one out of a template, or one that was returned and goes out again. The form
//! stands on the left, and on the right the way it will take, worked out by the server after each change.

use crate::{
    about::About,
    cover::{self, LeaveCover},
    draft::{self, Draft},
    form::{self, Form},
    materials::{self, Materials},
    model::{Preview, Request, RequestCreate, RequestPreview, RequestResubmit, Schema, Template},
    preview,
    project::{self, OfProject},
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, FontWeight, IntoElement,
    Render, Subscription, Window, div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_api::approvals as api;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    parts::{
        chip, column, confirm, failed, field, heading, icon_button, main_head, quiet, row, toast,
        toast_problem, waiting_rows,
    },
    pick::{Chosen, People, Someone},
};
use serde_json::{Value, json};
use std::{rc::Rc, time::Duration};

pub enum Said {
    Sent(Rc<Request>),
    Left,
}

/// What is written: a new request, or one that is there and goes out again under the template it was made with.
enum Of {
    New(Box<Template>),
    Again(Box<Request>),
}

pub struct Paper {
    about: Entity<About>,
    of: Of,
    title: Entity<InputState>,
    form: Entity<Form>,
    cover: Option<Entity<LeaveCover>>,
    materials: Entity<Materials>,
    copy_to: Entity<People>,
    /// The project the request is for, which links it.
    project: Option<Entity<OfProject>>,
    note: Entity<InputState>,
    preview: Loaded<Preview>,
    /// Whether the way that is shown answers what is written now.
    current: bool,
    turn: usize,
    /// Whether the person came back to something they began.
    restored: bool,
    dirty: bool,
    /// Whether the name of the project was offered as the title.
    titled: bool,
    busy: bool,
    _heard: Vec<Subscription>,
}
impl EventEmitter<Said> for Paper {}

impl Paper {
    pub fn new(
        template: Template,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let kept = draft::of(&template, cx);
        let restored = kept.is_some();
        let schema = Schema::of(&template.form(cx));
        let slug = template.slug.clone();
        let mut this = Self::begin(
            Of::New(template.into()),
            schema,
            &slug,
            kept,
            about,
            window,
            cx,
        );
        this.restored = restored;
        this.dirty = restored;
        this
    }
    /// A new request for a project. It is no draft: it rests on what the project links now.
    pub fn of_project(
        template: Template,
        project: String,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let schema = Schema::of(&template.form(cx));
        let slug = template.slug.clone();
        let mut this = Self::begin(
            Of::New(template.into()),
            schema,
            &slug,
            None,
            about,
            window,
            cx,
        );
        let form = this.form.clone();
        let project = cx.new(|cx| OfProject::new(project, form, cx));
        this._heard.push(
            cx.observe_in(&project, window, |this, project, window, cx| {
                // The project's name is offered as soon as it is known, and only where nothing was written.
                if let Some(title) = project.read(cx).title().filter(|_| !this.titled) {
                    this.titled = true;
                    if this.title.read(cx).value().is_empty() {
                        this.title
                            .update(cx, |line, cx| line.set_value(title, window, cx));
                    }
                }
                cx.notify();
            }),
        );
        (this.project, this.cover) = (Some(project), None);
        this
    }
    pub fn again(
        request: Request,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let kept = Draft {
            title: request.title.clone(),
            answers: request.form_values.clone(),
            cover: request.leave_cover.clone(),
            files: request.attachments.clone(),
            requests: request.related_request_ids.clone(),
            copy_to: vec![],
        };
        let schema = request.form_schema.clone().unwrap_or_default();
        let slug = request.template_slug.clone();
        Self::begin(
            Of::Again(Box::new(request)),
            schema,
            &slug,
            Some(kept),
            about,
            window,
            cx,
        )
    }

    fn begin(
        of: Of,
        schema: Schema,
        slug: &str,
        kept: Option<Draft>,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let answers = kept.as_ref().map(|kept| kept.answers.clone());
        let kept = kept.unwrap_or_default();
        let hint = cx.text("approvals.new.customTitlePlaceholder");
        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(hint)
                .default_value(kept.title)
        });
        let covers = schema.leave_dates.is_some();
        let form = cx.new(|cx| Form::new(schema, slug, answers, about.clone(), window, cx));
        let cover =
            covers.then(|| cx.new(|cx| LeaveCover::new(kept.cover, about.clone(), window, cx)));
        let own = match &of {
            Of::New(_) => None,
            Of::Again(request) => Some(request.id.clone()),
        };
        let materials = cx.new(|cx| Materials::new(kept.files, kept.requests, true, own, cx));
        let hint = cx.text("approvals.new.copyToPlaceholder");
        let copied = kept
            .copy_to
            .into_iter()
            .map(|(id, name)| Someone::person(id, name))
            .collect();
        let copy_to = cx.new(|cx| People::new(hint, window, cx).patient().having(copied));
        let hint = cx.text("approvals.detail.resubmitNotePlaceholder");
        let note = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let mut heard = vec![
            cx.subscribe(&title, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.changed(false, cx);
                }
            }),
            cx.subscribe(&form, |this, _, _: &form::Changed, cx| {
                this.changed(true, cx)
            }),
            cx.subscribe(&materials, |this, _, _: &materials::Changed, cx| {
                this.changed(false, cx)
            }),
            cx.subscribe(&copy_to, |this, _, _: &Chosen, cx| this.changed(false, cx)),
        ];
        heard.extend(cover.iter().map(|cover| {
            cx.subscribe(cover, |this, _, _: &cover::Changed, cx| {
                this.changed(false, cx)
            })
        }));
        let mut this = Self {
            about,
            of,
            title,
            form,
            cover,
            materials,
            copy_to,
            project: None,
            titled: false,
            note,
            preview: Loaded::Waiting,
            current: false,
            turn: 0,
            restored: false,
            dirty: false,
            busy: false,
            _heard: heard,
        };
        this.look_ahead(cx);
        this
    }

    /// Keeps what was written, and asks for the way once the person stops for a moment.
    fn changed(&mut self, answers: bool, cx: &mut Context<Self>) {
        self.dirty = true;
        if let (Of::New(template), None) = (&self.of, &self.project) {
            let draft = Draft {
                title: self.title.read(cx).value().to_string(),
                answers: self.form.read(cx).answers().clone(),
                cover: self
                    .cover
                    .as_ref()
                    .and_then(|cover| cover.read(cx).value(cx)),
                files: self.materials.read(cx).files.clone(),
                requests: self.materials.read(cx).requests.clone(),
                copy_to: self
                    .copy_to
                    .read(cx)
                    .chosen()
                    .iter()
                    .map(|one| (one.id.clone(), one.name.to_string()))
                    .collect(),
            };
            draft::keep(template, Some(&draft), cx);
        }
        if answers {
            self.look_ahead(cx);
        }
        cx.notify();
    }
    fn look_ahead(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.current = false;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(180))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.read(cx);
                }
            });
        })
        .detach();
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let turn = self.turn;
        let (template, version) = match &self.of {
            Of::New(template) => (template.id.clone(), None),
            Of::Again(request) => (request.template_id.clone(), request.template_version),
        };
        let said = self.form.read(cx).said();
        let input = api::RequestPreviewInput {
            template_id: template,
            form_values: Some(said.into()),
            template_version: version,
        };
        cx.call::<RequestPreview>(input, move |this, answer, cx| {
            if this.turn != turn {
                return;
            }
            if let Ok(preview) = &answer {
                let (computed, errors) = (
                    preview.computed_values.clone(),
                    preview.field_errors.clone(),
                );
                this.form
                    .update(cx, |form, cx| form.checked(computed, errors, cx));
            }
            this.current = answer.is_ok();
            this.preview = match answer {
                Ok(preview) => Loaded::Ready(preview),
                Err(error) => Loaded::Failed(error),
            };
            cx.notify();
        });
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(preview) = self.preview.ready().filter(|_| self.current && !self.busy) else {
            return;
        };
        let stops = !preview.blocking_errors.is_empty();
        let wrong = self.form.update(cx, |form, cx| form.insist(cx));
        if stops || wrong {
            return;
        }
        self.busy = true;
        self.form.update(cx, |form, _| form.disabled = true);
        cx.notify();
        let title =
            Some(self.title.read(cx).value().trim().to_owned()).filter(|title| !title.is_empty());
        let form_values = self.form.read(cx).said().into();
        let cover = self
            .cover
            .as_ref()
            .and_then(|cover| cover.read(cx).value(cx));
        let leave_cover = cover.map(|cover| api::request_create::LeaveCover {
            delegate_user_id: cover.delegate_user_id,
            template_ids: cover.template_ids,
            transfer_pending: cover.transfer_pending,
        });
        let materials = self.materials.read(cx);
        let related_request_ids = Some(materials.requests.clone());
        // A file that was submitted before keeps the version it was submitted in.
        let attachments = Some(
            materials
                .files
                .iter()
                .map(|file| api::request_create::Attachment {
                    file_id: file.file_id.clone(),
                    name: file.version_number.and(file.name.clone()),
                    version_number: file.version_number,
                })
                .collect(),
        );
        match &self.of {
            Of::New(template) if self.project.is_some() => {
                let input = json!({
                    "templateId": template.id,
                    "title": title,
                    "formValues": form_values,
                    "copyToUserIds": self.copy_to.read(cx).ids(),
                });
                self.send_of_project(input, window, cx);
            }
            Of::New(template) => {
                let input = api::RequestCreateInput {
                    template_id: template.id.clone(),
                    title,
                    leave_cover,
                    form_values,
                    related_request_ids,
                    attachments,
                    copy_to_user_ids: Some(self.copy_to.read(cx).ids()),
                };
                cx.call_in::<RequestCreate>(window, input, Self::took);
            }
            Of::Again(request) => {
                let note = Some(self.note.read(cx).value().trim().to_owned())
                    .filter(|note| !note.is_empty());
                let input = api::RequestResubmitInput {
                    id: request.id.clone(),
                    title: title.or_else(|| Some(request.title.clone())),
                    leave_cover,
                    form_values,
                    related_request_ids,
                    attachments,
                    note,
                };
                cx.call_in::<RequestResubmit>(window, input, Self::took);
            }
        }
    }
    /// Sends it through the project once its files are found to be the ones that were chosen.
    fn send_of_project(&mut self, mut input: Value, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        input["projectId"] = project.read(cx).id.clone().into();
        let look = project.update(cx, |project, cx| {
            project.busy = true;
            cx.notify();
            project.checked()
        });
        cx.work_in(
            window,
            move |api| look(&api),
            move |this, answer, window, cx| {
                project.update(cx, |project, _| project.busy = false);
                let trouble = match answer {
                    Ok(Some(files)) => {
                        input["attachments"] = json!(files);
                        return cx.call_in::<project::Start>(
                            window,
                            input,
                            |this, answer, window, cx| {
                                this.took(answer.map(|started| started.approval), window, cx);
                            },
                        );
                    }
                    Ok(None) => cx.text("approvals.project.changed"),
                    Err(error) => cx.problem(&error),
                };
                this.busy = false;
                this.form.update(cx, |form, _| form.disabled = false);
                toast(trouble, window, cx);
                cx.notify();
            },
        );
    }
    fn took(
        &mut self,
        answer: ows_ui::Answer<Request>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = false;
        self.form.update(cx, |form, _| form.disabled = false);
        match answer {
            Ok(request) => {
                if let Of::New(template) = &self.of {
                    if self.project.is_none() {
                        draft::keep(template, None, cx);
                    }
                    draft::used(&template.id, cx);
                    toast(cx.text("approvals.notice.sent"), window, cx);
                }
                cx.emit(Said::Sent(Rc::new(request)));
            }
            Err(error) => toast_problem(&error, window, cx),
        }
        cx.notify();
    }

    fn discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        confirm(
            cx.text("approvals.chooser.discardConfirm"),
            cx.text("approvals.chooser.discardLead"),
            cx.text("approvals.chooser.discard"),
            true,
            move |window, cx| {
                view.update(cx, |this, cx| {
                    if let Of::New(template) = &this.of {
                        draft::keep(template, None, cx);
                        *this = Self::new((**template).clone(), this.about.clone(), window, cx);
                        cx.notify();
                    }
                });
            },
            window,
            cx,
        );
    }

    fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let title = match &self.of {
            Of::New(template) => template.title(cx),
            Of::Again(request) => request.title.clone(),
        };
        main_head(cx)
            .child(
                icon_button(
                    "leave-paper",
                    "arrow_back",
                    cx.text("approvals.action.cancel"),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Left)))
                .named("leave-paper"),
            )
            .child(div().flex_1().min_w_0().child(heading(title)))
    }
    fn draw_kept(&self, cx: &mut Context<Self>) -> Option<Div> {
        let word = if self.restored {
            "approvals.chooser.restored"
        } else {
            "approvals.chooser.kept"
        };
        let kept = self.project.is_none() && matches!(self.of, Of::New(_));
        (self.dirty && kept).then(|| {
            row()
                .justify_between()
                .child(quiet(cx.text(word), cx))
                .child(
                    Button::new("discard")
                        .ghost()
                        .label(cx.text("approvals.chooser.discard"))
                        .on_click(cx.listener(|this, _, window, cx| this.discard(window, cx)))
                        .named("discard"),
                )
        })
    }
    fn draw_about(&self, cx: &App) -> Option<Div> {
        let Of::New(template) = &self.of else {
            return Some(quiet(cx.text("approvals.detail.resubmitHeading"), cx));
        };
        let category = template
            .published_category
            .as_ref()
            .unwrap_or(&template.category);
        let category = self.about.read(cx).category(category);
        let category = quiet(
            cx.text_with(
                "approvals.categoryLabel",
                &[("name", category.as_str().into())],
            ),
            cx,
        );
        let about = template.about(cx);
        Some(
            column()
                .gap(px(4.))
                .children((!about.is_empty()).then(|| div().child(about)))
                .child(category),
        )
    }
    fn draw_preview(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let version = self.preview.ready().map(|preview| {
            let words = cx.text_with(
                "approvals.versionBadge",
                &[("version", preview.template_version.into())],
            );
            chip(
                words,
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        });
        let body: AnyElement = match &self.preview {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.preview = Loaded::Waiting;
                    this.look_ahead(cx);
                    cx.notify();
                });
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(preview) => div()
                .when(!self.current, |old| old.opacity(0.6))
                .child(preview::draw(preview, cx))
                .into_any_element(),
        };
        column()
            .w(px(320.))
            .flex_none()
            .h_full()
            .border_l_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface_container)
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .px(px(16.))
                    .h(px(44.))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("approvals.preview.title")),
                    )
                    .children(version),
            )
            .child(
                div()
                    .id("way")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(16.))
                    .pb(px(16.))
                    .child(body),
            )
            .relative()
            .named("preview")
    }
}

impl Render for Paper {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let again = matches!(self.of, Of::Again(_));
        let whole = self
            .cover
            .as_ref()
            .is_none_or(|cover| cover.read(cx).is_whole(cx));
        // A form with gaps can be sent: that shows where they are. A way that cannot be found stops it here.
        let stopped = self.preview.ready().is_none_or(|preview| {
            preview.blocking_errors.iter().any(|message| {
                !preview
                    .field_errors
                    .iter()
                    .any(|error| error.message == *message)
            })
        });
        let title = div()
            .relative()
            .child(Input::new(&self.title).disabled(self.busy))
            .named("request-title");
        let copy = (!again).then(|| {
            let people = div()
                .relative()
                .child(self.copy_to.clone())
                .named("copy-to");
            field(cx.text("approvals.new.copyTo"), people, cx)
        });
        let note = again.then(|| {
            let note = div()
                .relative()
                .child(Input::new(&self.note))
                .named("resubmit-note");
            field(cx.text("approvals.detail.resubmitNote"), note, cx)
        });
        let send = if again {
            "approvals.action.resubmit"
        } else {
            "approvals.action.submit"
        };
        // A request of a project rests on what the project links.
        let materials = self.project.is_none().then(|| {
            let heading = cx.text("approvals.materials.heading");
            field(heading, self.materials.clone(), cx)
        });
        let form = column()
            .max_w(px(720.))
            .mx_auto()
            .gap(px(18.))
            .p(px(20.))
            .children(self.draw_kept(cx))
            .children(self.draw_about(cx))
            .child(field(cx.text("approvals.new.customTitle"), title, cx))
            .child(self.form.clone())
            .children(self.cover.clone())
            .children(self.project.clone())
            .children(materials)
            .children(copy)
            .children(note);
        column().size_full().child(self.draw_head(cx)).child(
            row()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .child(div().size_full().overflow_y_scrollbar().child(form))
                                .named("paper"),
                        )
                        .child(
                            row()
                                .flex_none()
                                .gap(px(8.))
                                .px(px(16.))
                                .py(px(10.))
                                .border_t_1()
                                .border_color(paint.outline_variant)
                                .child(
                                    Button::new("send")
                                        .primary()
                                        .label(cx.text(send))
                                        .loading(self.busy)
                                        .disabled(self.busy || !whole || !self.current || stopped)
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.send(window, cx)
                                            }),
                                        )
                                        .named("send"),
                                )
                                .child(
                                    Button::new("cancel-paper")
                                        .outline()
                                        .label(cx.text("approvals.action.cancel"))
                                        .disabled(self.busy)
                                        .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Left)))
                                        .named("cancel-paper"),
                                ),
                        ),
                )
                .child(self.draw_preview(cx)),
        )
    }
}
