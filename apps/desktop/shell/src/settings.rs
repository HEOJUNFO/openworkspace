//! The client's settings: how it looks and which language it speaks, what it tells the person, and their account.
//! What is about the person is kept in the workspace and holds on the page too; what is about this computer stays here.

use crate::{
    computer::{Computer, line},
    notices::CHOICE,
    shell::{Appearance, Ended, palettes},
};
use gpui::{
    AnyElement, AnyView, Context, Div, Entity, EventEmitter, FontWeight, Render, Role,
    SharedString, Window, div, prelude::*, px, rgba,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
    switch::Switch,
};
use ows_api::{
    localization::{
        PreferencesGet, PreferencesGetInput, PreferencesGetOutput, PreferencesUpdate,
        PreferencesUpdateInput,
        preferences_update::{Changes, UiLocale},
    },
    notifications::{
        PreferenceGet, PreferenceGetInput, PreferenceUpdate, PreferenceUpdateInput,
        preference_get::App as Told,
    },
};
use ows_ui::{
    Calls, Loaded, Named, News, Paints, SettingsPart, Words, Workspace,
    offer::leave,
    palette::PALETTES,
    parts::{
        column, confirm, failed, field, quiet, row, side, side_head, side_row, symbol,
        toast_problem, waiting_rows,
    },
    people::person,
    texts::Language,
};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Look,
    Language,
    Notices,
    Computer,
    Account,
}
const PARTS: [(Part, &str, &str, &str); 5] = [
    (Part::Look, "look", "palette", "shell.settings.look"),
    (
        Part::Language,
        "language",
        "language",
        "shell.settings.language",
    ),
    (
        Part::Notices,
        "notices",
        "notifications",
        "shell.settings.notices",
    ),
    (
        Part::Computer,
        "computer",
        "computer",
        "shell.settings.computer",
    ),
    (
        Part::Account,
        "account",
        "account_circle",
        "shell.settings.account",
    ),
];

pub struct Settings {
    part: Part,
    /// The page of an app that is open instead of a part, and that app's view, made once.
    added: Option<&'static str>,
    views: HashMap<&'static str, AnyView>,
    preferences: PreferencesGetOutput,
    told: Loaded<Vec<Told>>,
    computer: Entity<Computer>,
    changing: bool,
    _subscription: gpui::Subscription,
}
impl EventEmitter<Ended> for Settings {}

impl Settings {
    pub fn new(preferences: PreferencesGetOutput, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let hub = Workspace::hub(cx);
        let _subscription = cx.subscribe(&hub, |this, _, news: &News, cx| match news {
            News::Event(event) if event.kind == "notifications.preference.changed" => this.read(cx),
            News::Reread => this.read(cx),
            _ => {}
        });
        let mut this = Self {
            part: Part::Look,
            added: None,
            views: HashMap::new(),
            preferences,
            told: Loaded::Waiting,
            computer: cx.new(Computer::new),
            changing: false,
            _subscription,
        };
        this.read(cx);
        this
    }

    /// Opens one of the parts, the client's own or an app's, by its id: `settings/<part>`.
    pub fn show(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((part, ..)) = PARTS.into_iter().find(|(_, own, ..)| *own == id) {
            (self.part, self.added) = (part, None);
        } else if let Some(part) = SettingsPart::all(cx).into_iter().find(|it| it.id == id) {
            let view = || (part.view)(window, cx);
            self.views.entry(part.id).or_insert_with(view);
            self.added = Some(part.id);
        }
        cx.notify();
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<PreferenceGet>("", PreferenceGetInput::default(), |this, answer, _| {
            this.told.take(answer.map(|answer| answer.apps));
        });
        cx.read::<PreferencesGet>("", PreferencesGetInput::default(), |this, answer, _| {
            if let Ok(answer) = answer {
                this.preferences = answer;
            }
        });
    }

    fn look(&mut self, change: impl FnOnce(&mut Appearance), cx: &mut Context<Self>) {
        let store = Workspace::of(cx).store.clone();
        let mut look = Appearance::kept(&store);
        change(&mut look);
        look.keep(&store);
        look.apply(cx);
        cx.notify();
    }

