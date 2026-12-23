//! Publishing a form: who may fill it in, its address, and closing it again. Departments and roles are chosen in the
//! form's own dialog in the page, which finds them; what was chosen there is kept here.

use crate::{Forms, link_of, named_button, place};
use gpui::{
    AnyElement, AppContext, ClipboardItem, Context, Entity, IntoElement, ParentElement, Render,
    Styled, Window, div, px,
};
use gpui_component::{
    WindowExt,
    button::{Button, ButtonVariants},
    radio::Radio,
    switch::Switch,
};
use ows_api::forms::{
    FormGet, FormGetInput, FormGetOutput, FormPublish, FormPublishInput, FormUnpublish,
    FormUnpublishInput, FormUpdate, FormUpdateInput, PolicyGet, PolicyGetInput,
    form_create::{Audience as Audience2, Publishing as Publishing2},
    form_get::Audience,
    form_list::Form,
};
use ows_ui::{
    Calls, Loaded, Named, Words,
    parts::{Ask, banner, column, failed, field, row, toast, toast_problem, waiting},
    pick::People,
};

const KINDS: [&str; 4] = ["organization", "users", "groups", "public"];

pub struct Publish {
    forms: Entity<Forms>,
    form: Form,
    read: Loaded<FormGetOutput>,
    kind: String,
    people: Entity<People>,
    groups: Entity<People>,
    /// Whether the organization allows forms anyone on the internet may fill in.
    public: bool,
    accepting: bool,
    /// Whether it was to be published for people, and none was chosen.
    nobody: bool,
}

impl Forms {
    pub(crate) fn publish(&mut self, form: &Form, window: &mut Window, cx: &mut Context<Self>) {
        let forms = cx.entity();
        let (form, published) = (form.clone(), form.status == "published");
        let dialog = cx.new(|cx| Publish::new(forms, form, window, cx));
        let shown = dialog.clone();
        let action = if published {
            "forms.save"
        } else {
            "forms.publish"
        };
        Ask::new(cx.text("forms.publishAndShare"), cx.text(action))
            .width(520.)
            .open(
                move |_, _| shown.clone().into_any_element(),
                move |window, cx| dialog.update(cx, |dialog, cx| dialog.publish(window, cx)),
                window,
                cx,
            );
    }
}

