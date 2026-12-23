//! Sends a file to be published into a shared drive, where the drive's approvers let it in. The page's
//! `PublishToDriveModal.tsx`.

use crate::{
    Drive,
    file::File,
    form::{Offer, hint, panel, problem, select},
};
use gpui::{
    AppContext, Context, Div, Entity, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
};
use ows_api::drive::{
    DriveList, DriveListInput, LabelDefinitionList, LabelDefinitionListInput, PublishRequest,
    PublishRequestInput, drive_get::Drive as Target, label_definition_list::Definition,
    publish_list::Submission,
};
use ows_ui::{
    Calls, Loaded, Named, Route, Words, open,
    parts::{column, field, quiet, row, waiting},
};

struct Publishing {
    drive: Entity<Drive>,
    file: File,
    targets: Loaded<Vec<Target>>,
    target: String,
    labels: Vec<Definition>,
    label: String,
    note: Entity<TextareaState>,
    busy: bool,
    problem: Option<SharedString>,
    sent: Option<Submission>,
}

impl Drive {
    pub fn publish(&self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let (drive, file) = (cx.entity(), file.clone());
        let view = cx.new(|cx| Publishing::new(drive, file, window, cx));
        panel(|cx| cx.text("drive.publish.title"), 480., view, window, cx);
    }
}

/// Whether a drive takes files that are sent to be published.
fn takes(target: &Target) -> bool {
    target
        .governance
        .as_ref()
        .is_some_and(|rules| rules.publish_approval.enabled)
}

