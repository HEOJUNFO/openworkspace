//! What a question is about and what its answer may use: something the person had open, sources, projects. Each stands
//! over the field with a way to leave it out.

use crate::{
    composer::Composer,
    on_screen::{self, OnScreen},
    sources::{self, Source},
};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Answer, Calls, Named, Paints, Words, Workspace,
    parts::{column, icon_button, quiet, row, symbol, toast_note, toast_problem},
};

impl Composer {
    /// Takes what an address brings from another app: words to begin with, and the projects they are about.
    pub fn begin(
        &mut self,
        projects: Vec<String>,
        words: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if projects.is_empty() {
            // What the person has written already stays, and is not written twice.
            if !self.text(cx).contains(&words) {
                self.add(&words, window, cx);
            }
            return;
        }
        // A question about a project is asked of it alone: what was chosen for another is left out.
        self.files.clear();
        self.sources.clear();
        let session = self.session.clone();
        cx.work_in(
            window,
            move |api| {
                let found = projects.iter().take(sources::MOST);
                found.map(|id| sources::project(&api, id)).collect()
            },
            move |this, answer: Answer<Vec<Source>>, window, cx| {
                // The person has gone on to another conversation.
                if this.session != session {
                    return;
                }
                match answer {
                    Ok(projects) => this.ask_about(projects, &words, window, cx),
                    // The words are worth asking without the project, which the person can choose with `@`.
                    Err(error) => {
                        this.add(&words, window, cx);
                        toast_problem(&error, window, cx);
                    }
                }
            },
        );
    }

    /// Writes a question about projects, for the person to look over before they ask it. What they have written stays.
    pub fn ask_about(
        &mut self,
        projects: Vec<Source>,
        question: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Projects take the place of those before them. Files and other sources do not go with them.
        let other = !self.sources.iter().all(Source::is_project);
        if other || !self.files.is_empty() || self.busy {
            let why = if self.busy {
                "copilot.steerPlaceholder"
            } else {
                "copilot.project.conflict"
            };
            return toast_note(cx.text(why), window, cx);
        }
        let names: Vec<_> = projects.iter().map(Source::mention).collect();
        self.sources = projects;
        self.add(&format!("{} {question}", names.join(" ")), window, cx);
    }

    /// Takes the sources back of a question that could not be asked. What the conversation stays with is known.
    pub fn give_back(&mut self, sources: Vec<Source>, prompt: &str) {
        let named = |one: &Source| !one.is_project() || prompt.contains(&one.mention());
        self.sources = sources.into_iter().filter(named).collect();
    }

    pub fn choose_source(&mut self, source: Source, window: &mut Window, cx: &mut Context<Self>) {
        if self.sources.len() >= sources::MOST {
            let most = [("count", sources::MOST.into())];
            return toast_note(cx.text_with("copilot.project.limit", &most), window, cx);
        }
        let outside = |one: &Source| matches!(one.kind, sources::Kind::Connection { .. });
        let projects = self.about_projects();
        let others = self.sources.iter().any(outside);
        if (projects && outside(&source)) || (others && source.is_project()) {
            return toast_note(cx.text("copilot.composer.leaveProject"), window, cx);
        }
        // An answer from chosen sources alone is not about what was open.
        self.about = None;
        self.sources.push(source);
    }

    /// Asks what the person had open before they came here, where a question can be about it.
    pub fn look_back(&mut self, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let Some(left) = workspace.left.clone() else {
            return;
        };
        let own = matches!(left.part(0), Some("copilot" | "agent"));
        if own || self.before.as_ref().is_some_and(|(at, _)| *at == left) {
            return;
        }
        let organization = workspace.me.workspace.as_ref().map(|one| one.id.clone());
        self.before = Some((left.clone(), None));
        cx.notify();
        let Some(organization) = organization.filter(|_| on_screen::about(&left)) else {
            return;
        };
        let at = left.clone();
        cx.work(
            move |api| on_screen::read(&api, &at, &organization),
            move |this, answer, cx| {
                // What cannot be read now is not offered. Nothing else depends on it.
                if let (Some((at, seen)), Ok(found)) = (&mut this.before, answer)
                    && *at == left
                {
                    *seen = found;
                    cx.notify();
                }
            },
        );
    }

