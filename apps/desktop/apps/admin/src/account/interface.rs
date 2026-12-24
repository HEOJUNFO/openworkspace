//! Account, Interface: the layout everyone wears, the colors it comes with, and whether members choose their own.

use crate::common::*;
use gpui::{Hsla, Rgba, Role};
use gpui_component::switch::Switch;
use ows_api::admin::{
    InterfaceGet, InterfaceGetInput, InterfaceGetOutput as View, InterfaceUpdate,
    InterfaceUpdateInput,
    brand_update::ProductName as Change,
    interface_get::{InstalledItem as Pack, Palette},
    interface_update::Palette as Palette2,
};

/// What the organization locks its colors with; the page writes the same words.
const LOCK: &str = "Organization default palette policy";
const SAVED: &str = "admin.interface.saved";

pub struct Interface;
impl Made for Interface {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

fn words_of(pack: &Pack, part: &str, server: &str, cx: &App) -> SharedString {
    let language = Workspace::of(cx).clock.language.tag();
    let own = pack.translations.as_ref();
    let own = own.and_then(|all| all.get(language)?.get(part)?.as_str());
    own.unwrap_or(server).to_owned().into()
}
fn palette_name(pack: &Pack, palette: &Palette, cx: &App) -> SharedString {
    let own = pack.palettes.len() > 1;
    if own && pack.id == "slack" {
        return cx.text(&format!(
            "admin.workspace.appearance.palette.slack.{}",
            palette.id
        ));
    }
    palette.label.clone().into()
}
fn color(written: &str) -> Hsla {
    Rgba::try_from(written).map(Hsla::from).unwrap_or_default()
}

/// A change of the whole organization's layout is asked first: everyone wears it when they next come.
fn change_pack(
    board: &mut Board<Interface>,
    view: &View,
    pack: &Pack,
    window: &mut Window,
    cx: &mut Context<Board<Interface>>,
) {
    let name = words_of(pack, "name", &pack.name, cx);
    let lead = format!(
        "{} {}",
        with("admin.interface.confirmBody", "pack", name, cx),
        cx.text("admin.interface.confirmReloadNote"),
    );
    let words = (
        cx.text("admin.interface.confirmTitle"),
        lead.into(),
        cx.text("admin.interface.confirmApply"),
    );
    let input = InterfaceUpdateInput {
        pack: Some(Change {
            value: Some(Some(pack.id.clone())),
            expected_version: view.parts.pack.version,
        }),
        palette: Some(Palette2 {
            value: Some(Some(pack.default_palette.clone())),
            lock: Some(view.parts.palette.locked.clone()),
            expected_version: view.parts.palette.version,
        }),
        expected_workspace: here(cx),
    };
    board.sure(words, false, SAVED, window, cx, move |api| {
        api.call::<InterfaceUpdate>(&input)
    });
}
fn change_palette(
    board: &mut Board<Interface>,
    view: &View,
    palette: &str,
    locked: bool,
    window: &mut Window,
    cx: &mut Context<Board<Interface>>,
) {
    let input = InterfaceUpdateInput {
        pack: None,
        palette: Some(Palette2 {
            value: Some(Some(palette.to_owned())),
            lock: Some(locked.then(|| LOCK.to_owned())),
            expected_version: view.parts.palette.version,
        }),
        expected_workspace: here(cx),
    };
    board.act(SAVED, window, cx, move |api| {
        api.call::<InterfaceUpdate>(&input)
    });
}

impl Sheet for Interface {
    type Read = View;
    const FOLLOWS: &'static [&'static str] = &[admin!("interface")];

