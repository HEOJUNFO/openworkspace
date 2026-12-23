//! Apps, AI content disclosure: how what AI made is marked, for people and for machines, under the law of the place
//! the organization is in, and the record of what was marked.

use crate::common::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use ows_api::models::{
    DisclosureAuditList, DisclosureAuditListInput, DisclosureInspect, DisclosureInspectInput,
    DisclosureInspectOutput as Found, DisclosurePolicyGet, DisclosurePolicyGetInput,
    DisclosurePolicyGetOutput as Policy, DisclosurePolicySet, DisclosurePolicySetInput,
    disclosure_audit_list::Record,
    disclosure_policy_get::{Media, Styles},
    disclosure_policy_set::{Media as Media2, Styles as Styles2},
};
use std::path::Path;

type Page = Board<Disclosure>;
/// What is marked: its name, and the fields that hold its style, its place and its words.
const KINDS: [(&str, [&str; 3]); 5] = [
    ("media", ["media style", "media place", "media label"]),
    ("audio", ["audio style", "audio place", "audio label"]),
    ("text", ["text style", "text place", "text label"]),
    (
        "published",
        ["published style", "published place", "published label"],
    ),
    (
        "interaction",
        [
            "interaction style",
            "interaction place",
            "interaction label",
        ],
    ),
];
const PLACES: [&str; 6] = [
    "bottom-right",
    "bottom-left",
    "top-right",
    "top-left",
    "inline",
    "top-banner",
];

