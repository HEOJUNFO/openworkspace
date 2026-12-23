//! A presentation from a few words: first its outline, which the person changes, and then the file.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    Window, div, px,
};
use gpui_component::{
    Disableable,
    input::{Input, InputState, Textarea, TextareaState},
};
use ows_api::copilot::{
    DeckCreate, DeckCreateInput, DeckCreateOutput,
    deck_create::{Outline, Slide},
};
use ows_client::Api;
use ows_ui::{
    Named, Off, Route, Words,
    board::{Board, Body, Reading, Sheet, press, press_first},
    cards::{Tone, block, note},
    open,
    parts::{card, column, field, icon_button, row},
};

/// A slide of the outline while the person changes it.
struct Step {
    title: Entity<InputState>,
    points: Entity<TextareaState>,
}

pub struct Decks {
    about: Entity<TextareaState>,
    name: Entity<InputState>,
    title: Entity<InputState>,
    steps: Vec<Step>,
    /// What was made, until another one is asked for.
    made: Option<(String, String, usize)>,
}

impl Decks {
    pub fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let hint = cx.text("copilot.bp29.decks.instructionsPlaceholder");
        let about = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(hint)
        });
        let hint = cx.text("copilot.bp29.decks.namePlaceholder");
        Self {
            about,
            name: cx.new(|cx| InputState::new(window, cx).placeholder(hint)),
            title: cx.new(|cx| InputState::new(window, cx)),
            steps: vec![],
            made: None,
        }
    }

    fn outline(&self, cx: &App) -> Outline {
        let slides = self.steps.iter().map(|step| {
            let points = step.points.read(cx).value();
            let points = points
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty());
            Slide {
                title: step.title.read(cx).value().trim().to_owned(),
                points: points.map(str::to_owned).collect(),
            }
        });
        Outline {
            title: self.title.read(cx).value().trim().to_owned(),
            slides: slides.collect(),
        }
    }
}

fn step(
    title: &str,
    points: &[String],
    window: &mut Window,
    cx: &mut Context<Board<Decks>>,
) -> Step {
    let (title, points) = (title.to_owned(), points.join("\n"));
    Step {
        title: cx.new(|cx| InputState::new(window, cx).default_value(title)),
        points: cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 8)
                .default_value(points)
        }),
    }
}

/// Asks for an outline, or for the presentation of the one that is there.
fn ask(board: &mut Board<Decks>, apply: bool, window: &mut Window, cx: &mut Context<Board<Decks>>) {
    let sheet = &board.sheet;
    let text = |text: SharedString| Some(text.trim().to_owned()).filter(|text| !text.is_empty());
    let Some(instructions) = text(sheet.about.read(cx).value()) else {
        return;
    };
    let input = DeckCreateInput {
        instructions,
        name: text(sheet.name.read(cx).value()),
        outline: apply.then(|| sheet.outline(cx)),
        apply: Some(apply),
        ..Default::default()
    };
    let work = move |api: &Api| api.call::<DeckCreate>(&input);
    board.act_then(
        window,
        cx,
        work,
        |board, made: DeckCreateOutput, window, cx| {
            let file = made.file.filter(|_| made.applied);
            if let Some(id) = file.as_ref().and_then(|file| file.id.clone()) {
                let name = file
                    .and_then(|file| file.name)
                    .unwrap_or(made.outline.title);
                board.sheet.made = Some((id, name, made.outline.slides.len()));
                board.sheet.steps.clear();
                return;
            }
            board.sheet.made = None;
            let title = made.outline.title;
            let field = board.sheet.title.clone();
            field.update(cx, |field, cx| field.set_value(title, window, cx));
            let slides = made.outline.slides.iter();
            board.sheet.steps = slides
                .map(|slide| step(&slide.title, &slide.points, window, cx))
                .collect();
        },
    );
}

