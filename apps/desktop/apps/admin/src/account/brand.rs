//! Account, Brand: the workspace as the organization's own: its names, pictures, color, font and shape, and the links
//! to its other systems.

use crate::common::*;
use base64::Engine as _;
use gpui::{Hsla, Rgba};
use ows_api::admin::{
    BrandColorCheck, BrandColorCheckInput, BrandColorCheckOutput as Measured, BrandImageSet,
    BrandImageSetInput, BrandSettingsGet, BrandSettingsGetInput, BrandSettingsGetOutput as Read,
    BrandUpdate, BrandUpdateInput,
    brand_get::{Logo, NavigationItem as Link},
    brand_settings_get::Name as Part,
    brand_update::{Changes, Color, Logo as Without, ProductName as Words2, ValueItem},
};
use ows_ui::picture::picture;
use std::{fs, path::Path};

const FONTS: [&str; 3] = ["default", "system", "serif"];
const SHAPES: [&str; 3] = ["default", "soft", "square"];
/// The pictures that stand for the organization everywhere, and those for one place alone.
const SHARED: [&str; 2] = ["sharedLogo", "sharedLogoDark"];
const PLACES: [&str; 7] = [
    "favicon",
    "signInLogo",
    "signInLogoDark",
    "logo",
    "logoDark",
    "mark",
    "markDark",
];
const SAVED: &str = "admin.brand.saved";
/// The organization whose brand the page for signing in wears.
const DEFAULT_ORGANIZATION: &str = "default";

pub struct Brand {
    places_open: bool,
}
impl Made for Brand {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self { places_open: false }
    }
}

fn part<'a>(read: &'a Read, slot: &str) -> (&'a Part, Option<&'a Logo>) {
    let (parts, brand) = (&read.parts, &read.brand);
    match slot {
        "sharedLogo" => (&parts.shared_logo, brand.shared_logo.as_ref()),
        "sharedLogoDark" => (&parts.shared_logo_dark, brand.shared_logo_dark.as_ref()),
        "favicon" => (&parts.favicon, brand.favicon.as_ref()),
        "signInLogo" => (&parts.sign_in_logo, brand.sign_in_logo.as_ref()),
        "signInLogoDark" => (&parts.sign_in_logo_dark, brand.sign_in_logo_dark.as_ref()),
        "logoDark" => (&parts.logo_dark, brand.logo_dark.as_ref()),
        "mark" => (&parts.mark, brand.mark.as_ref()),
        "markDark" => (&parts.mark_dark, brand.mark_dark.as_ref()),
        _ => (&parts.logo, brand.logo.as_ref()),
    }
}
/// The change that takes a picture away.
fn without(slot: &str, expected_version: i64) -> Changes {
    let (mut changes, gone) = (Changes::default(), Some(Without { expected_version }));
    match slot {
        "sharedLogo" => changes.shared_logo = gone,
        "sharedLogoDark" => changes.shared_logo_dark = gone,
        "favicon" => changes.favicon = gone,
        "signInLogo" => changes.sign_in_logo = gone,
        "signInLogoDark" => changes.sign_in_logo_dark = gone,
        "logoDark" => changes.logo_dark = gone,
        "mark" => changes.mark = gone,
        "markDark" => changes.mark_dark = gone,
        _ => changes.logo = gone,
    }
    changes
}
fn update(api: &Api, changes: Changes, expected_workspace: Option<String>) -> Answer<()> {
    api.call::<BrandUpdate>(&BrandUpdateInput {
        changes,
        expected_workspace,
    })?;
    Ok(())
}
fn source(part: &Part, cx: &App) -> SharedString {
    cx.text(match part.source.as_str() {
        "file" => "admin.source.file",
        "environment" => "admin.source.environment",
        "organization" => "admin.source.organization",
        _ => "admin.source.default",
    })
}

