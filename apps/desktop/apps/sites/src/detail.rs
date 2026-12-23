//! What there is to know of one site, beside the list: where it is published, who sees it, how often it was visited,
//! its releases and its draft's versions, and what was proposed for it.

use crate::{Sites, access::is_open, by, copy_link, home::preview_of, published_at};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, ParentElement, Render, Styled,
    Subscription, WeakEntity, Window, div, prelude::FluentBuilder, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use ows_api::sites::{
    AnalyticsGet, AnalyticsGetInput, AnalyticsGetOutput, DraftVersions, DraftVersionsInput,
    ProjectGet, ProjectGetInput, ProposalAccept, ProposalAcceptInput, ProposalList,
    ProposalListInput, ProposalReject, ProposalRejectInput, ReleaseList, ReleaseListInput,
    ReleaseRestore, ReleaseRestoreInput, ReleaseUnpublish, ReleaseUnpublishInput,
    draft_versions::Draft,
    project_get::{Project, Published},
    proposal_list::Proposal,
};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, Words,
    parts::{
        chip, column, confirm, failed, heading, icon_button, quiet, row, symbol, toast,
        toast_problem, waiting,
    },
};

/// How far back the visits are counted, as in the site's settings.
const DAYS: i64 = 30;
/// How many of the draft's versions are listed.
const VERSIONS: i64 = 20;

/// All of it, read together so that the parts belong to one moment.
#[derive(Clone)]
pub(crate) struct Whole {
    pub project: Project,
    pub versions: Vec<Draft>,
    releases: Vec<Published>,
    proposals: Vec<Proposal>,
    visits: Option<AnalyticsGetOutput>,
    /// Whether the whole organization sees the published site, for those who may know.
    open: Option<bool>,
}

pub struct Detail {
    sites: WeakEntity<Sites>,
    id: String,
    whole: Loaded<Whole>,
    busy: bool,
    _changed: Subscription,
}

impl Detail {
    pub fn new(
        sites: WeakEntity<Sites>,
        id: String,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let changed = cx.follow(
            &["sites.", "files.file.", "authorization.access."],
            Self::read,
        );
        let mut this = Self {
            sites,
            id,
            whole: Loaded::Waiting,
            busy: false,
            _changed: changed,
        };
        this.read(cx);
        this
    }
    pub fn site(&self) -> &str {
        &self.id
    }

    pub(crate) fn read(&mut self, cx: &mut Context<Self>) {
        let id = self.id.clone();
        cx.work(
            move |api| -> Answer<Whole> {
                let site = || id.clone();
                let project = api.call::<ProjectGet>(&ProjectGetInput { site: site() })?;
                // The rest is only for those who may edit or publish; for others there is nothing to show.
                let versions = api.call::<DraftVersions>(&DraftVersionsInput {
                    site: site(),
                    limit: Some(VERSIONS),
                });
                let releases = api.call::<ReleaseList>(&ReleaseListInput { site: site() });
                let proposals = api.call::<ProposalList>(&ProposalListInput {
                    site: site(),
                    state: None,
                });
                let visits = api.call::<AnalyticsGet>(&AnalyticsGetInput {
                    site: site(),
                    days: Some(DAYS),
                });
                Ok(Whole {
                    open: is_open(&api, &id),
                    project,
                    versions: versions.unwrap_or_default(),
                    releases: releases.unwrap_or_default(),
                    proposals: proposals.unwrap_or_default(),
                    visits: visits.ok(),
                })
            },
            |this: &mut Self, answer, _| this.whole.take(answer),
        );
    }

