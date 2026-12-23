//! Publishing a version of a site: at which address, which version, and who will see it, which the person looks at
//! before it is done. The workspace gives a token with what it showed, and refuses one that is no longer true.

use crate::{
    access::{Names, name_of},
    copy_link,
    detail::{Detail, Whole},
    place,
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, px,
};
use gpui_component::{
    Disableable, WindowExt,
    button::Button,
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_api::sites::{
    PreviewCreate, PreviewCreateInput, PreviewCreateOutput, ProjectUpdate, ProjectUpdateInput,
    ReleasePublish, ReleasePublishInput, draft_versions::Draft, project_get::Project,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace,
    parts::{Ask, banner, column, failed, field, quiet, row, symbol, toast_problem, waiting_rows},
};

/// The longest name an address may have.
const LONGEST: usize = 63;

struct Publish {
    detail: Entity<Detail>,
    project: Project,
    versions: Vec<Draft>,
    address: Entity<InputState>,
    version: i64,
    hidden: bool,
    review: Loaded<PreviewCreateOutput>,
    names: Names,
    /// Data of the site that has to be bound again: it is published only when the person says so.
    repair: bool,
    anyway: bool,
    busy: bool,
    turn: usize,
    _typed: Subscription,
}

pub fn ask(detail: Entity<Detail>, whole: &Whole, window: &mut Window, cx: &mut App) {
    let dialog = cx.new(|cx| Publish::new(detail, whole, window, cx));
    let shown = dialog.clone();
    Ask::new(cx.text("sites.publishTitle"), cx.text("sites.publish"))
        .width(540.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            // It closes itself, once the workspace has published.
            move |window, cx| {
                dialog.update(cx, |dialog, cx| dialog.publish(window, cx));
                false
            },
            window,
            cx,
        );
}

/// The name an address may have: 1 to 63 small letters, digits and hyphens, with none of these at either end.
fn is_address(name: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let ends = |byte: Option<&u8>| byte.is_some_and(|&byte| plain(byte));
    let bytes = name.as_bytes();
    bytes.len() <= LONGEST
        && ends(bytes.first())
        && ends(bytes.last())
        && bytes.iter().all(|&byte| plain(byte) || byte == b'-')
}

/// `Team home 2` suggests `team-home-2`, and a name without any of the letters suggests `site`.
fn suggested(name: &str) -> String {
    let mut address = String::new();
    for letter in name.to_lowercase().chars() {
        if letter.is_ascii_alphanumeric() {
            address.push(letter);
        } else if !address.is_empty() && !address.ends_with('-') {
            address.push('-');
        }
    }
    address.truncate(50);
    let address = address.trim_matches('-');
    if address.is_empty() {
        "site".into()
    } else {
        address.into()
    }
}

impl Publish {
    fn new(
        detail: Entity<Detail>,
        whole: &Whole,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let project = whole.project.clone();
        let address = project
            .address
            .clone()
            .unwrap_or_else(|| suggested(&project.name));
        let address = cx.new(|cx| InputState::new(window, cx).default_value(address));
        let typed = cx.subscribe(&address, |_, _, event, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        });
        let mut this = Self {
            detail,
            versions: whole.versions.clone(),
            address,
            version: project.version,
            hidden: project.search_indexing != Some(true),
            project,
            review: Loaded::Waiting,
            names: Names::default(),
            repair: false,
            anyway: false,
            busy: false,
            turn: 0,
            _typed: typed,
        };
        this.look(cx);
        this
    }

    /// Asks who will see the version, and what it carries.
    fn look(&mut self, cx: &mut Context<Self>) {
        self.review = Loaded::Waiting;
        self.repair = false;
        self.anyway = false;
        self.turn += 1;
        let turn = self.turn;
        let input = PreviewCreateInput {
            site: self.project.id.clone(),
            version: Some(self.version),
            publication: Some(true),
        };
        cx.call::<PreviewCreate>(input, move |this, answer, cx| {
            if this.turn != turn {
                return;
            }
            this.review.take(answer);
            let audience = this
                .review
                .ready()
                .and_then(|review| review.publication.as_ref())
                .map(|publication| publication.audience.clone())
                .unwrap_or_default();
            let ids = audience.into_iter().filter_map(|subject| subject.id);
            Names::read(ids.collect(), cx, |this| &mut this.names);
            cx.notify();
        });
        cx.notify();
    }

    fn address(&self, cx: &App) -> String {
        self.address.read(cx).value().trim().to_lowercase()
    }

    fn publish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = self.address(cx);
        if !is_address(&address) {
            return self.address.update(cx, |field, cx| field.focus(window, cx));
        }
        let review = self
            .review
            .ready()
            .and_then(|review| review.publication.clone());
        let Some(review) = review.filter(|_| !self.busy && (!self.repair || self.anyway)) else {
            return;
        };
        self.busy = true;
        cx.notify();
        let publish = ReleasePublishInput {
            site: self.project.id.clone(),
            version: Some(self.version),
            address: Some(address),
            confirm_repair: self.anyway.then_some(true),
            review: Some(review.token),
        };
        let found = !self.hidden;
        let changes =
            self.project.access.can_manage && found != (self.project.search_indexing == Some(true));
        if !changes {
            return self.release(publish, window, cx);
        }
        let input = ProjectUpdateInput {
            site: self.project.id.clone(),
            search_indexing: Some(found),
            ..Default::default()
        };
        cx.call_in::<ProjectUpdate>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(project) => {
                    this.project = project;
                    this.release(publish, window, cx);
                }
                Err(error) => {
                    this.busy = false;
                    toast_problem(&error, window, cx);
                }
            },
        );
    }

    fn release(&mut self, input: ReleasePublishInput, window: &mut Window, cx: &mut Context<Self>) {
        cx.call_in::<ReleasePublish>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(done) => {
                    window.close_dialog(cx);
                    copy_link(&done.address, window, cx);
                    this.detail.update(cx, |detail, cx| detail.read(cx));
                }
                Err(error) => {
                    match error.code() {
                        "precondition_failed" => this.repair = true,
                        // Who sees it changed since it was shown: it is shown again.
                        "conflict" => this.look(cx),
                        _ => {}
                    }
                    toast_problem(&error, window, cx);
                }
            }
            cx.notify();
        });
    }

    fn draw_versions(&self, cx: &mut Context<Self>) -> AnyElement {
        let label = |version: i64, cx: &App| {
            let made = self.versions.iter().find(|one| one.version == version);
            match made {
                Some(made) => cx.text_with(
                    "sites.versionBy",
                    &[
                        ("version", version.into()),
                        ("name", (&made.created_by.name).into()),
                    ],
                ),
                None => cx.text_with("sites.version", &[("version", version.into())]),
            }
        };
        let choices: Vec<(i64, SharedString)> = self
            .versions
            .iter()
            .map(|one| (one.version, label(one.version, cx)))
            .collect();
        let (this, at) = (cx.entity(), self.version);
        let button = Button::new("version")
            .outline()
            .label(label(at, cx))
            .icon(symbol("keyboard_arrow_down").size(px(18.)))
            .dropdown_menu(move |mut menu, _, _| {
                for (version, label) in choices.clone() {
                    let this = this.clone();
                    let item = PopupMenuItem::new(label).checked(version == at);
                    menu = menu.item(item.on_click(move |_, _, cx| {
                        this.update(cx, |this, cx| {
                            this.version = version;
                            this.look(cx);
                        });
                    }));
                }
                menu
            });
        row().child(place("version", button)).into_any_element()
    }

    fn draw_review(&self, cx: &mut Context<Self>) -> AnyElement {
        let review = match &self.review {
            Loaded::Waiting => return waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| this.look(cx));
                return failed(error, retry, cx).into_any_element();
            }
            Loaded::Ready(review) => review,
        };
        let Some(publication) = &review.publication else {
            return div().into_any_element();
        };
        let seen = publication.audience.iter().map(|subject| {
            let (icon, name) = name_of(&subject.kind, subject.id.as_deref(), &self.names, cx);
            row()
                .gap(px(8.))
                .child(symbol(icon).size(px(18.)))
                .child(div().truncate().child(name))
        });
        let nobody = publication.audience.is_empty();
        let media = publication
            .media
            .iter()
            .map(|file| quiet(file.path.clone(), cx));
        column()
            .gap(px(6.))
            .children(seen)
            .children(nobody.then(|| quiet(cx.text("sites.onlyEditorsSee"), cx)))
            .children(
                publication
                    .inherited
                    .then(|| quiet(cx.text("sites.inheritedViewers"), cx).whitespace_normal()),
            )
            .children(
                (!publication.media.is_empty())
                    .then(|| field(cx.text("sites.media"), column().children(media), cx)),
            )
            .named("review")
            .into_any_element()
    }
}