impl Publish {
    fn new(forms: Entity<Forms>, form: Form, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (say_people, say_groups) = (cx.text("forms.findPeople"), cx.text("forms.findGroups"));
        let people = cx.new(|cx| People::new(say_people, window, cx));
        let groups = cx.new(|cx| People::new(say_groups, window, cx).finds(&["group"], &["group"]));
        for field in [&people, &groups] {
            cx.observe(field, |this, field, cx| {
                if this.nobody && !field.read(cx).chosen().is_empty() {
                    this.nobody = false;
                    cx.notify();
                }
            })
            .detach();
        }
        cx.read::<PolicyGet>("", PolicyGetInput {}, |this: &mut Self, answer, cx| {
            this.public = answer.is_ok_and(|policy| policy.public_allowed["value"] == true);
            cx.notify();
        });
        let mut this = Self {
            forms,
            form,
            read: Loaded::Waiting,
            kind: "organization".into(),
            people,
            groups,
            public: false,
            accepting: true,
            nobody: false,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = FormGetInput {
            id: self.form.id.clone(),
        };
        cx.read::<FormGet>("", input, |this, answer, cx| {
            this.read.take(answer);
            let publishing = this
                .read
                .ready()
                .and_then(|read| read.form.as_ref()?.publishing.clone());
            if let Some(publishing) = publishing {
                this.accepting = publishing.accepting_responses.unwrap_or(true);
                if let Some(audience) = publishing.audience {
                    this.take(audience, cx);
                }
            }
            cx.notify();
        });
    }

    fn take(&mut self, audience: Audience, cx: &mut Context<Self>) {
        let (people, groups) = (audience.user_ids, audience.group_ids);
        self.people.update(cx, |field, cx| {
            field.set_ids("person", people.unwrap_or_default(), cx);
        });
        self.groups.update(cx, |field, cx| {
            field.set_ids("group", groups.unwrap_or_default(), cx);
        });
        self.kind = audience.kind;
    }

    /// What was chosen, or `None` for one that was chosen in the page and is left as it is.
    fn audience(&self, cx: &gpui::App) -> Option<Audience2> {
        let kind = self.kind.clone();
        match self.kind.as_str() {
            "users" => Some(Audience2 {
                kind,
                user_ids: Some(self.people.read(cx).ids()),
                ..Default::default()
            }),
            "groups" => Some(Audience2 {
                kind,
                group_ids: Some(self.groups.read(cx).ids()),
                ..Default::default()
            }),
            "organization" | "public" => Some(Audience2 {
                kind,
                ..Default::default()
            }),
            _ => None,
        }
    }

    /// Answers whether the dialog may close: it stays when nobody was chosen, or while the form is read.
    fn publish(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.read.ready().is_none() {
            return false;
        }
        let audience = self.audience(cx);
        let nobody = audience.as_ref().is_some_and(|audience| {
            let none = |ids: &Option<Vec<String>>| ids.as_ref().is_some_and(Vec::is_empty);
            none(&audience.user_ids) || none(&audience.group_ids)
        });
        self.nobody = nobody;
        if nobody {
            cx.notify();
            return false;
        }
        let input = FormPublishInput {
            id: self.form.id.clone(),
            audience,
            publishing: None,
        };
        let forms = self.forms.clone();
        let mut form = self.form.clone();
        forms.update(cx, |_, cx| {
            cx.call_in::<FormPublish>(window, input, move |this, answer, window, cx| {
                match answer {
                    Ok(answer) => {
                        form.status = answer.form.status;
                        let public = answer.form.publishing.and_then(|it| it.audience);
                        form.public_token = answer
                            .form
                            .public_token
                            .filter(|_| public.is_some_and(|audience| audience.kind == "public"));
                        this.say_published(&form, window, cx);
                    }
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            });
        });
        true
    }

    fn accept(&mut self, accepting: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.accepting = accepting;
        let input = FormUpdateInput {
            id: self.form.id.clone(),
            publishing: Some(Publishing2 {
                accepting_responses: Some(accepting),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.call_in::<FormUpdate>(window, input, move |this, answer, window, cx| {
            if let Err(error) = answer {
                this.accepting = !accepting;
                toast_problem(&error, window, cx);
            }
            cx.notify();
        });
    }

    fn close_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = FormUnpublishInput {
            id: self.form.id.clone(),
            status: Some("closed".into()),
            lock_records: Some(true),
        };
        self.forms.clone().update(cx, |_, cx| {
            cx.call_in::<FormUnpublish>(window, input, |this, answer, window, cx| {
                this.took(answer.map(|_| ()), "forms.closed", window, cx);
            });
        });
        window.close_dialog(cx);
    }

    fn draw_link(&self, cx: &mut Context<Self>) -> AnyElement {
        let link = link_of(&self.form, cx);
        let accepts = row()
            .justify_between()
            .child(cx.text("forms.accepting"))
            .child(place(
                "accepting",
                Switch::new("accepting")
                    .checked(self.accepting)
                    .on_click(cx.listener(|this, on: &bool, window, cx| {
                        this.accept(*on, window, cx);
                    })),
            ));
        let copied = link.clone();
        let address = row()
            .gap(px(8.))
            .child(div().flex_1().min_w_0().truncate().child(link))
            .child(
                named_button("copy", "content_copy", cx.text("forms.copyLink"))
                    .on_click(move |_, window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                        toast(cx.text("forms.linkCopied"), window, cx);
                    })
                    .named("copy"),
            );
        column()
            .gap(px(12.))
            .child(accepts)
            .child(field(cx.text("forms.link"), address, cx))
            .child(
                row().child(
                    Button::new("close-form")
                        .ghost()
                        .danger()
                        .label(cx.text("forms.close"))
                        .on_click(cx.listener(|this, _, window, cx| this.close_form(window, cx)))
                        .named("close-form"),
                ),
            )
            .into_any_element()
    }
}

impl Forms {
    fn say_published(&self, form: &Form, window: &mut Window, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(link_of(form, cx)));
        toast(cx.text("forms.published"), window, cx);
    }
}

impl Render for Publish {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = column().gap(px(14.)).named("publish");
        match &self.read {
            Loaded::Waiting => return body.child(waiting(cx)),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.read = Loaded::Waiting;
                    this.read(cx);
                    cx.notify();
                });
                return body.child(failed(error, retry, cx));
            }
            Loaded::Ready(_) => {}
        }
        let choices = column().gap(px(8.)).children(KINDS.map(|kind| {
            Radio::new(kind)
                .label(cx.text(&format!("forms.audience.{kind}")))
                .checked(self.kind == kind)
                .disabled(kind == "public" && !self.public && self.kind != "public")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.kind = kind.into();
                    this.nobody = false;
                    cx.notify();
                }))
                .named(format!("audience {kind}"))
        }));
        body.child(field(cx.text("forms.whoFills"), choices, cx))
            .children((self.kind == "users").then(|| place("people", self.people.clone())))
            .children((self.kind == "groups").then(|| place("groups", self.groups.clone())))
            .children(
                self.nobody
                    .then(|| banner("error", cx.text("forms.chooseSomeone"), cx).named("nobody")),
            )
            .children(
                (!KINDS.contains(&self.kind.as_str()))
                    .then(|| banner("group", cx.text("forms.audienceOfPage"), cx)),
            )
            .children((!self.public).then(|| banner("lock", cx.text("forms.noPublic"), cx)))
            .children((self.form.status == "published").then(|| self.draw_link(cx)))
    }
}