fn change_names(
    board: &mut Board<Brand>,
    read: &Read,
    window: &mut Window,
    cx: &mut Context<Board<Brand>>,
) {
    let own = |part: &Part| part.value.as_str().unwrap_or_default().to_owned();
    let (product, name) = (own(&read.parts.product_name), own(&read.parts.name));
    let sample = cx.text("admin.workspace.brand.name");
    let form = Form::new(window, cx, |form| {
        form.line("product", "admin.brand.productName", &product)
            .hint(sample)
            .help("admin.brand.productHint")
            .line("name", "admin.brand.name", &name)
            .help("admin.brand.nameHint");
    });
    let (read, here) = (read.clone(), here(cx));
    let ask = asking("admin.brand.entry", "admin.save", cx);
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let changed = |field: &str, now: &str, part: &Part| {
            let value = given.some(field);
            (value.as_deref().unwrap_or_default() != now).then_some(Words2 {
                value: Some(value),
                expected_version: part.version,
            })
        };
        let changes = Changes {
            product_name: changed("product", &product, &read.parts.product_name),
            name: changed("name", &name, &read.parts.name),
            ..Default::default()
        };
        if changes.product_name.is_none() && changes.name.is_none() {
            return Ok(());
        }
        update(api, changes, here.clone())
    });
}

/// The color is measured before it is worn: text has to be readable on it and in it.
fn change_look(
    board: &mut Board<Brand>,
    read: &Read,
    window: &mut Window,
    cx: &mut Context<Board<Brand>>,
) {
    let own = |part: &Part, none: &str| part.value.as_str().unwrap_or(none).to_owned();
    let (parts, color) = (&read.parts, own(&read.parts.color, ""));
    let (font, shape) = (own(&parts.font, "default"), own(&parts.shape, "default"));
    let fonts = choices("admin.brand.font.", FONTS, cx);
    let shapes = choices("admin.brand.shape.", SHAPES, cx);
    let form = Form::new(window, cx, |form| {
        form.line("color", "admin.brand.color", &color)
            .hint("#0b57d0")
            .help("admin.brand.colorHint")
            .one("font", "admin.brand.font", &font, fonts)
            .help("admin.brand.fontHint")
            .one("shape", "admin.brand.shape", &shape, shapes)
            .help("admin.brand.shapeHint");
    });
    let (read, here) = (read.clone(), here(cx));
    let said = Refusals::new(cx);
    let ask = asking("admin.brand.organization", "admin.save", cx);
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let wanted = given.some("color").map(|color| color.trim().to_lowercase());
        if let Some(color) = wanted.as_ref().filter(|wanted| **wanted != color) {
            said.check(api, color)?;
        }
        let parts = &read.parts;
        let changed = |value: Option<String>, now: &str, part: &Part| {
            let is_new = value.as_deref().unwrap_or_default() != now;
            is_new.then(|| Color {
                value: Some(value.map_or(Value::Null, Value::from)),
                expected_version: part.version,
            })
        };
        let changes = Changes {
            color: changed(wanted, &color, &parts.color),
            font: changed(given.some("font"), &font, &parts.font),
            shape: changed(given.some("shape"), &shape, &parts.shape),
            ..Default::default()
        };
        if changes == Changes::default() {
            return Ok(());
        }
        update(api, changes, here.clone())
    });
}
/// What is said of a color that cannot be read, gathered before the check, which runs aside.
struct Refusals {
    form: SharedString,
    on_tint: SharedString,
    under_white: SharedString,
    nearest: SharedString,
}
impl Refusals {
    fn new(cx: &App) -> Self {
        let blank = |id: &str, names: &[&'static str]| {
            let given: Vec<_> = names
                .iter()
                .map(|name| (*name, format!("<{name}>").into()))
                .collect();
            cx.text_with(id, &given)
        };
        let ratio = ["ratio", "needed"];
        Self {
            form: cx.text("admin.brand.colorForm"),
            on_tint: blank("admin.brand.colorUnreadableOnTint", &ratio),
            under_white: blank("admin.brand.colorUnreadableUnderWhite", &ratio),
            nearest: blank("admin.brand.colorUseNearest", &["color"]),
        }
    }
    fn check(&self, api: &Api, color: &str) -> Answer<()> {
        let digits = color.strip_prefix('#').unwrap_or_default();
        if digits.len() != 6 || !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
            return Err(gone(self.form.clone()));
        }
        let measured: Measured = api.call::<BrandColorCheck>(&BrandColorCheckInput {
            color: color.to_owned(),
        })?;
        if measured.readable {
            return Ok(());
        }
        let (words, ratio) = if measured.on_tint < measured.needed {
            (&self.on_tint, measured.on_tint)
        } else {
            (&self.under_white, measured.under_white)
        };
        let words = words
            .replace("<ratio>", &format!("{ratio:.2}"))
            .replace("<needed>", &measured.needed.to_string());
        let nearest = measured
            .nearest
            .map(|nearest| self.nearest.replace("<color>", &nearest));
        Err(gone(
            format!("{words} {}", nearest.unwrap_or_default())
                .trim()
                .to_owned()
                .into(),
        ))
    }
}