impl Render for Publish {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let address = self.address(cx);
        let right = is_address(&address);
        let host = Workspace::of(cx).api.address().to_string();
        let host = host
            .split_once("://")
            .map_or(host.as_str(), |parts| parts.1);
        let line = row()
            .gap(px(4.))
            .child(quiet(format!("{host}/s/"), cx).flex_none())
            .child(place("address", Input::new(&self.address)).flex_1());
        let lead = if right {
            quiet(cx.text("sites.addressStays"), cx)
        } else {
            quiet(cx.text("sites.addressRule"), cx)
                .text_color(cx.paint().error)
                .named("address-wrong")
        };
        let manages = self.project.access.can_manage;
        let problems = self.review.ready().and_then(|review| review.repair.clone());
        let problems = problems.unwrap_or_default().into_iter();
        let broken: Vec<_> = problems
            .filter(|item| item.state != "ready")
            .map(|item| match item.message {
                Some(message) => format!("{}: {message}", item.name),
                None => item.name,
            })
            .collect();
        column()
            .gap(px(14.))
            .child(field(
                cx.text("sites.address"),
                column()
                    .gap(px(4.))
                    .child(line)
                    .child(lead.whitespace_normal()),
                cx,
            ))
            .child(field(
                cx.text("sites.whichVersion"),
                self.draw_versions(cx),
                cx,
            ))
            .child(field(cx.text("sites.whoSees"), self.draw_review(cx), cx))
            .child(place(
                "hidden",
                Checkbox::new("hidden")
                    .label(cx.text("sites.notInSearch"))
                    .checked(self.hidden)
                    .disabled(!manages || self.busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hidden = !this.hidden;
                        cx.notify();
                    })),
            ))
            .children((!broken.is_empty() || self.repair).then(|| {
                column()
                    .gap(px(8.))
                    .child(banner("warning", cx.text("sites.needsRepair"), cx))
                    .children(broken.into_iter().map(|line| quiet(line, cx)))
            }))
            .children(self.repair.then(|| {
                place(
                    "anyway",
                    Checkbox::new("anyway")
                        .label(cx.text("sites.publishAnyway"))
                        .checked(self.anyway)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.anyway = !this.anyway;
                            cx.notify();
                        })),
                )
            }))
            .named("publish-dialog")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_follows_the_rule() {
        for name in ["a", "team-home-2", "2026"] {
            assert!(is_address(name), "{name}");
        }
        for name in [
            "",
            "-team",
            "team-",
            "Team",
            "te am",
            "t\u{e9}am",
            &"a".repeat(64),
        ] {
            assert!(!is_address(name), "{name}");
        }
    }

    #[test]
    fn a_name_suggests_an_address() {
        assert_eq!(suggested("Team home  2!"), "team-home-2");
        assert_eq!(suggested("\u{56e2}\u{961f}"), "site");
        assert!(is_address(&suggested(&"long name ".repeat(12))));
    }
}