pub struct Disclosure {
    list: Entity<Records<Record>>,
}
fn kind_name(kind: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.models.disclosure.kind.{kind}"))
}
fn yes_or_no(yes: bool, cx: &App) -> SharedString {
    cx.text(if yes {
        "admin.models.disclosure.yes"
    } else {
        "admin.models.disclosure.no"
    })
}
fn style_of<'a>(styles: &'a Styles, kind: &str) -> Option<&'a Media> {
    match kind {
        "media" => styles.media.as_ref(),
        "audio" => styles.audio.as_ref(),
        "text" => styles.text.as_ref(),
        "published" => styles.published.as_ref(),
        _ => styles.interaction.as_ref(),
    }
}
impl Made for Disclosure {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let kinds = KINDS.map(|(kind, _)| Choice::from((kind, kind_name(kind, cx))));
        let kinds = all_and("admin.models.disclosure.allKinds", kinds, cx);
        let list = cx.new(|cx| {
            Records::<Record>::new(
                |record| record.id.clone(),
                |api, query| {
                    let input = DisclosureAuditListInput {
                        model_use: query.words(),
                        content_kind: query.get("kind"),
                        limit: Some(100),
                        ..Default::default()
                    };
                    Ok(api.call::<DisclosureAuditList>(&input)?.records.into())
                },
                window,
                cx,
            )
            .column("admin.models.disclosure.auditColUse", |record, _| {
                record.model_use.clone().into()
            })
            .column("admin.models.disclosure.colKind", |record, cx| {
                kind_name(&record.content_kind, cx)
            })
            .wide(170.)
            .column("admin.models.disclosure.auditColOrigin", |record, cx| {
                cx.text(&format!(
                    "admin.models.disclosure.origin.{}",
                    record.source_origin
                ))
            })
            .wide(100.)
            .column("admin.models.disclosure.inspectStandards", |record, _| {
                record.standards.join(", ").into()
            })
            .wide(150.)
            .column(
                "admin.models.disclosure.inspectHumanEdited",
                |record, cx| yes_or_no(record.human_edited, cx),
            )
            .wide(110.)
            .column("admin.models.disclosure.auditColTime", |record, cx| {
                when(Some(record.created_at as f64), cx)
            })
            .by(|record| record.created_at as f64)
            .wide(170.)
            .asked("admin.models.disclosure.filterModelUse", window, cx)
            .filtered("kind", kinds)
            .says("verified_user", "admin.models.disclosure.auditEmpty", None)
        });
        Self { list }
    }
}
impl Sheet for Disclosure {
    type Read = Policy;
    const FOLLOWS: &'static [&'static str] = &["models.", "region."];

    fn read(&self, _: &Route, _: &App) -> Reading<Policy> {
        reading(|api| api.call::<DisclosurePolicyGet>(&DisclosurePolicyGetInput {}))
    }
    fn title(&self, _: Option<&Policy>, cx: &App) -> SharedString {
        cx.text("admin.page.models.disclosure")
    }
    fn tabs(&self, _: &Policy) -> Vec<(&'static str, &'static str)> {
        vec![
            ("rules", "admin.disclosure.rules"),
            ("audit", "admin.models.disclosure.auditHeading"),
        ]
    }
    fn actions(board: &Page, _: &Policy, cx: &mut Context<Page>) -> Parts {
        if board.tab() == "audit" {
            return vec![];
        }
        let label = "admin.models.disclosure.inspectUploadAction";
        vec![
            also("inspect", label, cx, inspect_file),
            also(
                "inspect-drive",
                "admin.disclosure.inspectDrive",
                cx,
                inspect_in_drive,
            ),
            first("change", "admin.change", cx, change),
        ]
    }
    fn draw(board: &Page, policy: &Policy, _: &mut Window, cx: &mut Context<Page>) -> Body {
        if board.tab() == "audit" {
            let lead = lead("admin.models.disclosure.auditPrivacyNote", cx);
            return filling(vec![lead], board.sheet.list.clone());
        }
        let mut parts = vec![lead("admin.models.disclosure.lead", cx)];
        let models = Known::of(cx)
            .session
            .ready()
            .is_some_and(|session| session.models_configured);
        if !models {
            let none = cx.text("admin.models.disclosure.noModelNotice");
            parts.push(note("info", none, Tone::Plain, cx).into_any_element());
        }
        parts.push(draw_law(policy, cx));
        parts.push(draw_rules(policy, cx));
        parts.push(draw_styles(policy, cx));
        Body::Parts(parts)
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_law(policy: &Policy, cx: &App) -> AnyElement {
    let law = &policy.jurisdiction;
    let regime = cx.text(&format!("admin.models.disclosure.regime.{}", law.regime));
    let given = [
        ("region", law.region_id.clone().into()),
        ("regime", regime.to_string().into()),
    ];
    let line = cx.text_with("admin.models.disclosure.regionLine", &given);
    let title = cx.text("admin.models.disclosure.regimeHeading");
    let mut part = block(title, Some(line), vec![], cx).child(words(law.label.clone()));
    if !law.citation.is_empty() {
        part = part.child(quiet(law.citation.clone(), cx));
    }
    let never = cx.text("admin.models.disclosure.noRemovalNote");
    part.child(note("info", never, Tone::Plain, cx))
        .into_any_element()
}
fn draw_rules(policy: &Policy, cx: &App) -> AnyElement {
    let locks = &policy.locks;
    let explicit = locks.explicit_locked || locks.published_explicit_locked;
    let rows = [
        ("explicit", policy.explicit_enabled, explicit),
        ("implicit", policy.implicit_enabled, locks.implicit_locked),
        (
            "interaction",
            policy.interaction_enabled,
            locks.interaction_locked,
        ),
    ];
    let rows = rows.map(|(rule, on, locked)| {
        let mut back = Vec::new();
        if locked {
            let locked = cx.text("admin.models.disclosure.lockedByPolicy");
            back.push(state(locked, Tone::Look, cx).into_any_element());
        }
        let (words, tone) = if on {
            ("admin.models.learning.on", Tone::Good)
        } else {
            ("admin.models.learning.off", Tone::Plain)
        };
        back.push(state(cx.text(words), tone, cx).into_any_element());
        let name = cx.text(&format!("admin.models.disclosure.{rule}Label"));
        let help = cx.text(&format!("admin.models.disclosure.{rule}Help"));
        line(None, name, [help], back, cx).into_any_element()
    });
    let code = policy
        .service_provider_code
        .clone()
        .filter(|code| !code.is_empty());
    let code = match code {
        Some(code) => code.into(),
        None if policy.jurisdiction.service_provider_code_required => {
            cx.text("admin.models.disclosure.providerCodeRequired")
        }
        None => "\u{2014}".into(),
    };
    let code = vec![(cx.text("admin.models.disclosure.providerCodeLabel"), code)];
    let title = cx.text("admin.models.disclosure.policyHeading");
    block(title, None, vec![], cx)
        .child(lines(rows.into(), cx))
        .child(facts(code, cx))
        .into_any_element()
}
fn draw_styles(policy: &Policy, cx: &App) -> AnyElement {
    let rows = KINDS.map(|(kind, _)| {
        let style = style_of(&policy.styles, kind).cloned().unwrap_or_default();
        let named = |group: &str, value: Option<String>| match value {
            Some(value) => cx.text(&format!("admin.models.disclosure.{group}.{value}")),
            None => "\u{2014}".into(),
        };
        let own = style.label.filter(|label| !label.is_empty());
        let own = own.map(SharedString::from);
        let usual = || cx.text("admin.models.disclosure.defaultLabelPlaceholder");
        vec![
            words(kind_name(kind, cx)),
            words(named("style", style.style)),
            words(named("placement", style.placement)),
            words(own.unwrap_or_else(usual)),
        ]
    });
    let columns = [
        ("admin.models.disclosure.colKind", None),
        ("admin.models.disclosure.colStyle", Some(160.)),
        ("admin.models.disclosure.colPlacement", Some(140.)),
        ("admin.models.disclosure.colCustomLabel", None),
    ];
    let title = cx.text("admin.models.disclosure.stylesHeading");
    let rows = table(heads(&columns, cx), rows.into(), cx);
    block(title, None, vec![], cx)
        .child(rows)
        .into_any_element()
}

fn change(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(policy) = board.read.ready().cloned() else {
        return;
    };
    let places = choices("admin.models.disclosure.placement.", PLACES, cx);
    let allowed = policy.allowed_styles_by_kind.clone().unwrap_or_default();
    let locks = policy.locks.clone();
    let explicit_locked = locks.explicit_locked || locks.published_explicit_locked;
    let form = Form::new(window, cx, |form| {
        let hint = form
            .app()
            .text("admin.models.disclosure.providerCodePlaceholder");
        let usual = form
            .app()
            .text("admin.models.disclosure.defaultLabelPlaceholder");
        // What the law of the place asks for is not offered to be turned off.
        for (name, label, on, locked) in [
            (
                "explicit",
                "admin.models.disclosure.explicitLabel",
                policy.explicit_enabled,
                explicit_locked,
            ),
            (
                "implicit",
                "admin.models.disclosure.implicitLabel",
                policy.implicit_enabled,
                locks.implicit_locked,
            ),
            (
                "interaction",
                "admin.models.disclosure.interactionLabel",
                policy.interaction_enabled,
                locks.interaction_locked,
            ),
        ] {
            if !locked {
                form.yes(name, label, on);
            }
        }
        let code = policy.service_provider_code.as_deref().unwrap_or_default();
        form.line("code", "admin.models.disclosure.providerCodeLabel", code)
            .hint(hint)
            .help("admin.models.disclosure.providerCodeHelp");
        for (kind, [style, place, label]) in KINDS {
            let now = style_of(&policy.styles, kind).cloned().unwrap_or_default();
            let styles = allowed.get(kind).cloned().unwrap_or_default();
            let styles = styles.iter().map(|one| {
                let name = form
                    .app()
                    .text(&format!("admin.models.disclosure.style.{one}"));
                Choice::from((one.clone(), name))
            });
            let styles = styles.collect();
            form.heading(&format!("admin.models.disclosure.kind.{kind}"))
                .pick(
                    style,
                    "admin.models.disclosure.colStyle",
                    now.style.as_deref().unwrap_or_default(),
                    styles,
                )
                .pick(
                    place,
                    "admin.models.disclosure.colPlacement",
                    now.placement.as_deref().unwrap_or("inline"),
                    places.clone(),
                )
                .line(
                    label,
                    "admin.models.disclosure.colCustomLabel",
                    now.label.as_deref().unwrap_or_default(),
                )
                .hint(usual.clone());
        }
    });
    let title = "admin.models.disclosure.policyHeading";
    let ask = asking(title, "admin.models.disclosure.save", cx).width(560.);
    let said = "admin.models.disclosure.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let style = |[style, place, label]: [&str; 3]| {
            Some(Media2 {
                style: given.some(style),
                placement: given.some(place),
                label: given.some(label),
            })
        };
        let [media, audio, text, published, interaction] = KINDS.map(|(_, fields)| style(fields));
        let code = given.some("code");
        api.call::<DisclosurePolicySet>(&DisclosurePolicySetInput {
            explicit_enabled: (!explicit_locked).then(|| given.yes("explicit")),
            implicit_enabled: (!locks.implicit_locked).then(|| given.yes("implicit")),
            interaction_enabled: (!locks.interaction_locked).then(|| given.yes("interaction")),
            styles: Some(Styles2 {
                media,
                audio,
                text,
                published,
                interaction,
            }),
            service_provider_code: Some(Some(code.unwrap_or_default())),
        })
    });
}

