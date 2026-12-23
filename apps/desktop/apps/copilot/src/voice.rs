//! How the person speaks to Copilot and how it answers aloud. The words are taken in the browser until the client
//! records itself. What is set here holds there as well.

use crate::scheduled::setting_row;
use gpui::{AnyElement, App, Context, IntoElement, ParentElement, SharedString, Window};
use gpui_component::{Disableable, switch::Switch};
use ows_api::{
    copilot::{SpeechGet, SpeechGetInput, SpeechGetOutput, SpeechSet, SpeechSetInput},
    models::{VoiceGet, VoiceGetInput, VoiceGetOutput, VoiceSet, VoiceSetInput},
};
use ows_ui::{
    Route, Words,
    board::{Board, Body, Reading, Sheet, press, reading},
    cards::{Tone, block, facts, note},
    form::{Form, choices},
    parts::Ask,
    workspace::open_in_browser,
};

/// `COPILOT_VOICE_USE` of platform/core/src/voice.ts.
const USE: &str = concat!("copilot.", "voice");
/// The longest silence that ends what is said, in seconds.
const LONGEST: i64 = 10;

pub struct Voice;

pub struct Heard {
    voice: VoiceGetOutput,
    speech: SpeechGetOutput,
}

impl Sheet for Voice {
    type Read = Heard;
    const FOLLOWS: &'static [&'static str] = &["models.voice.", "copilot.speech."];

    fn read(&self, _: &Route, _: &App) -> Reading<Heard> {
        reading(|api| {
            let input = VoiceGetInput {
                r#use: USE.into(),
                ..Default::default()
            };
            Ok(Heard {
                voice: api.call::<VoiceGet>(&input)?,
                speech: api.call::<SpeechGet>(&SpeechGetInput::default())?,
            })
        })
    }
    fn title(&self, _: Option<&Heard>, cx: &App) -> SharedString {
        cx.text("copilot.settings.tab.voice")
    }

    fn draw(
        board: &Board<Self>,
        read: &Heard,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        Body::Parts(vec![
            dictation(board, &read.voice, cx),
            reading_aloud(board, &read.speech, cx),
        ])
    }
}

fn dictation(
    board: &Board<Voice>,
    voice: &VoiceGetOutput,
    cx: &mut Context<Board<Voice>>,
) -> AnyElement {
    let language = voice.language.as_ref().map(SharedString::from);
    let language =
        language.unwrap_or_else(|| cx.text("copilot.settings.voice.languagePlaceholder"));
    let seconds = voice.silence_seconds as i64;
    let silence = match seconds {
        0 => cx.text("copilot.hear.never"),
        seconds => cx.text_with(
            "copilot.settings.voice.seconds",
            &[("count", seconds.into())],
        ),
    };
    let set = facts(
        vec![
            (cx.text("copilot.hear.language"), language),
            (
                cx.text("copilot.hear.ending"),
                cx.text(&format!("copilot.hear.{}", voice.ending)),
            ),
            (cx.text("copilot.hear.silence"), silence),
        ],
        cx,
    );
    let missing = (voice.state != "ready").then(|| {
        let reason = voice.reason.as_ref().map(SharedString::from);
        let reason = reason.unwrap_or_else(|| cx.text("copilot.hear.unavailable"));
        note("info", reason, Tone::Look, cx)
    });
    let (before, may) = (voice.clone(), voice.may.clone());
    let change = press("change-voice", "copilot.own.change", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            change(board, &before, (may.ending, may.silence), window, cx);
        }));
    let speak = press("speak", "copilot.own.speak", cx)
        .on_click(|_, _, cx| open_in_browser(&Route::of(["copilot"]), cx));
    block(
        cx.text("copilot.settings.voice.dictationTitle"),
        Some(cx.text("copilot.own.dictationLead")),
        vec![speak.into_any_element(), change.into_any_element()],
        cx,
    )
    .children(missing)
    .child(set)
    .into_any_element()
}

fn change(
    board: &mut Board<Voice>,
    voice: &VoiceGetOutput,
    (ending, silence): (bool, bool),
    window: &mut Window,
    cx: &mut Context<Board<Voice>>,
) {
    let form = Form::new(window, cx, |form| {
        let hint = form
            .app()
            .text("copilot.settings.voice.languagePlaceholder");
        let language = voice.language.clone().unwrap_or_default();
        form.line("language", "copilot.hear.language", &language)
            .hint(hint)
            .help("copilot.settings.voice.languageHint");
        // What the organization decides is not asked for.
        if ending {
            let endings = choices("copilot.hear.", ["review", "send"], form.app());
            form.one("ending", "copilot.hear.ending", &voice.ending, endings);
        }
        if silence {
            let seconds = (0..=LONGEST).map(|count| {
                let name = match count {
                    0 => form.app().text("copilot.hear.never"),
                    count => {
                        let given = [("count", count.into())];
                        form.app()
                            .text_with("copilot.settings.voice.seconds", &given)
                    }
                };
                (count.to_string(), name).into()
            });
            let seconds = seconds.collect();
            let set = (voice.silence_seconds as i64).to_string();
            form.one("silence", "copilot.hear.silence", &set, seconds);
        }
    });
    let ask = Ask::new(
        cx.text("copilot.settings.voice.dictationTitle"),
        cx.text("copilot.profile.save"),
    );
    board.ask(
        ask,
        form,
        "copilot.settings.voice.saved",
        window,
        cx,
        |api, given| {
            api.call::<VoiceSet>(&VoiceSetInput {
                r#use: USE.into(),
                language: Some(given.some("language")),
                ending: given.some("ending"),
                silence_seconds: given.whole("silence").map(Some),
                engine: None,
            })
        },
    );
}

fn reading_aloud(
    board: &Board<Voice>,
    speech: &SpeechGetOutput,
    cx: &mut Context<Board<Voice>>,
) -> AnyElement {
    let switch = Switch::new("read-aloud")
        .checked(speech.read_aloud)
        .disabled(board.busy || !speech.may.read_aloud)
        .on_click(cx.listener(|board, on: &bool, window, cx| {
            let input = SpeechSetInput {
                read_aloud: Some(*on),
            };
            board.act("copilot.settings.voice.saved", window, cx, move |api| {
                api.call::<SpeechSet>(&input)
            });
        }));
    let locked = (!speech.may.read_aloud)
        .then(|| note("lock", cx.text("copilot.read.locked"), Tone::Plain, cx));
    block(
        cx.text("copilot.settings.voice.readingTitle"),
        Some(cx.text("copilot.own.readingLead")),
        vec![],
        cx,
    )
    .child(setting_row(
        "copilot.read.always",
        switch.into_any_element(),
        "read-aloud",
        cx,
    ))
    .children(locked)
    .into_any_element()
}