impl Publishing {
    fn new(drive: Entity<Drive>, file: File, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let say = cx.text("drive.publish.notePlaceholder");
        let note = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(say)
        });
        cx.call::<DriveList>(DriveListInput::default(), |this, answer, _| {
            let answer = answer.map(|mut all| {
                all.retain(|one| takes(one) || one.role.as_deref() == Some("manager"));
                all.sort_by_key(|one| (!takes(one), one.name.to_lowercase()));
                all
            });
            this.targets.take(answer);
            if let Some(first) = this.targets.ready().and_then(|all| all.first()) {
                this.choose(first.id.clone());
            }
        });
        let input = LabelDefinitionListInput {
            include_archived: None,
        };
        cx.read::<LabelDefinitionList>("", input, |this, answer, _| {
            if let Ok(all) = answer {
                this.labels = all;
                this.labels.retain(|one| one.state == "active");
            }
        });
        Self {
            drive,
            file,
            targets: Loaded::Waiting,
            target: String::new(),
            labels: vec![],
            label: String::new(),
            note,
            busy: false,
            problem: None,
            sent: None,
        }
    }

    fn chosen(&self) -> Option<&Target> {
        self.targets
            .ready()?
            .iter()
            .find(|one| one.id == self.target)
    }
    /// Takes a drive, and the label its rules give what is published there.
    fn choose(&mut self, id: String) {
        self.target = id;
        self.label = self
            .chosen()
            .and_then(|one| one.governance.as_ref())
            .and_then(|rules| rules.publish_approval.default_label_id.clone())
            .unwrap_or_default();
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let note = self.note.read(cx).value().trim().to_owned();
        let input = PublishRequestInput {
            source_file_id: self.file.id.clone(),
            target_drive_id: self.target.clone(),
            label_id: (!self.label.is_empty()).then(|| Some(self.label.clone())),
            note: (!note.is_empty()).then_some(note),
            ..Default::default()
        };
        (self.busy, self.problem) = (true, None);
        cx.call::<PublishRequest>(input, |this, answer, cx| {
            this.busy = false;
            match answer {
                Ok(sent) => {
                    this.sent = Some(sent);
                    this.drive.update(cx, |drive, cx| drive.read(cx));
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
        cx.notify();
    }

    fn draw_sent(&self, sent: &Submission, cx: &mut Context<Self>) -> Div {
        let request = sent.request_id.clone();
        let drive = sent.target_drive_name.as_str();
        column()
            .gap(px(12.))
            .child(div().child(cx.text_with(
                "drive.publish.submittedSummary",
                &[
                    ("approved", sent.approved_count.into()),
                    ("required", sent.required_approvals.into()),
                ],
            )))
            .child(quiet(
                cx.text_with("drive.publish.submittedTarget", &[("drive", drive.into())]),
                cx,
            ))
            .child(
                row()
                    .gap(px(8.))
                    .justify_end()
                    .child(
                        Button::new("see-request")
                            .outline()
                            .label(cx.text("drive.publish.viewRequest"))
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                open(Route::of(["requests", &request]), window, cx);
                            })
                            .named("see-request"),
                    )
                    .child(
                        Button::new("done")
                            .primary()
                            .label(cx.text("drive.teamDrives.done"))
                            .on_click(|_, window, cx| window.close_dialog(cx))
                            .named("done"),
                    ),
            )
    }
}

impl Render for Publishing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(sent) = self.sent.clone() {
            return self.draw_sent(&sent, cx);
        }
        let targets = match &self.targets {
            Loaded::Waiting => return column().child(waiting(cx)),
            Loaded::Failed(error) => return column().child(problem(cx.problem(error), cx)),
            Loaded::Ready(targets) => targets,
        };
        let foot = row().gap(px(8.)).justify_end().child(
            Button::new("cancel")
                .outline()
                .label(cx.text("drive.approvals.cancel"))
                .on_click(|_, window, cx| window.close_dialog(cx))
                .named("cancel"),
        );
        if targets.is_empty() {
            return column()
                .gap(px(16.))
                .child(quiet(cx.text("drive.publish.empty"), cx))
                .child(foot);
        }
        let (chosen, labelled) = (cx.entity(), cx.entity());
        let offers = targets
            .iter()
            .map(|one| Offer::new(&*one.id, one.name.clone()))
            .collect();
        let target = select(
            "target",
            &self.target,
            offers,
            self.busy,
            move |id, _, cx| {
                chosen.update(cx, |this, cx| {
                    this.choose(id);
                    cx.notify();
                });
            },
        );
        let mut offers = vec![Offer::new("", cx.text("drive.publish.noLabel"))];
        offers.extend(
            self.labels
                .iter()
                .map(|one| Offer::new(&*one.id, one.name.clone())),
        );
        let label = select(
            "publish-label",
            &self.label,
            offers,
            self.busy,
            move |id, _, cx| {
                labelled.update(cx, |this, cx| {
                    this.label = id;
                    cx.notify();
                });
            },
        );
        let rules = self
            .chosen()
            .and_then(|one| one.governance.as_ref())
            .map(|rules| &rules.publish_approval);
        let mut hints = vec![];
        if let Some(rules) = rules {
            if !rules.enabled {
                hints.push(cx.text("drive.publish.notEnabledHint"));
            }
            let count = rules.required_approvals;
            hints.push(cx.text_with(
                "drive.publish.requiredApprovals",
                &[("count", count.into())],
            ));
            hints.push(cx.text(if rules.lock_on_publish {
                "drive.publish.autoLockOn"
            } else {
                "drive.publish.autoLockOff"
            }));
        }
        let text = cx.text(if self.busy {
            "drive.publish.submitting"
        } else {
            "drive.publish.submit"
        });
        column()
            .gap(px(16.))
            .child(quiet(self.file.name.clone(), cx))
            .child(
                field(
                    cx.text("drive.publish.targetDrive"),
                    row().child(target),
                    cx,
                )
                .children(hints.into_iter().map(|text| hint(text, cx))),
            )
            .when(!self.labels.is_empty(), |form| {
                form.child(field(
                    cx.text("drive.publish.label"),
                    row().child(label),
                    cx,
                ))
            })
            .child(field(
                cx.text("drive.publish.note"),
                div()
                    .relative()
                    .child(Textarea::new(&self.note))
                    .named("note"),
                cx,
            ))
            .children(self.problem.clone().map(|text| problem(text, cx)))
            .child(
                foot.child(
                    Button::new("send")
                        .primary()
                        .label(text)
                        .disabled(self.busy || self.target.is_empty())
                        .on_click(cx.listener(|this, _, _, cx| this.send(cx)))
                        .named("send"),
                ),
            )
    }
}