    /// The language is the person's in the whole workspace: the page and what the server writes follow.
    fn speak(&mut self, language: Language, window: &Window, cx: &mut Context<Self>) {
        if self.changing || language == cx.language() {
            return;
        }
        self.changing = true;
        let changes = Changes {
            ui_locale: Some(UiLocale {
                value: language.tag().to_owned(),
                expected_version: self.preferences.preferences.ui_locale.version,
            }),
            ..Default::default()
        };
        let input = PreferencesUpdateInput {
            changes,
            ..Default::default()
        };
        cx.call_in::<PreferencesUpdate>(window, input, move |this, answer, window, cx| {
            this.changing = false;
            match answer {
                Ok(_) => {
                    this.read(cx);
                    Workspace::speak(language, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn tell(&mut self, app: String, on: bool, window: &Window, cx: &mut Context<Self>) {
        for told in self.told.ready_mut().into_iter().flatten() {
            if told.app == app {
                told.in_app = on;
            }
        }
        let input = PreferenceUpdateInput {
            app,
            in_app: Some(on),
            ..Default::default()
        };
        cx.call_in::<PreferenceUpdate>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
                this.read(cx);
            }
        });
        cx.notify();
    }

    fn look_part(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let kept = Appearance::kept(&Workspace::of(cx).store);
        let modes = [
            ("shell.look.system", "tune", None),
            ("shell.look.light", "light_mode", Some(false)),
            ("shell.look.dark", "dark_mode", Some(true)),
        ];
        let modes: Vec<_> = modes
            .into_iter()
            .map(|(label, icon, dark)| {
                let button = Button::new(label)
                    .icon(symbol(icon))
                    .label(cx.text(label))
                    .named(label);
                if kept.dark == dark {
                    button.primary()
                } else {
                    button
                }
                .on_click(cx.listener(move |this, _, _, cx| this.look(|look| look.dark = dark, cx)))
            })
            .collect();
        let dark = cx.global::<ows_ui::Look>().dark;
        let swatches: Vec<_> = palettes(cx)
            .into_iter()
            .zip(PALETTES)
            .map(|((id, name), palette)| {
                let colors = palette.colors(dark);
                let chosen = kept.palette == id;
                column()
                    .id(id)
                    .role(Role::RadioButton)
                    .aria_label(name.clone())
                    .aria_selected(chosen)
                    .relative()
                    .w(px(132.))
                    .rounded(px(10.))
                    .overflow_hidden()
                    .border_2()
                    .border_color(if chosen {
                        paint.primary
                    } else {
                        paint.outline_variant
                    })
                    .cursor_pointer()
                    .child(
                        div()
                            .flex()
                            .h(px(72.))
                            .bg(rgba(colors.surface))
                            .child(div().w(px(22.)).h_full().bg(rgba(colors.chrome)))
                            .child(div().w(px(40.)).h_full().bg(rgba(colors.chrome_container)))
                            .child(
                                column()
                                    .p(px(8.))
                                    .gap(px(5.))
                                    .child(
                                        div()
                                            .w(px(40.))
                                            .h(px(6.))
                                            .rounded_full()
                                            .bg(rgba(colors.on_surface_variant)),
                                    )
                                    .child(
                                        div()
                                            .w(px(28.))
                                            .h(px(6.))
                                            .rounded_full()
                                            .bg(rgba(colors.outline_variant)),
                                    )
                                    .child(
                                        div()
                                            .w(px(24.))
                                            .h(px(12.))
                                            .rounded(px(3.))
                                            .bg(rgba(colors.primary)),
                                    ),
                            ),
                    )
                    .child(
                        row()
                            .h(px(34.))
                            .px(px(10.))
                            .justify_between()
                            .child(name)
                            .when(chosen, |foot| {
                                foot.child(symbol("check").size(px(18.)).text_color(paint.primary))
                            }),
                    )
                    .named(format!("palette {id}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.look(|look| look.palette = id.to_owned(), cx)
                    }))
            })
            .collect();
        column()
            .gap(px(20.))
            .child(section(
                cx.text("shell.look.mode"),
                row().gap(px(8.)).children(modes),
            ))
            .child(section(
                cx.text("shell.look.palette"),
                div().flex().flex_wrap().gap(px(12.)).children(swatches),
            ))
            .child(quiet(cx.text("shell.look.here"), cx))
    }

    fn language_part(&self, cx: &mut Context<Self>) -> Div {
        let now = cx.language();
        let locked = self.preferences.preferences.ui_locale.locked.is_some();
        let languages: Vec<_> = Language::ALL
            .into_iter()
            .map(|language| {
                let button = Button::new(language.tag())
                    .label(language.name())
                    .disabled(locked)
                    .named(format!("language {}", language.tag()));
                if now == language {
                    button.primary()
                } else {
                    button
                }
                .on_click(cx.listener(move |this, _, window, cx| this.speak(language, window, cx)))
            })
            .collect();
        let context = &self.preferences.context;
        let zone = Workspace::of(cx)
            .clock
            .zone
            .iana_name()
            .unwrap_or("UTC")
            .to_owned();
        column()
            .gap(px(20.))
            .child(section(
                cx.text("shell.settings.language"),
                row().gap(px(8.)).children(languages),
            ))
            .child(field(cx.text("shell.language.zone"), zone, cx))
            .child(field(
                cx.text("shell.language.format"),
                context.format_locale.clone(),
                cx,
            ))
            .child(quiet(
                cx.text(if locked {
                    "shell.language.locked"
                } else {
                    "shell.language.lead"
                }),
                cx,
            ))
    }

    fn notices_part(&self, cx: &mut Context<Self>) -> Div {
        let store = Workspace::of(cx).store.clone();
        let system = store.choice(CHOICE).unwrap_or(true);
        let here = line(
            cx.text("shell.notices.system"),
            Some(cx.text("shell.notices.system.lead")),
            Switch::new("system")
                .checked(system)
                .accessibility_label(cx.text("shell.notices.system"))
                .on_click(cx.listener(move |_, on: &bool, _, cx| {
                    store.choose(CHOICE, on);
                    cx.notify();
                })),
            "switch system",
            cx,
        );
        let apps: AnyElement = match &self.told {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(apps) => {
                let mut lines: Vec<_> = apps
                    .iter()
                    // An app the client has no name for is one the page alone knows.
                    .filter_map(|told| {
                        let name = cx.language().text_if(&format!("shell.told.{}", told.app))?;
                        Some((name, told.app.clone(), told.in_app))
                    })
                    .collect();
                lines.sort_by(|a, b| a.0.cmp(&b.0));
                let lines = lines.into_iter().map(|(name, app, on)| {
                    let changed = app.clone();
                    let switch = Switch::new(SharedString::from(app.clone()))
                        .checked(on)
                        .accessibility_label(name.clone())
                        .on_click(cx.listener(move |this, on: &bool, window, cx| {
                            this.tell(changed.clone(), *on, window, cx)
                        }));
                    line(name, None, switch, format!("switch {app}"), cx)
                });
                column()
                    .children(lines.collect::<Vec<_>>())
                    .into_any_element()
            }
        };
        column()
            .gap(px(20.))
            .child(here)
            .child(section(cx.text("shell.notices.apps"), apps))
    }

    fn account_part(&self, cx: &mut Context<Self>) -> Div {
        let workspace = Workspace::of(cx);
        let (me, address) = (workspace.me.clone(), workspace.api.address().clone());
        let page = address.to_string();
        column()
            .gap(px(20.))
            .child(
                row()
                    .gap(px(14.))
                    .child(person(
                        &me.user.id,
                        me.user.name.clone(),
                        me.user.picture.clone(),
                        56.,
                        cx,
                    ))
                    .child(
                        column()
                            .child(
                                div()
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(me.user.name.clone()),
                            )
                            .children(me.user.email.clone().map(|email| quiet(email, cx))),
                    ),
            )
            .children(me.workspace.as_ref().map(|organization| {
                field(
                    cx.text("shell.account.organization"),
                    organization.name.clone(),
                    cx,
                )
            }))
            .child(field(cx.text("shell.account.address"), address.name(), cx))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        Button::new("page")
                            .icon(symbol("open_in_new"))
                            .label(cx.text("shell.account.page"))
                            .on_click(move |_, _, cx| cx.open_url(&page)),
                    )
                    .child(
                        Button::new("sign-out")
                            .icon(symbol("logout"))
                            .label(cx.text("shell.account.signOut"))
                            .named("sign-out")
                            .on_click(cx.listener(|_, _, window, cx| {
                                let this = cx.entity();
                                confirm(
                                    cx.text("shell.account.signOut.title"),
                                    cx.text("shell.account.signOut.lead"),
                                    cx.text("shell.account.signOut"),
                                    false,
                                    move |window, cx| {
                                        let this = this.clone();
                                        leave(window, cx, move |_, cx| {
                                            this.update(cx, |_, cx| cx.emit(Ended::SignOut));
                                        });
                                    },
                                    window,
                                    cx,
                                );
                            })),
                    ),
            )
    }
}

