//! Forms: the person's forms, starting a new one from nothing, a template, a table or a description, and publishing
//! them. Building a form, filling it in and reading its answers are the page's own (decision 0138, item 3): the form
//! somebody fills in is made for the web, and is edited where it is seen. The page's app is `modules/forms/client/`.

mod draft;
mod home;
mod publish;
mod start;
mod table;

use gpui::{
    AnyElement, App, AppContext, ClipboardItem, Context, Div, Entity, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window, div, px,
};
use gpui_component::{
    Sizable,
    button::Button,
    input::{Input, InputEvent, InputState},
};
use ows_api::{
    forms::{
        FormDelete, FormDeleteInput, FormList, FormListInput, FormUpdate, FormUpdateInput,
        form_list::Form,
    },
    office::{TemplateBuiltinGallery, TemplateBuiltinGalleryInput},
};
use ows_ui::{
    Calls, Entry, Loaded, Named, Page, Paints, Route, Words, Workspace, page,
    parts::{Ask, column, confirm, heading, icon_button, main_head, toast, toast_problem},
    workspace::open_in_browser,
};
use ows_web::WebPage;
use start::Template;
use std::time::Duration;

/// How long the page's builder may hold what was typed before it is saved: it waits 1.2 seconds for a pause, and
/// says nothing of it to whoever closes the page.
const BUILDER_SAVES: Duration = Duration::from_millis(2200);

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "forms",
        name: "forms.name",
        icon: "list_alt",
        module: "forms",
        routes: &["forms", "public-forms"],
        pinned: false,
        admins: false,
        page: page!(Forms),
    }
}

/// A form in the page: the builder, its answers, or the form as it is filled in.
struct Shown {
    page: Entity<WebPage>,
    /// Whether it is the form as others see it, which has no way back of its own.
    filling: bool,
}

pub struct Forms {
    forms: Loaded<Vec<Form>>,
    templates: Vec<Template>,
    /// The templates administrators took out of the gallery.
    hidden: Vec<String>,
    /// Whether a model can draft a form here.
    drafts: bool,
    view: &'static str,
    search: Entity<InputState>,
    whole_gallery: bool,
    shown: Option<Shown>,
    /// A form is being made: a second click makes no second one.
    making: bool,
    _subscriptions: Vec<Subscription>,
}