    /// What the question is about, with a way to leave it out; or what it could be about.
    pub fn screen(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let name = |seen: &OnScreen, cx: &gpui::App| match &seen.name {
            Ok(name) => SharedString::from(name),
            Err(word) => cx.text(word),
        };
        let paint = cx.paint();
        if let Some(about) = &self.about {
            let name = name(about, cx);
            let words = cx.text_with("copilot.source.remove", &[("name", (&*name).into())]);
            let away = icon_button("about-away", "close", words)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.about = None;
                    cx.notify();
                }))
                .named("leave-out-page");
            let chip = row()
                .relative()
                .gap(px(6.))
                .pl(px(10.))
                .rounded_full()
                .bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .child(symbol(about.icon).size(px(16.)))
                .child(div().max_w(px(320.)).truncate().child(name))
                .child(away)
                .named("about-page");
            return Some(row().p(px(4.)).child(chip).into_any_element());
        }
        let (_, seen) = self.before.as_ref()?;
        let seen = seen.clone()?;
        if self.busy || self.session.is_some() || !self.sources.is_empty() || self.kept.is_some() {
            return None;
        }
        let words = [("name", (&*name(&seen, cx)).into())];
        let ask = Button::new("ask-about")
            .small()
            .ghost()
            .icon(symbol(seen.icon))
            .label(cx.text_with("copilot.screen.ask", &words))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.about = Some(seen.clone());
                this.focus(window, cx);
                cx.notify();
            }))
            .named("ask-about");
        Some(row().child(ask).into_any_element())
    }

    /// The projects the conversation stays with, and a way to leave them.
    pub fn scope(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let kept = self.kept.as_ref()?;
        let left = self.left.as_ref() == Some(&kept.run);
        // Another choice says so itself.
        if self.sources.iter().any(Source::is_project) || (left && !self.sources.is_empty()) {
            return None;
        }
        let words = if left {
            cx.text("copilot.project.workspace")
        } else if self.busy {
            cx.text("copilot.project.checking")
        } else if kept.projects.iter().any(|one| one.name.is_empty()) {
            cx.text("copilot.project.pickAgain")
        } else {
            let names: Vec<_> = kept.projects.iter().map(Source::mention).collect();
            let names = names.join(" \u{b7} ");
            cx.text_with("copilot.project.inherit", &[("projects", (&*names).into())])
        };
        let run = kept.run.clone();
        let leave = Button::new("leave-projects")
            .xsmall()
            .ghost()
            .label(cx.text("copilot.project.exit"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.left = Some(run.clone());
                cx.notify();
            }))
            .named("leave-projects");
        let scope = row().gap(px(6.)).p(px(4.)).child(quiet(words, cx));
        Some(scope.children((!left).then_some(leave)).into_any_element())
    }

    /// The sources the question is limited to, each with a way to leave it out.
    pub fn limits(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.sources.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let shown = self.sources.iter().enumerate().map(|(at, source)| {
            let title = source.title();
            let named = [("name", (&title).into())];
            let away = icon_button(
                ("source-away", at),
                "close",
                cx.text_with("copilot.source.remove", &named),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.sources.remove(at);
                cx.notify();
            }))
            .named(format!("leave-out {}", source.name));
            row()
                .relative()
                .gap(px(6.))
                .pl(px(10.))
                .rounded_full()
                .bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .child(symbol(source.icon).size(px(16.)))
                .child(div().max_w(px(240.)).truncate().child(title))
                .child(away)
                .named(format!("source {}", source.name))
        });
        let shown: Vec<_> = shown.collect();
        Some(
            column()
                .gap(px(4.))
                .p(px(4.))
                .child(row().flex_wrap().gap(px(6.)).children(shown))
                .child(quiet(cx.text("copilot.source.only"), cx))
                .into_any_element(),
        )
    }
}