impl Settings {
    fn own_part(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (_, id, _, title) = PARTS[self.part as usize];
        let body = match self.part {
            Part::Look => self.look_part(cx),
            Part::Language => self.language_part(cx),
            Part::Notices => self.notices_part(cx),
            Part::Computer => div().child(self.computer.clone()),
            Part::Account => self.account_part(cx),
        };
        column()
            .id(id)
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scrollbar()
            .child(
                column()
                    .max_w(px(760.))
                    .p(px(28.))
                    .gap(px(20.))
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text(title)),
                    )
                    .child(body),
            )
    }
}

fn section(title: SharedString, content: impl IntoElement) -> Div {
    column()
        .gap(px(10.))
        .child(div().font_weight(FontWeight::MEDIUM).child(title))
        .child(content)
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let parts: Vec<_> = PARTS
            .into_iter()
            .map(|(part, id, icon, label)| {
                side_row(id, self.added.is_none() && self.part == part, cx)
                    .aria_label(cx.text(label))
                    .child(symbol(icon).size(px(20.)))
                    .child(cx.text(label))
                    .named(format!("settings {id}"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        (this.part, this.added) = (part, None);
                        cx.notify();
                    }))
            })
            .collect();
        let added: Vec<_> = SettingsPart::all(cx)
            .into_iter()
            .map(|part| {
                side_row(part.id, self.added == Some(part.id), cx)
                    .aria_label(cx.text(part.name))
                    .child(symbol(part.icon).size(px(20.)))
                    .child(cx.text(part.name))
                    .named(format!("settings {}", part.id))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show(part.id, window, cx);
                    }))
            })
            .collect();
        let view = self.added.and_then(|id| self.views.get(id)).cloned();
        let content = match view {
            Some(view) => div()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(view)
                .into_any_element(),
            None => self.own_part(cx).into_any_element(),
        };
        div()
            .flex()
            .size_full()
            .child(
                side(cx)
                    .child(side_head(cx.text("shell.settings"), div()))
                    .children(parts)
                    .children(added),
            )
            .child(content)
    }
}
