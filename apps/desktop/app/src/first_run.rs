//! The first window: which workspace, who the person is there, and what is connected. What it does is in
//! `apps/desktop/DESIGN.md`, "Finding a workspace" and "Handing the session over".

use futures_channel::oneshot;
use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, FontWeight, Render, Role, SharedString,
    Stateful, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_client::CallError;
use ows_client::{
    Address, AddressError, Client, Failure, Handover, Link, Refusal, Session, Vault,
    handover::{Answer, PATIENCE, Stop},
};
use ows_ui::{
    Named,
    look::{Look, hsla},
    texts::Language,
};
use std::{sync::Arc, thread};

/// What the window needs of the world outside it.
#[derive(Clone)]
pub struct Services {
    pub client: Client,
    pub vault: Arc<dyn Vault>,
    pub language: Language,
    /// The computer's name, for the page's question.
    pub device: String,
}

enum Step {
    Address,
    /// Asking the address, or exchanging a code.
    Waiting {
        text: &'static str,
    },
    /// The person is told that the address would not be encrypted.
    Plain(Address),
    Browser {
        address: Address,
        page: String,
    },
    /// A link asks. Nothing was sent to its address yet.
    Link(Link),
    Connected(Box<Connected>),
}

/// Someone is connected. It is also the event that opens the workspace.
#[derive(Clone)]
pub struct Connected {
    pub address: Address,
    /// None where the workspace has no accounts.
    pub session: Option<Session>,
    /// What the person has to know about it.
    pub notice: Option<&'static str>,
}
impl EventEmitter<Connected> for FirstRun {}

/// An error: a text, and the address it names where it names one.
struct Problem {
    text: &'static str,
    address: String,
    /// The address without encryption, where that may be why nothing answered.
    plain: Option<Address>,
}

pub struct FirstRun {
    services: Services,
    input: Entity<InputState>,
    step: Step,
    /// The workspace that stays open while a link asks to connect to another.
    before: Option<Box<Connected>>,
    problem: Option<Problem>,
    /// A link that came while the session of the last start is still looked at, which would be lost to it.
    early: Option<Link>,
    resuming: bool,
    /// Raised by whatever the person does. An answer to an earlier turn is dropped.
    turn: usize,
    stop: Option<Stop>,
    _subscriptions: Vec<Subscription>,
}

fn problem_of(failure: Failure, address: &Address) -> Problem {
    let plain =
        (address.is_private() && !address.is_this_computer()).then(|| address.unencrypted());
    let (text, address, plain) = match failure {
        Failure::Unreachable => ("error.unreachable", address.name(), plain),
        Failure::Untrusted => ("error.untrusted", address.name(), plain),
        Failure::NotAWorkspace => ("error.notAWorkspace", address.name(), None),
        Failure::Elsewhere(to) => ("error.elsewhere", to, None),
        Failure::WorkspaceTooOld => ("error.workspaceTooOld", address.name(), None),
        Failure::ClientTooOld => ("error.clientTooOld", address.name(), None),
        Failure::AnotherAccount => ("error.anotherAccount", address.name(), None),
        Failure::Refused(refusal) => {
            let text = match refusal {
                Refusal::Code | Refusal::Session => "error.code",
                Refusal::Off => "error.off",
                Refusal::Encryption => "error.encryption",
                Refusal::Address | Refusal::Other => "error.refused",
            };
            (text, address.name(), None)
        }
    };
    Problem {
        text,
        address,
        plain,
    }
}

/// A button the tests find by its id.
fn button(id: &'static str) -> Button {
    Button::new(id).debug_selector(|| id.to_owned()).named(id)
}

