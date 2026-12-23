//! Choosing files of Drive, for a question, a notebook or a study: the last ones first, or the ones a word finds.

use crate::attach::{File, icon_of};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div, prelude::*, px, uniform_list,
};
use gpui_component::{
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
};
use ows_api::drive::{FileSearch, FileSearchInput};
use ows_client::CallError;
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{Ask, column, empty, failed, quiet, row, symbol, waiting_rows},
};
use std::{ops::Range, time::Duration};

struct Choice {
    query: Entity<InputState>,
    found: Loaded<Vec<(File, i64)>>,
    chosen: Vec<File>,
    most: usize,
    /// Raised by each letter: an answer to an older one is out of date.
    turn: usize,
    _typed: Subscription,
}

/// Opens the dialog. `then` is given what was chosen, at most `most`.
pub fn choose(
    most: usize,
    then: impl Fn(Vec<File>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let choice = cx.new(|cx| Choice::new(most, window, cx));
    let shown = choice.clone();
    let then = std::rc::Rc::new(then);
    Ask::new(
        cx.text("copilot.attachments.drivePickerTitle"),
        cx.text("copilot.attachments.add"),
    )
    .width(560.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            let chosen = choice.read(cx).chosen.clone();
            if chosen.is_empty() {
                return false;
            }
            // After the dialog gave the focus back.
            let then = then.clone();
            window.defer(cx, move |window, cx| then(chosen, window, cx));
            true
        },
        window,
        cx,
    );
}

impl Choice {
    fn new(most: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("copilot.sources.find");
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        query.update(cx, |query, cx| query.focus(window, cx));
        let typed = cx.subscribe(&query, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.read(cx);
            }
        });
        let mut this = Self {
            query,
            found: Loaded::Waiting,
            chosen: vec![],
            most,
            turn: 0,
            _typed: typed,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        let wait = Duration::from_millis(if turn == 1 { 0 } else { 200 });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.ask(cx);
                }
            });
        })
        .detach();
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        let turn = self.turn;
        let words = self.query.read(cx).value().trim().to_owned();
        let input = FileSearchInput {
            sort: words.is_empty().then(|| "modifiedAt".into()),
            order: words.is_empty().then(|| "desc".into()),
            query: (!words.is_empty()).then_some(words),
            limit: Some(50),
            ..Default::default()
        };
        cx.call::<FileSearch>(input, move |this, answer, _| {
            if this.turn != turn {
                return;
            }
            this.found.take(answer.map(|answer| {
                let files = answer.files.into_iter();
                let files = files.filter(|file| file.kind != "folder" && file.kind != "drive");
                let files = files.map(|file| {
                    let (id, name, kind) = (file.id, file.name, file.kind);
                    (File { id, name, kind }, file.modified_at as i64)
                });
                files.collect()
            }));
        });
    }

    fn turn_over(&mut self, file: &File, cx: &mut Context<Self>) {
        if self.chosen.contains(file) {
            self.chosen.retain(|chosen| chosen != file);
        } else if self.chosen.len() < self.most {
            self.chosen.push(file.clone());
        }
        cx.notify();
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let files = self.found.ready().map_or(&[][..], Vec::as_slice);
        let shown = range.filter_map(|at| {
            let (file, at_time) = files.get(at)?;
            let chosen = self.chosen.contains(file);
            let one = file.clone();
            let line = row()
                .id(("file", at))
                .relative()
                .h(px(40.))
                .gap(px(10.))
                .px(px(10.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|line| line.bg(cx.paint().surface_hover))
                .child(Checkbox::new(("tick", at)).checked(chosen))
                .child(symbol(icon_of(&file.name, &file.kind)).size(px(20.)))
                .child(div().flex_1().min_w_0().truncate().child(file.name.clone()))
                .child(quiet(cx.clock().short(*at_time), cx))
                .on_click(cx.listener(move |this, _, _, cx| this.turn_over(&one, cx)));
            Some(line.named(format!("file {}", file.name)).into_any_element())
        });
        shown.collect()
    }
}

impl Render for Choice {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = match &self.found {
            Loaded::Waiting => waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => retry(error, cx),
            Loaded::Ready(files) if files.is_empty() => {
                empty("folder", cx.text("copilot.sources.empty"), None, cx).into_any_element()
            }
            Loaded::Ready(files) => uniform_list("files", files.len(), cx.processor(Self::rows))
                .size_full()
                .into_any_element(),
        };
        let note = (self.chosen.len() >= self.most).then(|| {
            let most = [("max", self.most.into())];
            quiet(cx.text_with("copilot.attachments.maxReached", &most), cx)
        });
        column()
            .gap(px(10.))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.query))
                    .named("find-file"),
            )
            .child(div().h(px(320.)).child(list))
            .children(note)
    }
}

fn retry(error: &CallError, cx: &mut Context<Choice>) -> AnyElement {
    failed(error, cx.listener(|this, _, _, cx| this.ask(cx)), cx).into_any_element()
}