fn change_link(
    board: &mut Board<Brand>,
    read: &Read,
    at: Option<usize>,
    window: &mut Window,
    cx: &mut Context<Board<Brand>>,
) {
    let links = read.brand.navigation.clone();
    let now = at.and_then(|at| links.get(at)).cloned().unwrap_or_default();
    let href = if now.href.is_empty() {
        "https://"
    } else {
        &now.href
    };
    let form = Form::new(window, cx, |form| {
        form.line("label", "admin.brand.linkLabelHint", &now.label)
            .needed()
            .line("href", "admin.brand.address", href)
            .needed();
    });
    let (version, here) = (read.parts.navigation.version, here(cx));
    let ask = asking(
        if at.is_some() {
            "admin.brand.navigation"
        } else {
            "admin.brand.linkAdd"
        },
        "admin.save",
        cx,
    );
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let link = Link {
            label: given.text("label"),
            href: given.text("href"),
        };
        let mut links = links.clone();
        match at.and_then(|at| links.get_mut(at)) {
            Some(place) => *place = link,
            None => links.push(link),
        }
        update(api, navigation(links, version), here.clone())
    });
}
fn navigation(links: Vec<Link>, expected_version: i64) -> Changes {
    let links = links.into_iter().map(|link| ValueItem {
        label: link.label,
        href: link.href,
    });
    Changes {
        navigation: Some(ows_api::admin::brand_update::Navigation {
            value: Some(Some(links.collect())),
            expected_version,
        }),
        ..Default::default()
    }
}

/// A picture is taken as the file is, like the page does: the server measures it and refuses what does not fit.
fn send_picture(
    board: &mut Board<Brand>,
    slot: &'static str,
    path: &Path,
    expected_version: i64,
    window: &mut Window,
    cx: &mut Context<Board<Brand>>,
) {
    let (path, wrong) = (path.to_owned(), cx.text("admin.brand.invalidImage"));
    let expected_workspace = here(cx);
    board.act(SAVED, window, cx, move |api| {
        let content = fs::read(&path).map_err(|_| gone(wrong.clone()))?;
        let input = BrandImageSetInput {
            slot: slot.into(),
            content: base64::engine::general_purpose::STANDARD.encode(content),
            expected_version,
            expected_workspace: expected_workspace.clone(),
        };
        api.call::<BrandImageSet>(&input)
            .map_err(|error| match error {
                ows_client::CallError::Refused(refused) if refused.code == "invalid_input" => {
                    gone(wrong.clone())
                }
                error => error,
            })
    });
}

