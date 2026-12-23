//! Beginning: where the folder is, and what is kept in it.

use crate::{
    choose::{Choose, whole},
    folder::Folder,
    trouble::unfit,
    view::{SyncFolder, pick, plain},
};
use gpui::{Context, Entity, FontWeight, SharedString, Styled, Window, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_sync::folder::Unfit;
use ows_ui::{
    Named, Paints, Words,
    parts::{column, quiet, row, symbol},
};
use std::path::{Path, PathBuf};

/// What is chosen before there is a synced folder.
pub struct Begin {
    pub folder: PathBuf,
    pub choose: Entity<Choose>,
    room: Option<u64>,
    unfit: Option<Unfit>,
    beginning: bool,
}

impl Begin {
    pub fn new(folder: &Entity<Folder>, cx: &mut Context<SyncFolder>) -> Self {
        let means = folder.read(cx).means.clone();
        let choose = cx.new(|cx| Choose::new(means.remote, &[String::new()], cx));
        cx.observe(&choose, |_, _, cx| cx.notify()).detach();
        Self {
            folder: Folder::at(&means.place),
            choose,
            room: means.files.room(&means.place),
            unfit: None,
            beginning: false,
        }
    }
}

impl SyncFolder {
    fn place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        pick(&self.folder, window, cx, |this, place, _, cx| {
            let room = this.folder.read(cx).means.files.room(&place);
            if let Some(begin) = &mut this.begin {
                (begin.folder, begin.room, begin.unfit) = (Folder::at(&place), room, None);
            }
        });
    }

    /// `merge` takes a folder that has files in it already.
    fn start(&mut self, merge: bool, cx: &mut Context<Self>) {
        let Some(begin) = &mut self.begin else {
            return;
        };
        let places: Vec<_> = begin.choose.read(cx).chosen.iter().cloned().collect();
        if begin.beginning || places.is_empty() {
            return;
        }
        (begin.beginning, begin.unfit) = (true, None);
        let folder = begin.folder.clone();
        let this = cx.weak_entity();
        self.folder.update(cx, |synced, cx| {
            synced.found(folder, places, merge, cx, move |unfit, cx| {
                let _ = this.update(cx, |this, cx| this.began(unfit, cx));
            });
        });
        cx.notify();
    }
    fn began(&mut self, unfit: Option<Unfit>, cx: &mut Context<Self>) {
        match unfit {
            None => {
                self.begin = None;
                cx.emit(crate::Begun);
            }
            Some(unfit) => {
                if let Some(begin) = &mut self.begin {
                    (begin.beginning, begin.unfit) = (false, Some(unfit));
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn begin_part(&self, begin: &Begin, cx: &mut Context<Self>) -> gpui::Div {
        let paint = cx.paint();
        let none = begin.choose.read(cx).chosen.is_empty();
        let whole = whole(begin.choose.read(cx), begin.room, cx);
        let foot = if none {
            Some((cx.text("sync.begin.none"), true))
        } else {
            whole
        };
        let fits = foot.as_ref().is_none_or(|(_, fits)| *fits);
        let merge = matches!(begin.unfit, Some(Unfit::NotEmpty));
        let label = |id| div().font_weight(FontWeight::MEDIUM).child(cx.text(id));
        column()
            .gap(px(20.))
            .child(
                div()
                    .text_color(paint.on_surface_variant)
                    .child(cx.text("sync.begin.lead")),
            )
            .child(
                column()
                    .gap(px(8.))
                    .child(label("sync.begin.where"))
                    .child(
                        row()
                            .gap(px(8.))
                            .p(px(10.))
                            .border_1()
                            .border_color(paint.outline_variant)
                            .rounded(px(8.))
                            .child(symbol("folder").size(px(20.)).flex_none())
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .child(short(&begin.folder)),
                            )
                            .child(
                                Button::new("place")
                                    .outline()
                                    .label(cx.text("sync.begin.change"))
                                    .named("place")
                                    .on_click(
                                        cx.listener(|this, _, window, cx| this.place(window, cx)),
                                    ),
                            ),
                    )
                    .children(
                        begin
                            .unfit
                            .as_ref()
                            .map(|why| plain("warning", unfit(why, cx), cx).named("unfit")),
                    ),
            )
            .child(
                column()
                    .gap(px(8.))
                    .child(label("sync.begin.what"))
                    .child(begin.choose.clone())
                    .children(foot.map(|(text, fits)| {
                        quiet(text, cx).when(!fits, |text| text.text_color(paint.error))
                    })),
            )
            .child(
                row().child(
                    Button::new("begin")
                        .primary()
                        .label(cx.text(if merge {
                            "sync.begin.anyway"
                        } else {
                            "sync.begin"
                        }))
                        .loading(begin.beginning)
                        .disabled(none || !fits || begin.beginning)
                        .named("begin")
                        .on_click(cx.listener(move |this, _, _, cx| this.start(merge, cx))),
                ),
            )
    }
}

/// A path as people read it: their own folder is `~`.
pub fn short(path: &Path) -> SharedString {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let inside = home.and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned));
    match inside {
        Some(inside) => format!("~/{}", inside.display()).into(),
        None => path.display().to_string().into(),
    }
}
