//! Pictures made and changed by the organization's model. They are kept where the person puts them.

use base64::{Engine, engine::general_purpose::STANDARD};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, Image, ImageFormat, IntoElement, ParentElement,
    SharedString, Styled, Window, div, img, px,
};
use gpui_component::{
    Disableable,
    input::{Input, InputState, Textarea, TextareaState},
};
use ows_api::copilot::{ImageEdit, ImageEditInput, ImageGenerate, ImageGenerateInput};
use ows_client::Api;
use ows_ui::{
    Named, Off, Route, Words,
    board::{Board, Body, Reading, Sheet, press, press_first},
    cards::block,
    files,
    parts::{column, field, quiet, row, toast},
    pick::choice_button,
};
use std::sync::Arc;

const SHAPES: [&str; 3] = ["landscape", "square", "portrait"];

/// A picture that was made, as the workspace carries it.
struct Made {
    media_type: String,
    data: String,
    picture: Option<Arc<Image>>,
    alt: String,
    prompt: String,
    edited: bool,
    notices: Vec<String>,
}

fn picture(media_type: &str, data: &str) -> Option<Arc<Image>> {
    let format = ImageFormat::from_mime_type(media_type)?;
    let bytes = STANDARD.decode(data).ok()?;
    Some(Arc::new(Image::from_bytes(format, bytes)))
}

pub struct Images {
    prompt: Entity<TextareaState>,
    style: Entity<InputState>,
    changes: Entity<TextareaState>,
    shape: &'static str,
    made: Option<Made>,
}

impl Images {
    pub fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let mut area = |hint: &str, cx: &mut Context<Board<Self>>| {
            let hint = cx.text(hint);
            cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 6)
                    .placeholder(hint)
            })
        };
        let prompt = area("copilot.bp29.images.promptPlaceholder", cx);
        let changes = area("copilot.bp29.images.editPlaceholder", cx);
        let hint = cx.text("copilot.bp29.images.stylePlaceholder");
        let style = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        Self {
            prompt,
            style,
            changes,
            shape: SHAPES[0],
            made: None,
        }
    }
    fn style(&self, cx: &App) -> Option<String> {
        let style = self.style.read(cx).value().trim().to_owned();
        Some(style).filter(|style| !style.is_empty())
    }
}

fn generate(board: &mut Board<Images>, window: &mut Window, cx: &mut Context<Board<Images>>) {
    let prompt = board.sheet.prompt.read(cx).value().trim().to_owned();
    if prompt.is_empty() || board.busy {
        return;
    }
    let input = ImageGenerateInput {
        prompt,
        style: board.sheet.style(cx),
        shape: Some(board.sheet.shape.into()),
    };
    let work = move |api: &Api| api.call::<ImageGenerate>(&input);
    board.act_then(window, cx, work, |board, made, _, _| {
        board.sheet.made = Some(Made {
            picture: picture(&made.media_type, &made.data),
            media_type: made.media_type,
            data: made.data,
            alt: made.alt,
            prompt: made.prompt,
            edited: false,
            notices: made.notices.unwrap_or_default(),
        });
    });
}

fn edit(board: &mut Board<Images>, window: &mut Window, cx: &mut Context<Board<Images>>) {
    let instructions = board.sheet.changes.read(cx).value().trim().to_owned();
    let Some(before) = board
        .sheet
        .made
        .as_ref()
        .filter(|_| !instructions.is_empty())
    else {
        return;
    };
    let input = ImageEditInput {
        instructions,
        source_prompt: Some(before.prompt.clone()),
        source_data: Some(before.data.clone()),
        style: board.sheet.style(cx),
        shape: Some(board.sheet.shape.into()),
    };
    let work = move |api: &Api| api.call::<ImageEdit>(&input);
    board.act_then(window, cx, work, |board, made, window, cx| {
        board.sheet.made = Some(Made {
            picture: picture(&made.media_type, &made.data),
            media_type: made.media_type,
            data: made.data,
            alt: made.alt,
            prompt: made.prompt,
            edited: true,
            notices: made.notices.unwrap_or_default(),
        });
        let changes = board.sheet.changes.clone();
        changes.update(cx, |field, cx| field.set_value("", window, cx));
    });
}