impl Forms {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("forms.search");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let typed = cx.subscribe(&search, |_, _, event, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        });
        let changed = cx.follow(
            &[
                "forms.form.",
                "forms.response.",
                "files.file.",
                "authorization.access.",
            ],
            Self::read,
        );
        let offered = cx.follow(&["models."], Self::ask_for_drafts);
        let mut this = Self {
            forms: Loaded::Waiting,
            templates: vec![],
            hidden: vec![],
            drafts: false,
            view: "all",
            search,
            whole_gallery: false,
            shown: None,
            making: false,
            _subscriptions: vec![typed, changed, offered],
        };
        this.read(cx);
        this.read_templates(cx);
        this.ask_for_drafts(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<FormList>("", FormListInput::default(), |this, answer, cx| {
            this.forms.take(answer.map(|answer| {
                let mut forms = answer.forms;
                forms.sort_by_key(|form| std::cmp::Reverse(form.updated_at));
                forms
            }));
            cx.notify();
        });
    }

    fn read_templates(&mut self, cx: &mut Context<Self>) {
        Template::read(cx);
        let input = TemplateBuiltinGalleryInput {
            kind: "form".into(),
        };
        cx.read::<TemplateBuiltinGallery>("form", input, |this, answer, cx| {
            if let Ok(gallery) = answer {
                this.hidden = gallery.hidden;
                cx.notify();
            }
        });
    }

    fn ask_for_drafts(&mut self, cx: &mut Context<Self>) {
        cx.work(
            |api| {
                api.get::<serde_json::Value>(
                    "/workspace-api/capabilities?availability=forms.ai.draft",
                )
            },
            |this: &mut Self, answer, cx| {
                this.drafts = answer.is_ok_and(|answer| {
                    answer.pointer("/0/availability/state") == Some(&"ready".into())
                });
                cx.notify();
            },
        );
    }

    /// Shows a place in the page, once the one that is open has nothing left to save.
    fn show(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        self.leave(window, cx, move |this, window, cx| {
            let filling = route.part(0) == Some("public-forms") || route.part(2) == Some("respond");
            let page = match this.shown.take() {
                Some(shown) => {
                    let page = shown.page;
                    page.update(cx, |page, cx| page.go(route, window, cx));
                    page
                }
                None => cx.new(|cx| {
                    let mut page = WebPage::new(&["forms/", "public-forms/"], route, window, cx);
                    page.holds_for(BUILDER_SAVES);
                    page
                }),
            };
            page.update(cx, |page, cx| page.take_keyboard(window, cx));
            this.shown = Some(Shown { page, filling });
            cx.notify();
        });
    }

    fn leave(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(shown) = &self.shown else {
            return then(self, window, cx);
        };
        let leaves = shown.page.update(cx, |page, cx| page.leave(window, cx));
        cx.spawn_in(window, async move |this, cx| {
            if leaves.await {
                let _ = this.update_in(cx, then);
            }
        })
        .detach();
    }

    fn open(&mut self, form: &Form, window: &mut Window, cx: &mut Context<Self>) {
        // The way back is the client's: every form that is opened is a place of its own.
        ows_ui::open(place_of(form), window, cx);
    }

    fn rename(&mut self, form: &Form, window: &mut Window, cx: &mut Context<Self>) {
        let title = form.title.clone();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(title));
        let (shown, this, id) = (input.clone(), cx.entity(), form.id.clone());
        Ask::new(cx.text("forms.rename"), cx.text("forms.save"))
            .width(420.)
            .open(
                move |_, _| Input::new(&shown).into_any_element(),
                move |window, cx| {
                    let title = input.read(cx).value().trim().to_owned();
                    if title.is_empty() {
                        return false;
                    }
                    let input = FormUpdateInput {
                        id: id.clone(),
                        title: Some(title),
                        ..Default::default()
                    };
                    this.update(cx, |_, cx| {
                        cx.call_in::<FormUpdate>(window, input, |this, answer, window, cx| {
                            this.took(answer.map(|_| ()), "forms.renamed", window, cx);
                        });
                    });
                    true
                },
                window,
                cx,
            );
    }

    fn delete(&mut self, form: &Form, window: &mut Window, cx: &mut Context<Self>) {
        let (this, id) = (cx.entity(), form.id.clone());
        confirm(
            cx.text_with("forms.deleteNamed", &[("name", (&form.title).into())]),
            cx.text("forms.deleteLead"),
            cx.text("forms.delete"),
            true,
            move |window, cx| {
                let input = FormDeleteInput { id: id.clone() };
                this.update(cx, |_, cx| {
                    cx.call_in::<FormDelete>(window, input, |this, answer, window, cx| {
                        this.took(answer.map(|_| ()), "forms.deleted", window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    fn copy_link(&self, form: &Form, window: &mut Window, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(link_of(form, cx)));
        toast(cx.text("forms.linkCopied"), window, cx);
    }

    fn took(
        &mut self,
        answer: ows_ui::Answer<()>,
        said: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(()) => toast(cx.text(said), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        self.read(cx);
    }

    /// The form as others see it stands under a bar with a way back to the forms.
    fn draw_shown(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let page = shown.page.clone();
        let bar = shown.filling.then(|| {
            main_head(cx)
                .child(
                    icon_button("forms", "arrow_back", cx.text("forms.back"))
                        .on_click(|_, window, cx| {
                            ows_ui::open(Route::of(["forms"]), window, cx);
                        })
                        .named("forms-back"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(heading(self.title_of(shown, cx))),
                )
                .child(
                    icon_button("browser", "open_in_new", cx.text("forms.browser"))
                        .small()
                        .on_click(move |_, _, cx| {
                            open_in_browser(&page.read(cx).route().clone(), cx);
                        })
                        .named("browser"),
                )
        });
        column()
            .size_full()
            .bg(cx.paint().surface)
            .children(bar)
            .child(div().flex_1().min_h_0().child(shown.page.clone()))
            .named("form")
            .into_any_element()
    }

    fn title_of(&self, shown: &Shown, cx: &App) -> SharedString {
        let page = shown.page.read(cx);
        let id = page.route().part(1).unwrap_or_default();
        let known = self.forms.ready().into_iter().flatten();
        known
            .filter(|form| form.id == id || form.public_token.as_deref() == Some(id))
            .map(|form| form.title.clone().into())
            .next()
            .unwrap_or_else(|| cx.text("forms.one"))
    }
}

/// Where the form is opened: to be changed by those who may, and to be filled in by everyone else.
fn place_of(form: &Form) -> Route {
    let route = Route::of(["forms", &form.id]);
    if form.role == "respondent" {
        filling(route)
    } else {
        route
    }
}
fn filling(mut route: Route) -> Route {
    route.path.push("respond".into());
    route
}

/// The address that is given to those who fill the form in.
fn link_of(form: &Form, cx: &App) -> String {
    let route = match &form.public_token {
        Some(token) if form.status == "published" => Route::of(["public-forms", token]),
        _ => filling(Route::of(["forms", &form.id])),
    };
    format!("{}/{route}", Workspace::of(cx).api.address())
}

impl Page for Forms {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if route.part(1).is_some() {
            return self.show(route.clone(), window, cx);
        }
        let table = route
            .get("baseFileId")
            .map(|base| (base.to_owned(), route.get("tableId").map(str::to_owned)));
        self.leave(window, cx, move |this, window, cx| {
            this.shown = None;
            if let Some((base, table)) = table {
                this.ask_for_table(Some(base), table, window, cx);
            }
            cx.notify();
        });
    }
}

impl Render for Forms {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.shown {
            Some(shown) => self.draw_shown(shown, cx),
            None => self.draw_home(cx),
        }
    }
}

/// A control the tour finds by its name.
fn place(name: impl Into<String>, control: impl IntoElement) -> Div {
    div().relative().child(control).named(name)
}

/// A button of a dialog's or the gallery's, with an icon before its words.
fn named_button(name: &'static str, icon: &str, label: SharedString) -> Button {
    Button::new(name)
        .outline()
        .icon(ows_ui::parts::symbol(icon).size(px(18.)))
        .label(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_complete() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("lib.rs"),
                include_str!("draft.rs"),
                include_str!("home.rs"),
                include_str!("publish.rs"),
                include_str!("start.rs"),
                include_str!("table.rs"),
            ],
            &["forms."],
        );
    }

    #[test]
    fn a_form_opens_where_the_person_may_work_on_it() {
        let mut form = Form {
            id: "f1".into(),
            role: "editor".into(),
            ..Default::default()
        };
        assert_eq!(place_of(&form).to_string(), "#/forms/f1");
        form.role = "respondent".into();
        assert_eq!(place_of(&form).to_string(), "#/forms/f1/respond");
    }
}