impl FirstRun {
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = services.language.text("address.placeholder");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        input.update(cx, |input, cx| input.focus(window, cx));
        let entered =
            cx.subscribe_in(
                &input,
                window,
                |this, _, event: &InputEvent, _, cx| match event {
                    InputEvent::PressEnter { .. } => this.submit(cx),
                    InputEvent::Change if this.problem.take().is_some() => cx.notify(),
                    _ => {}
                },
            );
        let mut this = Self {
            services,
            input,
            step: Step::Address,
            before: None,
            problem: None,
            early: None,
            resuming: true,
            turn: 0,
            stop: None,
            _subscriptions: vec![entered],
        };
        this.resume(cx);
        this
    }

    /// Moves on to `step`. Whatever was waited for before no longer counts.
    fn go(&mut self, step: Step, cx: &mut Context<Self>) {
        self.turn += 1;
        if let Some(stop) = self.stop.take() {
            stop.stop();
        }
        self.problem = None;
        self.step = step;
        cx.notify();
    }

    fn fail(&mut self, problem: Problem, cx: &mut Context<Self>) {
        self.go(Step::Address, cx);
        self.problem = Some(problem);
    }

    /// Does blocking work off the main thread, and hands its answer on unless the person has moved on since.
    fn aside<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(Services) -> T + Send + 'static,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let (services, turn) = (self.services.clone(), self.turn);
        let done = cx.background_spawn(async move { work(services) });
        cx.spawn(async move |this, cx| {
            let answer = done.await;
            this.update(cx, |this, cx| {
                if this.turn == turn {
                    then(this, answer, cx);
                }
            })
        })
        .detach_and_log_err(cx);
    }

    /// The session kept from the last start, if there is one that still stands.
    fn resume(&mut self, cx: &mut Context<Self>) {
        self.go(Step::Waiting { text: "working" }, cx);
        self.aside(
            |services| {
                let session = services.vault.kept().ok().flatten()?;
                let stands = services.client.stands(&session);
                if stands == Ok(false) {
                    let _ = services.vault.forget();
                }
                Some((session, stands))
            },
            |this, kept, cx| {
                this.resuming = false;
                match kept {
                    None => this.go(Step::Address, cx),
                    Some((session, Ok(false))) => {
                        let problem = Problem {
                            text: "error.expired",
                            address: session.address().name(),
                            plain: None,
                        };
                        this.fail(problem, cx);
                    }
                    Some((session, stands)) => {
                        let notice = stands.is_err().then_some("connected.offline");
                        this.connected(session.address().clone(), Some(session), notice, cx);
                    }
                }
                if let Some(link) = this.early.take() {
                    this.open_link(link, cx);
                }
            },
            cx,
        );
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.step, Step::Address) {
            return;
        }
        let typed = self.input.read(cx).value();
        match Address::parse(&typed) {
            Ok(address) if address.is_private() => self.find(address, cx),
            Ok(address) => self.go(Step::Plain(address), cx),
            Err(error) => {
                let text = if error == AddressError::Empty {
                    "error.empty"
                } else {
                    "error.invalid"
                };
                self.fail(
                    Problem {
                        text,
                        address: String::new(),
                        plain: None,
                    },
                    cx,
                );
            }
        }
    }

    fn find(&mut self, address: Address, cx: &mut Context<Self>) {
        self.go(Step::Waiting { text: "searching" }, cx);
        let asked = address.clone();
        self.aside(
            move |services| services.client.find(&asked),
            move |this, found, cx| match found {
                Ok((address, found)) if found.sign_in => this.ask(address, cx),
                Ok((address, _)) => this.connected(address, None, None, cx),
                Err(failure) => this.fail(problem_of(failure, &address), cx),
            },
            cx,
        );
    }

    /// Asks the person in their browser, and waits there for the code.
    fn ask(&mut self, address: Address, cx: &mut Context<Self>) {
        let begun = Handover::begin(address.clone())
            .and_then(|handover| Ok((handover.page(&self.services.device)?, handover)));
        let Ok((page, handover)) = begun else {
            return self.fail(
                Problem {
                    text: "error.system",
                    address: String::new(),
                    plain: None,
                },
                cx,
            );
        };
        cx.open_url(&page);
        self.go(
            Step::Browser {
                address: address.clone(),
                page,
            },
            cx,
        );
        self.stop = Some(handover.stop());
        // It may wait for minutes, so it gets a thread of its own and none of the pool's.
        let (answered, answer) = oneshot::channel();
        thread::spawn(move || {
            drop(answered.send(handover.wait(PATIENCE).unwrap_or(Answer::Stopped)))
        });
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            let answer = answer.await.unwrap_or(Answer::Stopped);
            this.update(cx, |this, cx| {
                if this.turn != turn {
                    return;
                }
                cx.activate(true);
                match answer {
                    Answer::Approved { code, verifier } => {
                        let to = address.clone();
                        let connect =
                            move |client: &Client| client.connect(&to, &code, Some(&verifier));
                        this.exchange(address, connect, cx)
                    }
                    Answer::Declined => this.fail(
                        Problem {
                            text: "error.declined",
                            address: String::new(),
                            plain: None,
                        },
                        cx,
                    ),
                    Answer::Stopped => this.go(Step::Address, cx),
                }
            })
        })
        .detach_and_log_err(cx);
    }

    fn exchange(
        &mut self,
        address: Address,
        connect: impl FnOnce(&Client) -> Result<Session, Failure> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.go(Step::Waiting { text: "working" }, cx);
        self.aside(
            move |services| {
                let session = connect(&services.client)?;
                let kept = services.vault.keep(&session).is_ok();
                Ok((session, kept))
            },
            move |this, connected, cx| match connected {
                Ok((session, kept)) => this.connected(
                    address,
                    Some(session),
                    (!kept).then_some("connected.unkept"),
                    cx,
                ),
                Err(failure) => this.fail(problem_of(failure, &address), cx),
            },
            cx,
        );
    }

    fn connected(
        &mut self,
        address: Address,
        session: Option<Session>,
        notice: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        let connected = Connected {
            address,
            session,
            notice,
        };
        // Nobody stays signed in at a workspace this computer has left.
        if let Some(left) = self.before.take().and_then(|before| before.session) {
            let client = self.services.client.clone();
            cx.background_spawn(async move { client.sign_out(&left) })
                .detach();
        }
        cx.emit(connected.clone());
        self.go(Step::Connected(Box::new(connected)), cx);
    }

    /// The page the person is asked on, while they are.
    #[cfg(test)]
    pub fn page(&self) -> Option<String> {
        match &self.step {
            Step::Browser { page, .. } => Some(page.clone()),
            _ => None,
        }
    }

    /// Whether the window is the first run's: always, but for someone who is connected.
    pub fn asks(&self) -> bool {
        !matches!(self.step, Step::Connected(_))
    }

    /// The workspace could not be opened, and nothing of it was kept from the last time.
    pub fn not_opened(&mut self, error: &CallError, cx: &mut Context<Self>) {
        match (&mut self.step, error) {
            (Step::Connected(_), CallError::SignedOut) => self.expired(cx),
            (Step::Connected(connected), _) => {
                connected.notice = Some("connected.offline");
                cx.notify();
            }
            _ => {}
        }
    }

    /// The session ended while the workspace was open.
    pub fn expired(&mut self, cx: &mut Context<Self>) {
        let Step::Connected(connected) = &self.step else {
            return;
        };
        let address = connected.address.name();
        self.go(Step::Waiting { text: "working" }, cx);
        self.aside(
            |services| {
                let _ = services.vault.forget();
            },
            |this, (), cx| {
                let problem = Problem {
                    text: "error.expired",
                    address,
                    plain: None,
                };
                this.fail(problem, cx)
            },
            cx,
        );
    }

    /// Back to the workspace that is open, or to the address.
    fn cancel(&mut self, cx: &mut Context<Self>) {
        match self.before.take() {
            Some(before) => self.go(Step::Connected(before), cx),
            None => self.go(Step::Address, cx),
        }
    }

    /// A link of the page. It is shown and asked about, unless the client is at that address already: then its code
    /// is dropped, unused, and the window opens the place.
    pub fn open_link(&mut self, link: Link, cx: &mut Context<Self>) {
        cx.activate(true);
        if self.resuming {
            self.early = Some(link);
            return;
        }
        match &self.step {
            Step::Connected(connected) if connected.address == link.address => {}
            Step::Connected(connected) => {
                self.before = Some(connected.clone());
                self.go(Step::Link(link), cx)
            }
            _ => self.go(Step::Link(link), cx),
        }
    }

    fn again(&mut self, cx: &mut Context<Self>) {
        if let Step::Connected(connected) = &mut self.step {
            connected.notice = None;
            cx.emit(Connected::clone(connected));
            cx.notify();
        }
    }

    fn follow_link(&mut self, cx: &mut Context<Self>) {
        let Step::Link(link) = &self.step else { return };
        let link = link.clone();
        self.exchange(link.address.clone(), move |client| client.follow(&link), cx);
    }

    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        let Step::Connected(connected) = &self.step else {
            return;
        };
        let session = connected.session.clone();
        self.go(Step::Waiting { text: "working" }, cx);
        self.aside(
            move |services| {
                // The computer forgets the session whether or not the workspace could be told.
                let _ = services.vault.forget();
                session.map(|session| services.client.sign_out(&session))
            },
            |this, _, cx| this.go(Step::Address, cx),
            cx,
        );
    }

    fn text(&self, id: &str) -> SharedString {
        self.services.language.text(id)
    }
    fn text_at(&self, id: &str, address: &str) -> SharedString {
        self.services
            .language
            .text_with(id, &[("address", address.into())])
    }

    fn head(&self, title: &str, lead: Option<SharedString>, cx: &App) -> Div {
        let colors = cx.global::<Look>().colors();
        let title = self.text(title);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("title")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(title.clone())
                    .text_size(px(24.))
                    .line_height(px(32.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            )
            .children(lead.map(|lead| {
                div()
                    .text_color(hsla(colors.on_surface_variant))
                    .child(lead)
            }))
    }

    fn problem(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let problem = self.problem.as_ref()?;
        let colors = cx.global::<Look>().colors();
        let text = self.text_at(problem.text, &problem.address);
        let plain = problem.plain.clone();
        Some(
            div()
                .id("problem")
                .debug_selector(|| "problem".to_owned())
                .role(Role::Alert)
                .aria_label(text.clone())
                .flex()
                .flex_col()
                .gap_2()
                .items_start()
                .p_3()
                .rounded(px(8.))
                .bg(hsla(colors.error_container))
                .text_color(hsla(colors.on_error_container))
                .child(text)
                .when_some(plain, |this, address| {
                    this.child(button("plain").label(self.text("plain.connect")).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.go(Step::Plain(address.clone()), cx)
                        }),
                    ))
                }),
        )
    }

    fn actions(&self, cancel: bool, cx: &mut Context<Self>) -> Div {
        div().flex().justify_end().gap_2().when(cancel, |this| {
            this.child(
                button("cancel")
                    .ghost()
                    .label(self.text("cancel"))
                    .on_click(cx.listener(|this, _, _, cx| this.cancel(cx))),
            )
        })
    }

    fn field(&self, label: &str, value: SharedString, cx: &App) -> Div {
        let colors = cx.global::<Look>().colors();
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(hsla(colors.on_surface_variant))
                    .child(self.text(label)),
            )
            .child(value)
    }

    fn notice(&self, text: SharedString, cx: &App) -> Stateful<Div> {
        let colors = cx.global::<Look>().colors();
        div()
            .id("notice")
            .debug_selector(|| "notice".to_owned())
            .role(Role::Status)
            .aria_label(text.clone())
            .p_3()
            .rounded(px(8.))
            .bg(hsla(colors.primary_container))
            .text_color(hsla(colors.on_primary_container))
            .child(text)
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let column = div().flex().flex_col().gap_6();
        match &self.step {
            Step::Address => column
                .child(self.head("address.title", Some(self.text("address.lead")), cx))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(self.text("address.label")),
                        )
                        .relative()
                        .named("address")
                        .child(
                            Input::new(&self.input)
                                .aria_label(self.text("address.label"))
                                .h(px(40.)),
                        ),
                )
                .children(self.problem(cx))
                .child(
                    self.actions(self.before.is_some(), cx).child(
                        button("continue")
                            .primary()
                            .label(self.text("address.continue"))
                            .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
                    ),
                )
                .into_any_element(),
            Step::Waiting { text } => column
                .child(
                    div()
                        .id("waiting")
                        .role(Role::Status)
                        .aria_label(self.text(text))
                        .child(self.text(text)),
                )
                .child(self.actions(true, cx))
                .into_any_element(),
            Step::Plain(address) => {
                let to = address.clone();
                column
                    .child(self.head(
                        "plain.title",
                        Some(self.text_at("plain.lead", &address.name())),
                        cx,
                    ))
                    .child(
                        self.actions(true, cx).child(
                            button("connect-plain")
                                .primary()
                                .label(self.text("plain.connect"))
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.find(to.clone(), cx)),
                                ),
                        ),
                    )
                    .into_any_element()
            }
            Step::Browser { address, page } => {
                let page = page.clone();
                column
                    .child(self.head(
                        "browser.title",
                        Some(self.text_at("browser.lead", &address.name())),
                        cx,
                    ))
                    .child(
                        self.actions(true, cx).child(
                            button("again")
                                .label(self.text("browser.again"))
                                .on_click(move |_, _, cx| cx.open_url(&page)),
                        ),
                    )
                    .into_any_element()
            }
            Step::Link(link) => {
                // Said here and not on a page of its own: a workspace in the office has an address like this every day.
                let plain = !link.address.is_private();
                column
                    .child(self.head("link.title", Some(self.text("link.lead")), cx))
                    .child(self.field("connected.account", link.account.clone().into(), cx))
                    .child(self.field("connected.address", link.address.to_string().into(), cx))
                    .when(plain, |this| {
                        this.child(
                            self.notice(self.text_at("plain.lead", &link.address.name()), cx),
                        )
                    })
                    .child(
                        self.actions(true, cx).child(
                            button("follow")
                                .primary()
                                .label(self.text(if plain {
                                    "plain.connect"
                                } else {
                                    "link.connect"
                                }))
                                .on_click(cx.listener(|this, _, _, cx| this.follow_link(cx))),
                        ),
                    )
                    .into_any_element()
            }
            Step::Connected(connected) => {
                let person = connected.session.as_ref().map(Session::person);
                let lead = person.is_none().then(|| self.text("connected.everyone"));
                column
                    .child(self.head(
                        if connected.notice.is_some() {
                            "connected.title"
                        } else {
                            "connected.opening"
                        },
                        lead,
                        cx,
                    ))
                    .children(person.map(|person| {
                        self.field("connected.account", person.account().to_owned().into(), cx)
                    }))
                    .children(person.and_then(|person| person.organization()).map(|name| {
                        self.field("connected.organization", name.to_owned().into(), cx)
                    }))
                    .child(self.field("connected.address", connected.address.name().into(), cx))
                    .children(
                        connected
                            .notice
                            .map(|notice| self.notice(self.text(notice), cx)),
                    )
                    .child(
                        self.actions(false, cx)
                            .child(
                                button("sign-out")
                                    .ghost()
                                    .label(self.text(if person.is_some() {
                                        "connected.signOut"
                                    } else {
                                        "connected.other"
                                    }))
                                    .on_click(cx.listener(|this, _, _, cx| this.sign_out(cx))),
                            )
                            .child(
                                button("open")
                                    .primary()
                                    .loading(connected.notice.is_none())
                                    .label(self.text("connected.open"))
                                    .on_click(cx.listener(|this, _, _, cx| this.again(cx))),
                            ),
                    )
                    .into_any_element()
            }
        }
    }
}

impl Render for FirstRun {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.global::<Look>().colors();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(hsla(colors.page))
            .text_color(hsla(colors.on_surface))
            .text_size(px(14.))
            .line_height(px(20.))
            .child(
                div()
                    .w(px(480.))
                    .max_w_full()
                    .p_8()
                    .rounded(px(16.))
                    .border_1()
                    .border_color(hsla(colors.outline_variant))
                    .bg(hsla(colors.surface))
                    .child(self.body(cx)),
            )
    }
}

#[cfg(test)]
#[path = "first_run_test.rs"]
mod tests;