    fn took(
        &mut self,
        answer: Answer<()>,
        said: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = false;
        match answer {
            Ok(()) => toast(cx.text(said), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        self.read(cx);
        let _ = self.sites.update(cx, |sites, cx| sites.read(cx));
    }

    fn unpublish(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        confirm(
            cx.text_with("sites.unpublishNamed", &[("name", name.into())]),
            cx.text("sites.unpublishLead"),
            cx.text("sites.unpublish"),
            true,
            move |window, cx| {
                this.update(cx, |this, cx| {
                    let input = ReleaseUnpublishInput {
                        site: this.id.clone(),
                    };
                    cx.call_in::<ReleaseUnpublish>(window, input, |this, answer, window, cx| {
                        this.took(answer.map(|_| ()), "sites.unpublished", window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    fn restore(&mut self, release: String, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = ReleaseRestoreInput {
            site: self.id.clone(),
            release,
        };
        cx.call_in::<ReleaseRestore>(window, input, |this, answer, window, cx| {
            this.took(answer.map(|_| ()), "sites.restored", window, cx);
        });
        cx.notify();
    }

    fn decide(&mut self, proposal: String, accept: bool, window: &Window, cx: &mut Context<Self>) {
        self.busy = true;
        if accept {
            let input = ProposalAcceptInput { proposal };
            cx.call_in::<ProposalAccept>(window, input, |this, answer, window, cx| {
                this.took(answer.map(|_| ()), "sites.accepted", window, cx);
            });
        } else {
            let input = ProposalRejectInput { proposal };
            cx.call_in::<ProposalReject>(window, input, |this, answer, window, cx| {
                this.took(answer.map(|_| ()), "sites.rejected", window, cx);
            });
        }
        cx.notify();
    }

    fn draw_actions(&self, whole: &Whole, cx: &mut Context<Self>) -> Div {
        let project = &whole.project;
        let to = |button: Button, route: Route| {
            button.on_click(move |_, window, cx| ows_ui::open(route.clone(), window, cx))
        };
        let edit = project.access.can_edit.then(|| {
            let button = Button::new("open-editor")
                .primary()
                .icon(symbol("edit").size(px(18.)))
                .label(cx.text("sites.edit"));
            to(button, Route::of(["file", &project.id])).named("open-editor")
        });
        let view = project.published.is_some().then(|| {
            let button = Button::new("view")
                .outline()
                .icon(symbol("web").size(px(18.)))
                .label(cx.text("sites.view"));
            to(button, Route::of(["sites", "view", &project.id])).named("view-published")
        });
        let preview = (project.access.can_edit && project.version > 0).then(|| {
            let button = Button::new("preview")
                .outline()
                .icon(symbol("visibility").size(px(18.)))
                .label(cx.text("sites.preview"));
            to(button, preview_of(&project.id, project.version)).named("preview")
        });
        row()
            .flex_wrap()
            .gap(px(8.))
            .children(edit)
            .children(preview)
            .children(view)
    }

    fn draw_publishing(&self, whole: &Whole, cx: &mut Context<Self>) -> Div {
        let project = &whole.project;
        let address = project
            .address
            .clone()
            .filter(|_| project.published.is_some());
        let state = match (&project.published, project.unpublished_at) {
            (Some(release), _) => cx.text_with(
                "sites.release",
                &[
                    ("number", release.number.into()),
                    ("version", release.version.into()),
                ],
            ),
            (None, Some(_)) => cx.text("sites.takenDown"),
            (None, None) => cx.text("sites.notPublished"),
        };
        let link = address.map(|address| {
            let shown = published_at(&address, cx);
            row()
                .gap(px(4.))
                .child(div().flex_1().min_w_0().truncate().child(shown))
                .child(
                    icon_button("copy", "content_copy", cx.text("sites.copyLink"))
                        .on_click(move |_, window, cx| copy_link(&address, window, cx))
                        .named("copy-link"),
                )
        });
        let can = project.access.can_publish;
        let whole_of = whole.clone();
        let publish = (can && project.version > 0).then(|| {
            Button::new("publish")
                .outline()
                .label(cx.text("sites.publishTo"))
                .on_click(cx.listener(move |_, _, window, cx| {
                    crate::publish::ask(cx.entity(), &whole_of, window, cx);
                }))
                .named("publish")
        });
        let name = project.name.clone();
        let unpublish = (can && project.published.is_some()).then(|| {
            Button::new("unpublish")
                .ghost()
                .label(cx.text("sites.unpublish"))
                .on_click(cx.listener(move |this, _, window, cx| this.unpublish(&name, window, cx)))
                .named("unpublish")
        });
        let refused = (project.access.can_edit && !can)
            .then(|| quiet(cx.text("sites.cannotPublish"), cx).whitespace_normal());
        section(cx.text("sites.publishing"), cx)
            .child(div().child(state))
            .children(link)
            .child(row().gap(px(8.)).children(publish).children(unpublish))
            .children(refused)
    }

    fn draw_viewers(&self, whole: &Whole, cx: &mut Context<Self>) -> Div {
        let project = whole.project.clone();
        let lead = match whole.open {
            _ if project.public_access == Some(true) => Some("sites.everyoneSees"),
            Some(true) => Some("sites.organizationSees"),
            Some(false) => Some("sites.chosenSee"),
            None => None,
        };
        let lead = lead.map(|lead| quiet(cx.text(lead), cx).whitespace_normal());
        section(cx.text("sites.access"), cx).children(lead).child(
            row().child(
                Button::new("share")
                    .outline()
                    .icon(symbol("group_add").size(px(18.)))
                    .label(
                        cx.text(if project.access.can_share || project.access.can_manage {
                            "sites.share"
                        } else {
                            "sites.whoHasAccess"
                        }),
                    )
                    .on_click(cx.listener(move |_, _, window, cx| {
                        crate::access::open(cx.entity(), project.clone(), window, cx);
                    }))
                    .named("share"),
            ),
        )
    }

    fn draw_visits(&self, visits: &AnalyticsGetOutput, cx: &App) -> Div {
        let paint = cx.paint();
        let most = visits
            .days
            .iter()
            .map(|day| day.views)
            .max()
            .unwrap_or(0)
            .max(1) as f32;
        let bars = visits.days.iter().map(|day| {
            div()
                .flex_1()
                .rounded_t(px(2.))
                .h(px((day.views as f32 / most * 44.).max(2.)))
                .bg(if day.views > 0 {
                    paint.primary
                } else {
                    paint.outline_variant
                })
        });
        let pages = visits.top_pages.iter().take(5).map(|page| {
            row()
                .gap(px(8.))
                .child(div().flex_1().min_w_0().truncate().child(page.path.clone()))
                .child(quiet(page.views.to_string(), cx))
        });
        let chart = row().items_end().h(px(44.)).gap(px(2.)).children(bars);
        section(cx.text("sites.visits"), cx)
            .child(cx.text_with(
                "sites.visitsIn",
                &[
                    ("count", visits.total_views.into()),
                    ("days", visits.days_window.into()),
                ],
            ))
            .children((visits.total_views > 0).then_some(chart))
            .children(pages)
            .named("visits")
    }

    fn draw_proposals(&self, whole: &Whole, cx: &mut Context<Self>) -> Option<Div> {
        if whole.proposals.is_empty() {
            return None;
        }
        let may = whole.project.access.can_edit && !self.busy;
        let lines = whole.proposals.iter().map(|proposal| {
            let head = column()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .child(cx.text(&format!("sites.proposal.{}", proposal.kind))),
                )
                .children(described(proposal).map(|said| quiet(said, cx).truncate()))
                .child(quiet(
                    by(proposal.created_at, &proposal.proposed_by.name, cx),
                    cx,
                ));
            let line = row().gap(px(8.)).child(head);
            if proposal.state != "open" {
                return line.child(quiet(
                    cx.text(&format!("sites.proposalState.{}", proposal.state)),
                    cx,
                ));
            }
            let (accepted, rejected) = (proposal.id.clone(), proposal.id.clone());
            line.child(
                icon_button("accept", "check", cx.text("sites.accept"))
                    .disabled(!may)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.decide(accepted.clone(), true, window, cx);
                    }))
                    .named(format!("accept {}", proposal.kind)),
            )
            .child(
                icon_button("reject", "close", cx.text("sites.reject"))
                    .disabled(!may)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.decide(rejected.clone(), false, window, cx);
                    }))
                    .named(format!("reject {}", proposal.kind)),
            )
        });
        let lines: Vec<_> = lines.collect();
        Some(section(cx.text("sites.proposals"), cx).children(lines))
    }

    fn draw_releases(&self, whole: &Whole, cx: &mut Context<Self>) -> Option<Div> {
        if whole.releases.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let live = whole.project.published.as_ref().map(|release| &release.id);
        let lines: Vec<_> = whole
            .releases
            .iter()
            .map(|release| {
                let of = &[
                    ("number", release.number.into()),
                    ("version", release.version.into()),
                ];
                let head = column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(cx.text_with("sites.release", of)))
                    .child(quiet(
                        by(release.published_at, &release.published_by.name, cx),
                        cx,
                    ));
                let id = release.id.clone();
                let end = if live == Some(&release.id) {
                    chip(
                        cx.text("sites.live"),
                        paint.primary_container,
                        paint.on_primary_container,
                    )
                    .into_any_element()
                } else {
                    icon_button("restore", "history", cx.text("sites.restore"))
                        .disabled(!whole.project.access.can_publish || self.busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.restore(id.clone(), window, cx);
                        }))
                        .named(format!("restore {}", release.number))
                        .into_any_element()
                };
                row().gap(px(8.)).child(head).child(end)
            })
            .collect();
        Some(section(cx.text("sites.releases"), cx).children(lines))
    }

