//! A change to a business definition its owner asks for: what the organization calls something, and the states it can
//! be in. An administrator approves it before it holds. Offered beside the templates to whoever owns a definition.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, Render, Window, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    checkbox::Checkbox,
    input::{Input, InputState, Textarea, TextareaState},
};
use ows_api::Capability;
use ows_ui::{
    Calls, Named, Off, Paints, Route, Words, open,
    parts::{Ask, banner, column, field, pointed, row, toast_problem},
    pick::choice_button,
};
use serde::{Deserialize, Serialize};

/// The definitions this person owns.
pub struct OwnedDefinitions;
impl Capability for OwnedDefinitions {
    const ID: &'static str = "knowledge.ontology.owned";
    type Input = serde_json::Value;
    type Output = Owned;
}
struct Submit;
impl Capability for Submit {
    const ID: &'static str = "knowledge.ontology.submit";
    type Input = Change;
    type Output = Asked;
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Owned {
    workspace: String,
    version: i64,
    pub types: Vec<Term>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Term {
    id: String,
    #[serde(flatten)]
    means: Meaning,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Meaning {
    description: String,
    aliases: Vec<String>,
    states: Vec<String>,
    watch_states: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Change {
    expected_workspace: String,
    version: i64,
    id: String,
    definition: Meaning,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}
#[derive(Deserialize)]
struct Asked {
    id: String,
}

/// The words between commas, of either script.
fn words(text: &str) -> Vec<String> {
    let parts = text.split([',', '\u{ff0c}']).map(str::trim);
    parts
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}
impl Meaning {
    /// What the server takes: so many words, each so long, and none twice.
    fn fits(&self) -> bool {
        let few = |words: &[String], most: usize, long: usize| {
            words.len() <= most
                && words.iter().all(|word| word.chars().count() <= long)
                && (1..words.len()).all(|at| !words[..at].contains(&words[at]))
        };
        few(&self.aliases, 16, 120) && few(&self.states, 32, 80)
    }
}

/// One definition as it is being changed. What is written of one stays while another is looked at.
struct Draft {
    term: Term,
    description: Entity<TextareaState>,
    aliases: Entity<InputState>,
    states: Entity<InputState>,
    reason: Entity<InputState>,
    watched: Vec<String>,
}
impl Draft {
    fn new(term: Term, window: &mut Window, cx: &mut App) -> Self {
        let hint = cx.text("approvals.definition.words");
        let line = |value: String, hint, window: &mut Window, cx: &mut App| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value)
                    .placeholder(hint)
            })
        };
        let means = term.means.clone();
        Self {
            description: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 6)
                    .default_value(means.description)
            }),
            aliases: line(means.aliases.join(", "), hint.clone(), window, cx),
            states: line(means.states.join(", "), hint, window, cx),
            reason: line(String::new(), "".into(), window, cx),
            watched: means.watch_states,
            term,
        }
    }
    fn meaning(&self, cx: &App) -> Meaning {
        let states = words(&self.states.read(cx).value());
        let watched = self.watched.iter().filter(|word| states.contains(word));
        Meaning {
            description: self.description.read(cx).value().trim().to_owned(),
            aliases: words(&self.aliases.read(cx).value()),
            watch_states: watched.cloned().collect(),
            states,
        }
    }
    fn changed(&self, cx: &App) -> bool {
        self.meaning(cx) != self.term.means || !self.reason.read(cx).value().trim().is_empty()
    }
}

struct Definition {
    owned: Owned,
    drafts: Vec<Draft>,
    at: usize,
    busy: bool,
}

