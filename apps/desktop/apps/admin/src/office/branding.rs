//! Document branding: the font, color, header and theme a new document begins with.

use crate::common::*;
use ows_api::office::{
    BrandingDefaultsGet, BrandingDefaultsGetInput, BrandingDefaultsGetOutput as Read,
    BrandingDefaultsSet, BrandingDefaultsSetInput,
};

const FONTS: [&str; 9] = [
    "inherit",
    "Arial",
    "Roboto",
    "DM Sans",
    "Google Sans",
    "Georgia",
    "Times New Roman",
    "Courier New",
    "Noto Sans SC",
];
const THEMES: [&str; 3] = ["light", "tinted", "dark"];
const THEME: &str = "admin.office.admin.docMgmt.slideTheme.";

pub struct Branding;
impl Made for Branding {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}
/// What is written for a field, or that it comes from the organization's brand.
fn or_inherited(value: &str, cx: &App) -> SharedString {
    match value {
        "inherit" => cx.text("admin.office.admin.docMgmt.inherit"),
        "none" => cx.text("admin.office.admin.docMgmt.headerNone"),
        value => value.to_owned().into(),
    }
}

impl Sheet for Branding {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["office.branding", admin!("brand")];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| api.call::<BrandingDefaultsGet>(&BrandingDefaultsGetInput {}))
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.office.admin.docMgmt.brandingTitle")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.office.admin.docMgmt.brandingLead"))
    }
    fn actions(_: &Board<Self>, _: &Read, cx: &mut Context<Board<Self>>) -> Parts {
        vec![first("edit", "admin.branding.change", cx, change)]
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let switch = |id: &'static str, label: &str, on: bool, cx: &mut Context<Board<Self>>| {
            let switch = gpui_component::switch::Switch::new(id)
                .checked(on)
                .disabled(board.busy)
                .on_click(cx.listener(move |board, on: &bool, window, cx| {
                    let on = Some(*on);
                    let mut input = BrandingDefaultsSetInput::default();
                    match id {
                        "enabled" => input.enabled = on,
                        "organization" => input.use_org_brand = on,
                        _ => input.sheet_header_style = on,
                    }
                    let said = "admin.office.admin.docMgmt.brandingSaved";
                    board.act(said, window, cx, move |api| {
                        api.call::<BrandingDefaultsSet>(&input)
                    });
                }));
            let switch = div().child(switch).named(id).into_any_element();
            line(None, cx.text(label), [], vec![switch], cx).into_any_element()
        };
        let label = |id: &str| cx.text(&format!("admin.office.admin.docMgmt.{id}"));
        let told = vec![
            (label("fontFamily"), or_inherited(&read.font_family, cx)),
            (label("accentColor"), or_inherited(&read.accent_color, cx)),
            (label("headerText"), or_inherited(&read.header_text, cx)),
            (
                label("slideTheme"),
                cx.text(&format!("{THEME}{}", read.slide_theme)),
            ),
        ];
        let real = &read.effective;
        let header = real.header_text.clone();
        let header = header.unwrap_or_else(|| label("headerNone").to_string());
        let theme = cx.text(&format!("{THEME}{}", real.slide_theme)).to_string();
        let given = [
            ("font", real.font_family.clone().into()),
            ("color", real.accent_color.clone().into()),
            ("header", header.into()),
            ("theme", theme.into()),
        ];
        let summary = cx.text_with("admin.office.admin.docMgmt.effectiveSummary", &given);
        let preview = label("effectivePreview");
        let chosen = label("brandingTitle");
        let switches = vec![
            switch(
                "enabled",
                "admin.office.admin.docMgmt.enableBranding",
                read.enabled,
                cx,
            ),
            switch(
                "organization",
                "admin.office.admin.docMgmt.useOrgBrand",
                read.use_org_brand,
                cx,
            ),
            switch(
                "sheets",
                "admin.office.admin.docMgmt.sheetHeaderStyle",
                read.sheet_header_style,
                cx,
            ),
        ];
        Body::Parts(vec![
            lines(switches, cx).into_any_element(),
            block(chosen, None, vec![], cx)
                .child(facts(told, cx))
                .into_any_element(),
            block(preview, None, vec![], cx)
                .child(summary)
                .into_any_element(),
        ])
    }
}
fn change(board: &mut Board<Branding>, window: &mut Window, cx: &mut Context<Board<Branding>>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let fonts = FONTS.map(|font| Choice::from((font, or_inherited(font, cx))));
    let themes = choices(THEME, THEMES, cx);
    let hint = |id: &str| cx.text(&format!("admin.office.admin.docMgmt.{id}"));
    let (color, header) = (hint("accentPlaceholder"), hint("headerPlaceholder"));
    let form = Form::new(window, cx, |form| {
        let label = "admin.office.admin.docMgmt.fontFamily";
        form.pick("font", label, &read.font_family, fonts.into())
            .line(
                "color",
                "admin.office.admin.docMgmt.accentColor",
                &read.accent_color,
            )
            .hint(color)
            .line(
                "header",
                "admin.office.admin.docMgmt.headerText",
                &read.header_text,
            )
            .hint(header)
            .one(
                "theme",
                "admin.office.admin.docMgmt.slideTheme",
                &read.slide_theme,
                themes,
            );
    });
    let ask = asking("admin.branding.change", "ui.save", cx);
    let said = "admin.office.admin.docMgmt.brandingSaved";
    board.ask(ask, form, said, window, cx, |api, given| {
        api.call::<BrandingDefaultsSet>(&BrandingDefaultsSetInput {
            font_family: given.some("font"),
            accent_color: Some(given.some("color").unwrap_or_else(|| "inherit".into())),
            header_text: Some(given.some("header").unwrap_or_else(|| "none".into())),
            slide_theme: given.some("theme"),
            ..Default::default()
        })
    });
}
