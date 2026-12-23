//! What of this computer the others are to see: one of its screens, or a window. A system that asks the person itself
//! is left to do so.

use super::{Room, look};
use gpui::{
    App, AppContext, Context, Div, Entity, ObjectFit, Render, RenderImage, Role, SharedString,
    Window, div, img, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use image::{Frame, RgbaImage};
use ows_calls::engine::Shareable;
use ows_ui::{
    Named, Paints, Words,
    parts::{Ask, column, quiet, row, symbol, toast},
};
use std::sync::Arc;

struct Choose {
    found: Vec<(Shareable, Option<Arc<RenderImage>>)>,
    chosen: Option<String>,
}

/// Asks what to share, and shares it.
pub fn ask(room: &Entity<Room>, window: &mut Window, cx: &mut App) {
    let Some(engine) = super::library(cx) else {
        return;
    };
    let (room, found) = (room.clone(), engine.screens());
    window
        .spawn(cx, async move |cx| {
            let found = found.await;
            let _ = cx.update(|window, cx| match found {
                Ok(found) if found.is_empty() => room.read(cx).share(None),
                Ok(found) => choose(room, found, window, cx),
                Err(failure) => toast(cx.text(look::failed(&failure, true)), window, cx),
            });
        })
        .detach();
}

fn choose(room: Entity<Room>, found: Vec<Shareable>, window: &mut Window, cx: &mut App) {
    let drawn = |shareable: &Shareable| {
        let frame = shareable.picture.clone()?;
        let points = Arc::unwrap_or_clone(frame.points);
        let points = RgbaImage::from_raw(frame.width, frame.height, points)?;
        Some(Arc::new(RenderImage::new(vec![Frame::new(points)])))
    };
    let found: Vec<_> = found
        .into_iter()
        .map(|it| (it.clone(), drawn(&it)))
        .collect();
    let chosen = found.first().map(|(it, _)| it.id.clone());
    let view = cx.new(|_| Choose { found, chosen });
    let asked = view.clone();
    Ask::new(cx.text("meet.share.title"), cx.text("meet.share.action"))
        .width(680.)
        .open(
            move |_, _| view.clone().into_any_element(),
            move |_, cx| {
                let chosen = asked.read(cx).chosen.clone();
                if chosen.is_some() {
                    room.read(cx).share(chosen);
                }
                true
            },
            window,
            cx,
        );
}

impl Choose {
    fn part(&self, windows: bool, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let title = if windows {
            "meet.share.windows"
        } else {
            "meet.share.screens"
        };
        let of: Vec<_> = self
            .found
            .iter()
            .filter(|(it, _)| it.window == windows)
            .cloned()
            .collect();
        let any = !of.is_empty();
        let tiles = of.into_iter().map(|(it, picture)| {
            let chosen = self.chosen.as_ref() == Some(&it.id);
            let id = it.id.clone();
            column()
                .id(SharedString::from(format!("share {}", it.id)))
                .role(Role::RadioButton)
                .aria_label(SharedString::from(it.name.clone()))
                .aria_selected(chosen)
                .relative()
                .w(px(196.))
                .p(px(8.))
                .gap(px(8.))
                .rounded(px(12.))
                .border_2()
                .border_color(if chosen {
                    paint.primary
                } else {
                    paint.outline_variant
                })
                .hover(|tile| tile.bg(paint.surface_hover))
                .child(
                    row()
                        .h(px(108.))
                        .justify_center()
                        .rounded(px(8.))
                        .overflow_hidden()
                        .bg(paint.surface_container)
                        .map(|frame| match picture {
                            Some(picture) => {
                                frame.child(img(picture).size_full().object_fit(ObjectFit::Contain))
                            }
                            None => frame.child(symbol("present_to_all").size(px(32.))),
                        }),
                )
                .child(div().truncate().text_size(px(13.)).child(it.name.clone()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.chosen = Some(id.clone());
                    cx.notify();
                }))
                .named(format!("share {}", it.name))
        });
        let tiles: Vec<_> = tiles.collect();
        any.then(|| {
            column()
                .gap(px(8.))
                .child(quiet(cx.text(title), cx))
                .child(row().flex_wrap().items_start().gap(px(12.)).children(tiles))
        })
    }
}
impl Render for Choose {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (screens, windows) = (self.part(false, cx), self.part(true, cx));
        div().max_h(px(440.)).overflow_y_scrollbar().child(
            column()
                .gap(px(20.))
                .child(quiet(cx.text("meet.share.silent"), cx))
                .children(screens)
                .children(windows),
        )
    }
}