fn save(board: &mut Board<Images>, window: &mut Window, cx: &mut Context<Board<Images>>) {
    let Some(made) = &board.sheet.made else {
        return;
    };
    let ending = made.media_type.trim_start_matches("image/");
    let ending = ending.split(['+', ';']).next().unwrap_or("png").to_owned();
    let name = format!("{}.{ending}", cx.text("copilot.bp29.images.preview"));
    files::place(
        &name,
        window,
        cx,
        |board: &mut Board<Images>, path, window, cx| {
            let picture = board.sheet.made.as_ref();
            let picture = picture.and_then(|made| made.picture.as_ref());
            let written =
                picture.is_some_and(|picture| std::fs::write(path, &picture.bytes).is_ok());
            let said = if written {
                "copilot.downloaded"
            } else {
                "copilot.own.unwritable"
            };
            toast(cx.text(said), window, cx);
        },
    );
}

impl Sheet for Images {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        ows_ui::board::nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("copilot.bp29.images.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.bp29.images.subtitle"))
    }

    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let sheet = &board.sheet;
        let shapes = SHAPES.map(|shape| {
            let label = cx.text(&format!("copilot.illustration.shape.{shape}"));
            (shape, label)
        });
        let view = cx.entity();
        let shape = choice_button("shape", &sheet.shape, shapes.into(), move |shape, _, cx| {
            view.update(cx, |board, cx| {
                board.sheet.shape = shape;
                cx.notify();
            });
        });
        let make = press_first("make-image", "copilot.bp29.images.generate", cx)
            .loading(board.busy)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| generate(board, window, cx)));
        let prompt = Textarea::new(&sheet.prompt).off(board.busy, cx);
        let asked = column()
            .gap(px(12.))
            .child(field(
                cx.text("copilot.bp29.images.prompt"),
                div().relative().child(prompt).named("prompt"),
                cx,
            ))
            .child(field(
                cx.text("copilot.bp29.images.style"),
                div()
                    .relative()
                    .child(Input::new(&sheet.style))
                    .named("style"),
                cx,
            ))
            .child(field(
                cx.text("copilot.bp29.images.shape"),
                row().child(shape),
                cx,
            ))
            .child(row().child(make));
        let mut parts = vec![asked.into_any_element()];
        parts.extend(sheet.made.as_ref().map(|made| shown(board, made, cx)));
        Body::Parts(parts)
    }
}

fn shown(board: &Board<Images>, made: &Made, cx: &mut Context<Board<Images>>) -> AnyElement {
    let title = if made.edited {
        "editedPreview"
    } else {
        "preview"
    };
    let save = press("save-image", "copilot.own.saveImage", cx)
        .on_click(cx.listener(|board, _, window, cx| save(board, window, cx)));
    let picture = made.picture.clone().map(|picture| {
        div()
            .relative()
            .child(img(picture).max_w_full().max_h(px(420.)).rounded(px(8.)))
            .named("picture")
    });
    let notices = made.notices.iter().map(|notice| quiet(notice, cx));
    let notices: Vec<_> = notices.collect();
    let change = press("edit-image", "copilot.bp29.images.edit", cx)
        .loading(board.busy)
        .disabled(board.busy)
        .on_click(cx.listener(|board, _, window, cx| edit(board, window, cx)));
    let changes = Textarea::new(&board.sheet.changes).off(board.busy, cx);
    block(
        cx.text(&format!("copilot.bp29.images.{title}")),
        Some(SharedString::from(&made.alt)),
        vec![save.into_any_element()],
        cx,
    )
    .children(picture)
    .children(notices)
    .child(field(
        cx.text("copilot.bp29.images.editInstructions"),
        div().relative().child(changes).named("changes"),
        cx,
    ))
    .child(row().child(change))
    .into_any_element()
}