    fn draw_versions(&self, whole: &Whole, cx: &App) -> Option<Div> {
        if whole.versions.is_empty() {
            return None;
        }
        let lines: Vec<_> = whole
            .versions
            .iter()
            .map(|version| {
                let route = preview_of(&whole.project.id, version.version);
                let of = &[("version", version.version.into())];
                row()
                    .gap(px(8.))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(cx.text_with("sites.version", of))
                            .child(quiet(
                                by(version.created_at, &version.created_by.name, cx),
                                cx,
                            )),
                    )
                    .child(
                        icon_button("preview", "visibility", cx.text("sites.preview"))
                            .on_click(move |_, window, cx| {
                                ows_ui::open(route.clone(), window, cx);
                            })
                            .named(format!("preview {}", version.version)),
                    )
            })
            .collect();
        Some(section(cx.text("sites.versions"), cx).children(lines))
    }

    fn draw_whole(&self, whole: &Whole, cx: &mut Context<Self>) -> AnyElement {
        let edits = whole.project.access.can_edit;
        column()
            .size_full()
            .overflow_y_scrollbar()
            .child(
                column()
                    .px(px(16.))
                    .pb(px(20.))
                    .gap(px(18.))
                    .child(self.draw_actions(whole, cx))
                    .child(self.draw_publishing(whole, cx))
                    .children(self.draw_proposals(whole, cx))
                    .when(edits, |parts| parts.child(self.draw_viewers(whole, cx)))
                    .children(
                        whole
                            .visits
                            .as_ref()
                            .map(|visits| self.draw_visits(visits, cx)),
                    )
                    .children(self.draw_releases(whole, cx))
                    .children(self.draw_versions(whole, cx)),
            )
            .into_any_element()
    }
}