    fn read(&self, _: &Route, _: &App) -> Reading<View> {
        reading(|api| api.call::<InterfaceGet>(&InterfaceGetInput {}))
    }
    fn title(&self, _: Option<&View>, cx: &App) -> SharedString {
        cx.text("admin.interface.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.interface.lead"))
    }
    fn draw(
        board: &Board<Self>,
        view: &View,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let packs = view
            .installed
            .iter()
            .map(|pack| draw_pack(board, view, pack, cx));
        let packs: Parts = packs.collect();
        let mut parts = vec![
            note("info", cx.text("admin.interface.desktop"), Tone::Plain, cx).into_any_element(),
            block(
                cx.text("admin.interface.packHeading"),
                Some(cx.text("admin.interface.packHint")),
                vec![],
                cx,
            )
            .child(
                row()
                    .flex_wrap()
                    .items_stretch()
                    .gap(px(12.))
                    .children(packs),
            )
            .into_any_element(),
        ];
        let now = view
            .installed
            .iter()
            .find(|pack| pack.id == view.parts.pack.value);
        if let Some(pack) = now.filter(|pack| pack.palettes.len() > 1) {
            parts.push(draw_palettes(board, view, pack, cx));
        }
        Body::Parts(parts)
    }
}
fn draw_pack(
    board: &Board<Interface>,
    view: &View,
    pack: &Pack,
    cx: &mut Context<Board<Interface>>,
) -> AnyElement {
    let paint = cx.paint();
    let is_on = pack.id == view.parts.pack.value;
    let name = words_of(pack, "name", &pack.name, cx);
    // A small drawing of where the apps stand: in the bar above, or down the side.
    let bar = color(
        &pack
            .palettes
            .first()
            .map_or("#0b57d0", |palette| &palette.swatch)
            .to_owned(),
    );
    let page = div().flex_1().h_full().bg(paint.surface);
    let picture = if pack.id == "slack" {
        row().child(div().w(px(26.)).h_full().bg(bar)).child(page)
    } else {
        column()
            .child(div().w_full().h(px(14.)).bg(paint.surface_container))
            .child(page.w_full())
    };
    let foot: AnyElement = if is_on {
        state(cx.text("admin.interface.active"), Tone::Good, cx).into_any_element()
    } else {
        let (view, one) = (view.clone(), pack.clone());
        Button::new(SharedString::from(format!("wear {}", pack.id)))
            .outline()
            .small()
            .disabled(board.busy)
            .label(cx.text("admin.interface.confirmApply"))
            .on_click(cx.listener(move |board, _, window, cx| {
                change_pack(board, &view, &one, window, cx);
            }))
            .named(format!("wear {}", pack.id))
            .into_any_element()
    };
    column()
        .relative()
        .w(px(270.))
        .p(px(12.))
        .gap(px(8.))
        .rounded(px(8.))
        .border_1()
        .border_color(if is_on {
            paint.primary
        } else {
            paint.outline_variant
        })
        .child(
            picture
                .w_full()
                .h(px(84.))
                .rounded(px(6.))
                .overflow_hidden()
                .border_1()
                .border_color(paint.outline_variant),
        )
        .child(div().font_weight(FontWeight::MEDIUM).child(name))
        .child(quiet(
            words_of(pack, "description", &pack.description, cx),
            cx,
        ))
        .child(row().child(foot))
        .into_any_element()
}
fn draw_palettes(
    board: &Board<Interface>,
    view: &View,
    pack: &Pack,
    cx: &mut Context<Board<Interface>>,
) -> AnyElement {
    let paint = cx.paint();
    let locked = view.parts.palette.locked.is_some();
    let swatches = pack.palettes.iter().map(|palette| {
        let is_on = palette.id == view.parts.palette.value;
        let name = palette_name(pack, palette, cx);
        let (now, id) = (view.clone(), palette.id.clone());
        row()
            .id(SharedString::from(format!("palette {}", palette.id)))
            .relative()
            .role(Role::RadioButton)
            .aria_label(name.clone())
            .aria_selected(is_on)
            .tab_index(0)
            .focus_visible(|this| this.border_color(paint.primary))
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(8.))
            .border_1()
            .cursor_pointer()
            .border_color(if is_on {
                paint.primary
            } else {
                paint.outline_variant
            })
            .when(is_on, |this| this.bg(paint.primary_container))
            .hover(|this| this.border_color(paint.primary))
            .child(
                div()
                    .size(px(18.))
                    .rounded_full()
                    .bg(color(&palette.swatch)),
            )
            .child(name)
            .on_click(cx.listener(move |board, _, window, cx| {
                change_palette(board, &now, &id, locked, window, cx);
            }))
            .named(format!("palette {}", palette.id))
    });
    let swatches: Vec<_> = swatches.collect();
    let now = view.clone();
    let lock = Switch::new("lock")
        .checked(locked)
        .disabled(board.busy)
        .accessibility_label(cx.text("admin.interface.lockPalette"))
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            change_palette(
                board,
                &now,
                &now.parts.palette.value.clone(),
                *on,
                window,
                cx,
            );
        }));
    let lock = div()
        .relative()
        .child(lock)
        .named("lock")
        .into_any_element();
    block(
        cx.text("admin.interface.paletteHeading"),
        Some(cx.text("admin.interface.paletteHint")),
        vec![],
        cx,
    )
    .child(row().flex_wrap().gap(px(10.)).children(swatches))
    .child(line(
        None,
        cx.text("admin.interface.lockPalette"),
        [cx.text("admin.interface.lockPaletteHint")],
        vec![lock],
        cx,
    ))
    .into_any_element()
}