impl Sheet for Brand {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &[admin!("brand")];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| api.call::<BrandSettingsGet>(&BrandSettingsGetInput {}))
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.brand.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.brand.lead"))
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        Body::Parts(vec![
            draw_names(board, read, window, cx),
            draw_places(board, read, window, cx),
            draw_look(read, cx),
            draw_links(read, cx),
        ])
    }
}
fn draw_names(
    board: &Board<Brand>,
    read: &Read,
    window: &mut Window,
    cx: &mut Context<Board<Brand>>,
) -> AnyElement {
    let now = read.clone();
    let edit = also(
        "change-names",
        "admin.change",
        cx,
        move |board, window, cx| {
            change_names(board, &now, window, cx);
        },
    );
    let is_public = here(cx).is_some_and(|here| here == DEFAULT_ORGANIZATION);
    let lead = cx.text(if is_public {
        "admin.brand.public"
    } else {
        "admin.brand.private"
    });
    let limits = [
        ("kilobytes", read.limits.image_kilobytes.into()),
        ("width", read.limits.image_width.into()),
        ("height", read.limits.image_height.into()),
    ];
    let limits = cx.text_with("admin.brand.imageLimits", &limits);
    let named = |part: &Part, none: SharedString| match part.value.as_str() {
        Some(value) if !value.is_empty() => format!("{value} ({})", source(part, cx)).into(),
        _ => none,
    };
    let rows = vec![
        (
            cx.text("admin.brand.productName"),
            named(
                &read.parts.product_name,
                cx.text("admin.workspace.brand.name"),
            ),
        ),
        (
            cx.text("admin.brand.name"),
            named(&read.parts.name, cx.text("admin.none")),
        ),
    ];
    let shared = read.brand.shared_logo.is_some() || read.brand.shared_logo_dark.is_some();
    let fallback = if shared {
        "admin.brand.otherTheme"
    } else {
        "admin.brand.builtIn"
    };
    let pictures: Parts = SHARED
        .into_iter()
        .map(|slot| draw_picture(board, read, slot, fallback, window, cx))
        .collect();
    block(cx.text("admin.brand.entry"), Some(lead), vec![edit], cx)
        .child(facts(rows, cx))
        .child(lines(pictures, cx))
        .child(quiet(limits, cx))
        .into_any_element()
}
fn draw_places(
    board: &Board<Brand>,
    read: &Read,
    window: &mut Window,
    cx: &mut Context<Board<Brand>>,
) -> AnyElement {
    let own = PLACES
        .iter()
        .filter(|slot| part(read, slot).1.is_some())
        .count();
    let is_open = board.sheet.places_open;
    let label = if is_open {
        "admin.brand.lessPlaces"
    } else {
        "admin.brand.morePlaces"
    };
    let turn = also("places", label, cx, |board, _, cx| {
        board.sheet.places_open = !board.sheet.places_open;
        cx.notify();
    });
    let lead = if own > 0 {
        counted("admin.brand.overrides", own, cx)
    } else {
        cx.text("admin.brand.advancedHint")
    };
    let pictures = is_open.then(|| {
        let pictures = PLACES
            .into_iter()
            .map(|slot| draw_picture(board, read, slot, "admin.brand.noOverride", window, cx));
        lines(pictures.collect(), cx)
    });
    block(cx.text("admin.brand.advanced"), Some(lead), vec![turn], cx)
        .children(pictures)
        .into_any_element()
}
fn draw_picture(
    board: &Board<Brand>,
    read: &Read,
    slot: &'static str,
    fallback: &str,
    window: &mut Window,
    cx: &mut Context<Board<Brand>>,
) -> AnyElement {
    let paint = cx.paint();
    let (now, logo) = part(read, slot);
    let version = now.version;
    // A picture for the dark theme is seen on what it is made for.
    let ground = if slot.ends_with("Dark") {
        gpui::rgb(0x131314).into()
    } else {
        paint.surface_container
    };
    let shown = match logo {
        Some(logo) => picture(&logo.url, window, cx).map_or_else(
            || div().into_any_element(),
            |picture| picture.max_w_full().max_h_full().into_any_element(),
        ),
        // The words take the width of the place, so that they break into lines instead of being cut off.
        None => div()
            .w_full()
            .px(px(6.))
            .text_center()
            .text_size(px(11.))
            .text_color(paint.on_surface_variant)
            .child(cx.text(fallback))
            .into_any_element(),
    };
    let ground = if logo.is_some() {
        ground
    } else {
        paint.surface_container
    };
    let front = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .w(px(150.))
        .h(px(56.))
        .p(px(4.))
        .overflow_hidden()
        .rounded(px(6.))
        .bg(ground)
        .child(shown);
    let label = if logo.is_some() {
        "admin.brand.replace"
    } else {
        "admin.brand.upload"
    };
    let send = Button::new(SharedString::from(format!("send {slot}")))
        .outline()
        .small()
        .disabled(board.busy)
        .label(cx.text(label))
        .on_click(cx.listener(move |_, _, window, cx| {
            files::choose(false, window, cx, move |board, paths, window, cx| {
                if let Some(path) = paths.first() {
                    send_picture(board, slot, path, version, window, cx);
                }
            });
        }))
        .named(format!("send {slot}"))
        .into_any_element();
    let mut back = vec![send];
    if !now.own.is_null() {
        let remove = cx.text(&format!("admin.brand.{slot}Remove"));
        back.push(
            icon_button(
                SharedString::from(format!("remove {slot}")),
                "delete",
                remove,
            )
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let here = here(cx);
                board.act(SAVED, window, cx, move |api| {
                    update(api, without(slot, version), here.clone())
                });
            }))
            .named(format!("remove {slot}"))
            .into_any_element(),
        );
    }
    line(
        Some(front.into_any_element()),
        cx.text(&format!("admin.brand.{slot}")),
        [cx.text(&format!("admin.brand.{slot}Hint"))],
        back,
        cx,
    )
    .into_any_element()
}
fn draw_look(read: &Read, cx: &mut Context<Board<Brand>>) -> AnyElement {
    let now = read.clone();
    let edit = also(
        "change-look",
        "admin.change",
        cx,
        move |board, window, cx| {
            change_look(board, &now, window, cx);
        },
    );
    let parts = &read.parts;
    let own = |part: &Part, prefix: &str| {
        let value = part.value.as_str().unwrap_or("default");
        cx.text(&format!("{prefix}{value}"))
    };
    let color = parts.color.value.as_str().map(str::to_owned);
    let rows = vec![
        (
            cx.text("admin.brand.color"),
            color
                .clone()
                .map_or_else(|| cx.text("admin.brand.colorNone"), Into::into),
        ),
        (
            cx.text("admin.brand.font"),
            own(&parts.font, "admin.brand.font."),
        ),
        (
            cx.text("admin.brand.shape"),
            own(&parts.shape, "admin.brand.shape."),
        ),
    ];
    // The steps that the server worked out from the color, from the lightest on.
    let ramp = read.brand.ramp.as_ref().map(|ramp| {
        let steps = [
            &ramp.n50, &ramp.n100, &ramp.n200, &ramp.n300, &ramp.n400, &ramp.n500, &ramp.n600,
            &ramp.n700, &ramp.n800, &ramp.n900,
        ];
        let steps = steps.map(|step| {
            let ink = Rgba::try_from(step.as_str())
                .map(Hsla::from)
                .unwrap_or_default();
            div().flex_1().h(px(28.)).bg(ink)
        });
        row()
            .w_full()
            .rounded(px(6.))
            .overflow_hidden()
            .children(steps)
    });
    block(
        cx.text("admin.brand.organization"),
        Some(cx.text("admin.brand.desktop")),
        vec![edit],
        cx,
    )
    .child(facts(rows, cx))
    .children(ramp)
    .into_any_element()
}
fn draw_links(read: &Read, cx: &mut Context<Board<Brand>>) -> AnyElement {
    let links = &read.brand.navigation;
    let mut actions = vec![];
    if (links.len() as i64) < read.limits.links {
        let now = read.clone();
        actions.push(also(
            "add-link",
            "admin.brand.linkAdd",
            cx,
            move |board, window, cx| {
                change_link(board, &now, None, window, cx);
            },
        ));
    }
    let rows = links.iter().enumerate().map(|(at, link)| {
        let now = read.clone();
        let id = SharedString::from(format!("edit link {at}"));
        let edit = icon_button(id.clone(), "edit", cx.text("admin.change"))
            .on_click(cx.listener(move |board, _, window, cx| {
                change_link(board, &now, Some(at), window, cx);
            }))
            .named(id)
            .into_any_element();
        let (mut rest, version) = (links.clone(), read.parts.navigation.version);
        rest.remove(at);
        let id = SharedString::from(format!("remove link {at}"));
        let number = [("number", (at + 1).into())];
        let remove = icon_button(
            id.clone(),
            "delete",
            cx.text_with("admin.brand.linkRemove", &number),
        )
        .on_click(cx.listener(move |board, _, window, cx| {
            let (rest, here) = (rest.clone(), here(cx));
            board.act(SAVED, window, cx, move |api| {
                update(api, navigation(rest.clone(), version), here.clone())
            });
        }))
        .named(id)
        .into_any_element();
        let href = SharedString::from(link.href.clone());
        line(None, link.label.clone(), [href], vec![edit, remove], cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let none = rows.is_empty().then(|| quiet(cx.text("admin.none"), cx));
    block(
        cx.text("admin.brand.navigation"),
        Some(counted(
            "admin.brand.navigationHint",
            read.limits.links as usize,
            cx,
        )),
        actions,
        cx,
    )
    .children(none)
    .child(lines(rows, cx))
    .into_any_element()
}