impl Sheet for Decks {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        ows_ui::board::nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("copilot.bp29.decks.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.bp29.decks.subtitle"))
    }

    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let sheet = &board.sheet;
        let mut parts: Vec<AnyElement> = vec![];
        if let Some((id, name, count)) = &sheet.made {
            let given = [("name", name.into()), ("count", (*count).into())];
            let said = cx.text_with("copilot.bp29.decks.created", &given);
            let to = Route::of(["file", id]);
            let button = press_first("open-deck", "copilot.bp29.decks.openDeck", cx)
                .on_click(move |_, window, cx| open(to.clone(), window, cx));
            parts.push(note("check_circle", said, Tone::Good, cx).into_any_element());
            parts.push(row().child(button).into_any_element());
        }
        let about = Textarea::new(&sheet.about).off(board.busy, cx);
        let planned = !sheet.steps.is_empty();
        let label = if planned {
            "copilot.deck.update"
        } else {
            "copilot.bp29.decks.plan"
        };
        let button = if planned { press } else { press_first };
        let plan = button("plan-deck", label, cx)
            .loading(board.busy && !planned)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| ask(board, false, window, cx)));
        parts.push(
            column()
                .gap(px(12.))
                .child(field(
                    cx.text("copilot.bp29.decks.instructions"),
                    div().relative().child(about).named("about"),
                    cx,
                ))
                .child(field(
                    cx.text("copilot.bp29.decks.name"),
                    div()
                        .relative()
                        .child(Input::new(&sheet.name))
                        .named("name"),
                    cx,
                ))
                .child(row().child(plan))
                .into_any_element(),
        );
        if planned {
            parts.push(outline(board, cx));
        }
        Body::Parts(parts)
    }
}

fn outline(board: &Board<Decks>, cx: &mut Context<Board<Decks>>) -> AnyElement {
    let last = board.sheet.steps.len() - 1;
    let steps = board.sheet.steps.iter().enumerate().map(|(at, step)| {
        let number = [("number", (at + 1).into())];
        let words = |id: &str| cx.text_with(&format!("copilot.deck.{id}"), &number);
        let (up, down, delete) = (words("moveUp"), words("moveDown"), words("deleteStep"));
        let (title, points) = (words("stepTitle"), words("stepPoints"));
        let moves = |by: isize| {
            cx.listener(
                move |board: &mut Board<Decks>, _: &gpui::ClickEvent, _, cx| {
                    board.sheet.steps.swap(at, at.wrapping_add_signed(by));
                    cx.notify();
                },
            )
        };
        let up = icon_button(("up", at), "arrow_upward", up)
            .disabled(at == 0 || board.busy)
            .on_click(moves(-1));
        let down = icon_button(("down", at), "arrow_downward", down)
            .disabled(at == last || board.busy)
            .on_click(moves(1));
        let delete = icon_button(("delete", at), "delete", delete)
            .disabled(last == 0 || board.busy)
            .on_click(cx.listener(move |board, _, _, cx| {
                board.sheet.steps.remove(at);
                cx.notify();
            }));
        card(cx)
            .relative()
            .w_full()
            .p(px(12.))
            .gap(px(8.))
            .child(
                row()
                    .gap(px(4.))
                    .child(
                        div().relative().flex_1().child(
                            Input::new(&step.title)
                                .off(board.busy, cx)
                                .aria_label(title),
                        ),
                    )
                    .child(up.named(format!("up {at}")))
                    .child(down.named(format!("down {at}")))
                    .child(delete.named(format!("delete {at}"))),
            )
            .child(
                Textarea::new(&step.points)
                    .off(board.busy, cx)
                    .aria_label(points),
            )
            .named(format!("step {at}"))
            .into_any_element()
    });
    let steps: Vec<_> = steps.collect();
    let add = press("add-step", "copilot.deck.addStep", cx)
        .disabled(board.busy)
        .on_click(cx.listener(|board, _, window, cx| {
            let new = step("", &[], window, cx);
            board.sheet.steps.push(new);
            cx.notify();
        }));
    let named = board.sheet.outline(cx);
    let named = named.slides.iter().all(|slide| !slide.title.is_empty()) && !named.title.is_empty();
    let missing = (!named).then(|| cx.text("copilot.deck.needsTitles"));
    let make = press_first("make-deck", "copilot.bp29.decks.create", cx)
        .loading(board.busy)
        .disabled(board.busy || !named)
        .on_click(cx.listener(|board, _, window, cx| ask(board, true, window, cx)));
    block(cx.text("copilot.bp29.decks.outline"), missing, vec![], cx)
        .child(field(
            cx.text("copilot.deck.planTitle"),
            div()
                .relative()
                .child(Input::new(&board.sheet.title))
                .named("deck-title"),
            cx,
        ))
        .children(steps)
        .child(row().gap(px(8.)).child(add).child(make))
        .into_any_element()
}