fn media_type(path: &Path) -> Option<&'static str> {
    let ending = path.extension()?.to_string_lossy().to_lowercase();
    Some(match ending.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "pdf" => "application/pdf",
        _ => return None,
    })
}
fn inspect_file(_: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    files::choose(false, window, cx, |board, paths, window, cx| {
        let Some(path) = paths.into_iter().next() else {
            return;
        };
        let unread = cx.text("admin.models.processes.standards.fileReadFailed");
        let work = move |api: &Api| {
            let content = std::fs::read(&path).map_err(|_| gone(unread.clone()))?;
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            api.call::<DisclosureInspect>(&DisclosureInspectInput {
                content_base64: Some(STANDARD.encode(content)),
                media_type: media_type(&path).map(str::to_owned),
                filename: name,
                file_id: None,
            })
        };
        board.act_then(window, cx, work, |_, found, window, cx| {
            show(found, window, cx)
        });
    });
}
fn inspect_in_drive(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        form.line("file", "admin.disclosure.fileOrLink", "")
            .needed();
    });
    let title = "admin.models.disclosure.inspectorHeading";
    let ask = asking(title, "admin.models.disclosure.inspectAction", cx);
    let work = |api: &Api, given: &Given| {
        api.call::<DisclosureInspect>(&DisclosureInspectInput {
            file_id: Some(file_of(&given.text("file"))),
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, found, window, cx| {
        show(found, window, cx);
    });
}
fn show(found: Found, window: &mut Window, cx: &mut App) {
    let title = cx.text("admin.models.disclosure.inspectorHeading");
    tell(title, 560., move |_, cx| draw_found(&found, cx), window, cx);
}
fn draw_found(found: &Found, cx: &App) -> AnyElement {
    if !found.contains_ai_generated {
        let none = cx.text("admin.models.disclosure.inspectNone");
        return note("info", none, Tone::Plain, cx).into_any_element();
    }
    let or_none = |value: Option<String>| value.unwrap_or_else(|| "\u{2014}".into()).into();
    let standards = Some(found.standards.join(", ")).filter(|all| !all.is_empty());
    let mut told = vec![
        (
            cx.text("admin.models.disclosure.inspectStandards"),
            or_none(standards),
        ),
        (
            cx.text("admin.models.disclosure.inspectModelUse"),
            or_none(found.model_use.clone()),
        ),
        (
            cx.text("admin.models.disclosure.inspectHumanEdited"),
            yes_or_no(found.human_edited.unwrap_or_default(), cx),
        ),
    ];
    if let Some(code) = &found.service_provider_code {
        let label = cx.text("admin.models.disclosure.providerCodeLabel");
        told.push((label, code.clone().into()));
    }
    let detected = cx.text("admin.models.disclosure.inspectDetected");
    column()
        .gap(px(12.))
        .child(note("verified_user", detected, Tone::Good, cx))
        .child(facts(told, cx))
        .into_any_element()
}