/// What a proposal would change, where its content says it in words.
fn described(proposal: &Proposal) -> Option<String> {
    if let Some(note) = proposal.note.clone().filter(|note| !note.trim().is_empty()) {
        return Some(note);
    }
    let labels = proposal.content["items"].as_array()?;
    let labels = labels.iter().filter_map(|item| item["label"].as_str());
    Some(labels.collect::<Vec<_>>().join(" \u{b7} "))
}

fn section(title: impl Into<gpui::SharedString>, _: &App) -> Div {
    column()
        .gap(px(8.))
        .child(div().font_weight(FontWeight::MEDIUM).child(title.into()))
}

impl Render for Detail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let name = self
            .whole
            .ready()
            .map(|whole| whole.project.name.clone())
            .unwrap_or_default();
        let sites = self.sites.clone();
        let close = icon_button("close", "close", cx.text("sites.closeDetail"))
            .small()
            .on_click(move |_, _, cx| {
                let _ = sites.update(cx, |sites, cx| {
                    sites.detail = None;
                    cx.notify();
                });
            })
            .named("close-detail");
        let content = match &self.whole {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.whole = Loaded::Waiting;
                    this.read(cx);
                    cx.notify();
                });
                failed(error, retry, cx).into_any_element()
            }
            Loaded::Ready(whole) => {
                let whole = whole.clone();
                self.draw_whole(&whole, cx)
            }
        };
        column()
            .flex_none()
            .w(px(360.))
            .h_full()
            .bg(paint.surface)
            .border_l_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .flex_none()
                    .h(px(52.))
                    .pl(px(16.))
                    .pr(px(8.))
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().child(heading(name)))
                    .child(close),
            )
            .child(div().flex_1().min_h_0().child(content))
            .named("detail")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_proposal_says_what_it_changes() {
        let mut proposal = Proposal {
            content: json!({ "items": [{ "label": "Home" }, { "label": "Team" }] }),
            ..Default::default()
        };
        assert_eq!(described(&proposal).as_deref(), Some("Home \u{b7} Team"));
        proposal.note = Some("Shorter".into());
        assert_eq!(described(&proposal).as_deref(), Some("Shorter"));
        proposal.note = None;
        proposal.content = json!({ "theme": {} });
        assert_eq!(described(&proposal), None);
    }
}