/// Asks what should change, and leads to the request it became.
pub fn ask(owned: Owned, window: &mut Window, cx: &mut App) {
    let drafts: Vec<_> = owned
        .types
        .iter()
        .map(|term| Draft::new(term.clone(), window, cx))
        .collect();
    let asked = cx.new(|_| Definition {
        owned,
        drafts,
        at: 0,
        busy: false,
    });
    let (shown, guarded) = (asked.clone(), asked.clone());
    Ask::new(
        cx.text("approvals.definition.title"),
        cx.text("approvals.definition.submit"),
    )
    .careful()
    .width(560.)
    .guard(move |cx| {
        let asked = guarded.read(cx);
        asked.drafts.iter().any(|draft| draft.changed(cx))
    })
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            asked.update(cx, |asked, cx| asked.submit(window, cx));
            false
        },
        window,
        cx,
    );
}
impl Definition {
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = &self.drafts[self.at];
        let definition = draft.meaning(cx);
        let ready = definition != draft.term.means && definition.fits();
        if self.busy || !ready || definition.description.is_empty() {
            let field = draft.description.clone();
            field.update(cx, |field, cx| field.focus(window, cx));
            return;
        }
        let reason = draft.reason.read(cx).value().trim().to_owned();
        let input = Change {
            expected_workspace: self.owned.workspace.clone(),
            version: self.owned.version,
            id: draft.term.id.clone(),
            definition,
            reason: Some(reason).filter(|reason| !reason.is_empty()),
        };
        self.busy = true;
        cx.notify();
        cx.call_in::<Submit>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(asked) => {
                    window.close_dialog(cx);
                    open(Route::of(["requests", &asked.id]), window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }

    fn draw_states(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let draft = &self.drafts[self.at];
        let means = draft.meaning(cx);
        if !means.fits() {
            let paint = cx.paint();
            let invalid = cx.text("approvals.definition.invalid");
            return Some(div().text_color(paint.error).child(invalid).into_any());
        }
        let ticks = means.states.iter().map(|state| {
            let word = state.clone();
            let tick = Checkbox::new(gpui::SharedString::from(format!("watch {state}")))
                .label(state.clone())
                .checked(means.watch_states.contains(state))
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    let watched = &mut this.drafts[this.at].watched;
                    watched.retain(|one| *one != word);
                    if *on {
                        watched.push(word.clone());
                    }
                    cx.notify();
                }));
            pointed(tick, format!("watch {state}"))
        });
        let ticks: Vec<_> = ticks.collect();
        (!ticks.is_empty()).then(|| {
            let ticks = row().flex_wrap().gap(px(14.)).children(ticks);
            field(cx.text("approvals.definition.watch"), ticks, cx).into_any_element()
        })
    }
}
impl Render for Definition {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draft = &self.drafts[self.at];
        let name = |draft: &Draft| match draft.term.means.aliases.first() {
            Some(alias) => format!("{alias} \u{b7} {}", draft.term.id),
            None => draft.term.id.clone(),
        };
        let choices = self.drafts.iter().enumerate();
        let choices = choices
            .map(|(at, draft)| (at, name(draft).into()))
            .collect();
        let this = cx.entity().downgrade();
        let which = choice_button("definition", &self.at, choices, move |at, _, cx| {
            let _ = this.update(cx, |this, cx| {
                this.at = at;
                cx.notify();
            });
        });
        let line = |label: &str, state: &Entity<InputState>, name: &'static str, cx: &App| {
            let input = Input::new(state).off(self.busy, cx);
            let input = div().relative().child(input).named(name);
            field(cx.text(label), input, cx).flex_1()
        };
        let description = Textarea::new(&draft.description).off(self.busy, cx);
        let description = div()
            .relative()
            .child(description)
            .named("definition-means");
        let names = line(
            "approvals.definition.aliases",
            &draft.aliases,
            "definition-names",
            cx,
        );
        let states = line(
            "approvals.definition.states",
            &draft.states,
            "definition-states",
            cx,
        );
        let reason = line(
            "approvals.definition.reason",
            &draft.reason,
            "definition-reason",
            cx,
        );
        let notice = banner("verified_user", cx.text("approvals.definition.notice"), cx);
        column()
            .gap(px(14.))
            .child(notice.rounded(px(8.)))
            .child(field(
                cx.text("approvals.definition.type"),
                row().child(which),
                cx,
            ))
            .child(field(
                cx.text("approvals.definition.description"),
                description,
                cx,
            ))
            .child(row().items_start().gap(px(12.)).child(names).child(states))
            .children(self.draw_states(cx))
            .child(reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_words_between_commas_of_either_script() {
        assert_eq!(words(" Won, Lost\u{ff0c}Open ,, "), ["Won", "Lost", "Open"]);
    }

    #[test]
    fn takes_no_word_twice_and_not_too_many() {
        let states = |states: Vec<String>| Meaning {
            states,
            ..Default::default()
        };
        assert!(states(words("Won, Lost")).fits());
        assert!(!states(words("Won, Lost, Won")).fits());
        assert!(!states((0..33).map(|at| at.to_string()).collect()).fits());
        assert!(!states(vec!["x".repeat(81)]).fits());
    }
}
