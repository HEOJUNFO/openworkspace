//! Account, Starter packs: departments, policies, skills, approvals and files that an organization can begin with, what
//! each would add, and taking one away again.

use crate::{common::*, settings::value::LANGUAGES};
use ows_api::organization::{
    StarterpackApply, StarterpackApplyInput, StarterpackList, StarterpackListInput,
    StarterpackListOutput as Packs, StarterpackPreview, StarterpackPreviewInput, StarterpackRemove,
    StarterpackRemoveInput,
    starterpack_list::{Applied, Name, Pack},
    starterpack_preview::Items,
};

const LOCALES: [&str; 2] = ["en-US", "zh-CN"];
const CATEGORIES: [&str; 5] = ["general", "finance-legal", "operations", "industry", "demo"];

pub struct Starter;
impl Made for Starter {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

fn category(pack: &str) -> &'static str {
    match pack {
        "finance" | "legal-procurement" => "finance-legal",
        "engineering" | "sales-support" | "consulting-agency" | "marketing-brand" => "operations",
        "simulated-company" => "demo",
        "blank" | "small-team" | "hr-admin" => "general",
        _ => "industry",
    }
}
/// A text of a pack in the reader's language: packs speak English and Chinese.
fn said(text: &Name, cx: &App) -> SharedString {
    let chinese = Workspace::of(cx).clock.language.tag() == "zh-CN";
    let words = if chinese && !text.zh_cn.is_empty() {
        &text.zh_cn
    } else {
        &text.en
    };
    words.clone().into()
}
fn is_applied(pack: &Pack) -> bool {
    pack.applied
        .as_ref()
        .is_some_and(|applied| applied.status == "applied")
}
/// How many things a pack added that it takes away again.
fn tracked(applied: &Applied) -> usize {
    let all = &applied.resources;
    let team = all.team.as_ref().map_or(0, |team| {
        let one = [
            &team.space_id,
            &team.group_id,
            &team.project_id,
            &team.flow_id,
        ];
        let one = one.into_iter().flatten().count();
        team.member_ids.len() + team.event_ids.len() + team.direct_ids.len() + one
    });
    team + all.department_ids.len()
        + all.org_role_ids.len()
        + usize::from(all.policies_drive_id.is_some())
        + all.policy_file_ids.len()
        + all.skill_ids.len()
        + all.approval_template_ids.len()
        + all.sample_file_ids.len()
}
/// How many a component of a pack holds.
fn size_of(pack: &Pack, component: &str) -> i64 {
    let counts = &pack.counts;
    match component {
        "departments" => counts.departments + counts.org_roles,
        "policiesDrive" => counts.policies_drive + counts.policy_docs,
        "skills" => counts.skills,
        "approvals" => counts.approvals,
        _ => counts.samples,
    }
}
fn items_of(items: &Items, component: &str) -> Vec<String> {
    match component {
        "departments" => [items.departments.clone(), items.org_roles.clone()].concat(),
        "policiesDrive" => {
            let drive = items.policies_drive_name.clone();
            drive.into_iter().chain(items.policy_docs.clone()).collect()
        }
        "skills" => items.skills.clone(),
        "approvals" => items.approvals.clone(),
        _ => items.samples.clone(),
    }
}

/// What a pack would add, before it does.
fn preview(
    board: &mut Board<Starter>,
    pack: Pack,
    locale: String,
    window: &mut Window,
    cx: &mut Context<Board<Starter>>,
) {
    let input = StarterpackPreviewInput {
        pack_id: pack.id.clone(),
        components: Some(pack.default_components.clone()),
        locale: Some(locale),
    };
    let work = move |api: &Api| api.call::<StarterpackPreview>(&input);
    board.act_then(window, cx, work, move |_, preview, window, cx| {
        let title = said(&pack.name, cx);
        let draw = move |_: &mut Window, cx: &mut App| {
            let parts = preview.components.iter().map(|component| {
                let name = cx.text(&format!(
                    "admin.organization.starterPack.component.{component}"
                ));
                let items = items_of(&preview.items, component).join(" \u{b7} ");
                column()
                    .gap(px(3.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(name))
                    .child(quiet(items, cx))
            });
            column()
                .gap(px(12.))
                .children(parts.collect::<Vec<_>>())
                .into_any_element()
        };
        tell(title, 620., draw, window, cx);
    });
}
fn apply(
    board: &mut Board<Starter>,
    pack: Pack,
    packs: &Packs,
    window: &mut Window,
    cx: &mut Context<Board<Starter>>,
) {
    let components = pack.default_components.iter().map(|component| {
        let count = [("count", size_of(&pack, component).into())];
        let name = cx.text(&format!(
            "admin.organization.starterPack.component.{component}"
        ));
        let count = cx.text_with("admin.organization.starterPack.itemCount", &count);
        let lead = cx.text(&format!(
            "admin.organization.starterPack.component.{component}.lead"
        ));
        Choice::from((component.clone(), name)).with(format!("{count} \u{b7} {lead}"))
    });
    let components: Vec<_> = components.collect();
    let locales = LANGUAGES.iter().filter(|(tag, _)| LOCALES.contains(tag));
    let locales = locales.copied().map(Choice::from).collect();
    let locale = packs
        .default_locale
        .clone()
        .unwrap_or_else(|| LOCALES[0].into());
    let (here, tagline) = (Known::organization_name(cx), said(&pack.tagline, cx));
    let form = Form::new(window, cx, |form| {
        form.note_of(tagline)
            .ticks(
                "components",
                "admin.organization.starterPack.componentsHeading",
                pack.default_components.clone(),
                components,
            )
            .needed()
            .one(
                "locale",
                "admin.organization.starterPack.language",
                &locale,
                locales,
            )
            .note("admin.organization.starterPack.safetyNote");
    });
    let title = with(
        "admin.organization.starterPack.addTo",
        "name",
        here.to_string(),
        cx,
    );
    let ask = Ask::new(title, cx.text("admin.organization.starterPack.applyAction")).width(620.);
    let (id, name) = (pack.id.clone(), said(&pack.name, cx));
    let work = move |api: &Api, given: &Given| {
        api.call::<StarterpackApply>(&StarterpackApplyInput {
            pack_id: id.clone(),
            with_team: None,
            components: Some(given.many("components")),
            locale: given.some("locale"),
        })
    };
    board.ask_then(ask, form, window, cx, work, move |board, _, window, cx| {
        let words = with(
            "admin.organization.starterPack.appliedNotice",
            "name",
            name.clone(),
            cx,
        );
        toast(words, window, cx);
        board.touched(cx);
    });
}
/// Its files go to the bin and its sample people away: how much that is, is said before.
fn remove(
    board: &mut Board<Starter>,
    pack: &Pack,
    window: &mut Window,
    cx: &mut Context<Board<Starter>>,
) {
    let applied = pack.applied.as_ref();
    let count = applied.map_or(0, tracked);
    let mut lead = counted("admin.organization.starterPack.cleanup", count, cx).to_string();
    if applied.is_some_and(|applied| applied.resources.team.is_some()) {
        lead = format!(
            "{lead}\n\n{}",
            cx.text("admin.organization.demo.teamCleanup")
        );
    }
    let words = (
        with(
            "admin.organization.starterPack.confirm",
            "name",
            said(&pack.name, cx),
            cx,
        ),
        lead.into(),
        cx.text("admin.organization.starterPack.removeAction"),
    );
    let id = pack.id.clone();
    board.sure(
        words,
        true,
        "admin.starter.removed",
        window,
        cx,
        move |api| {
            let pack_id = id.clone();
            api.call::<StarterpackRemove>(&StarterpackRemoveInput { pack_id })
        },
    );
}

impl Sheet for Starter {
    type Read = Packs;
    const FOLLOWS: &'static [&'static str] = &["organization.starterpack"];

    fn read(&self, _: &Route, cx: &App) -> Reading<Packs> {
        let locale = Some(Workspace::of(cx).clock.language.tag().to_owned());
        reading(move |api| api.call::<StarterpackList>(&StarterpackListInput { locale }))
    }
    fn title(&self, _: Option<&Packs>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.starterPacks")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        let here = Known::organization_name(cx).to_string();
        Some(with(
            "admin.organization.starterPack.scope",
            "name",
            here,
            cx,
        ))
    }
    fn draw(
        board: &Board<Self>,
        packs: &Packs,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let applied: Vec<_> = packs
            .packs
            .iter()
            .filter(|pack| pack.id != "blank" && is_applied(pack))
            .collect();
        let mut parts = vec![];
        if !applied.is_empty() {
            let rows = applied
                .into_iter()
                .map(|pack| draw_applied(board, pack, cx));
            let rows = rows.collect();
            let title = cx.text("admin.organization.starterPack.appliedHeading");
            parts.push(
                block(title, None, vec![], cx)
                    .child(lines(rows, cx))
                    .into_any_element(),
            );
        }
        for each in CATEGORIES {
            let rows = packs.packs.iter();
            let rows = rows.filter(|pack| pack.id != "blank" && category(&pack.id) == each);
            let rows: Parts = rows.map(|pack| draw_pack(board, pack, packs, cx)).collect();
            if !rows.is_empty() {
                let title = cx.text(&format!("admin.organization.starterPack.category.{each}"));
                parts.push(
                    block(title, None, vec![], cx)
                        .child(lines(rows, cx))
                        .into_any_element(),
                );
            }
        }
        Body::Parts(parts)
    }
}
fn draw_applied(
    board: &Board<Starter>,
    pack: &Pack,
    cx: &mut Context<Board<Starter>>,
) -> AnyElement {
    let applied = pack.applied.as_ref();
    let given = [
        (
            "date",
            day(applied.map(|applied| applied.applied_at), cx)
                .to_string()
                .into(),
        ),
        ("count", applied.map_or(0, tracked).into()),
    ];
    let meta = cx.text_with("admin.organization.starterPack.appliedMeta", &given);
    let one = pack.clone();
    let name = SharedString::from(format!("remove {}", pack.id));
    let remove = Button::new(name.clone())
        .outline()
        .small()
        .disabled(board.busy)
        .label(cx.text("admin.organization.starterPack.removeAction"))
        .on_click(cx.listener(move |board, _, window, cx| remove(board, &one, window, cx)))
        .named(name)
        .into_any_element();
    line(None, said(&pack.name, cx), [meta], vec![remove], cx).into_any_element()
}
fn draw_pack(
    board: &Board<Starter>,
    pack: &Pack,
    packs: &Packs,
    cx: &mut Context<Board<Starter>>,
) -> AnyElement {
    let locale = packs
        .default_locale
        .clone()
        .unwrap_or_else(|| LOCALES[0].into());
    let one = pack.clone();
    let name = SharedString::from(format!("see {}", pack.id));
    let see = Button::new(name.clone())
        .link()
        .small()
        .label(cx.text("admin.starter.see"))
        .on_click(cx.listener(move |board, _, window, cx| {
            preview(board, one.clone(), locale.clone(), window, cx);
        }))
        .named(name)
        .into_any_element();
    let mut back = vec![see];
    if is_applied(pack) {
        let words = cx.text("admin.organization.starterPack.statusApplied");
        back.push(state(words, Tone::Good, cx).into_any_element());
    } else {
        let (one, all) = (pack.clone(), packs.clone());
        let name = SharedString::from(format!("apply {}", pack.id));
        back.push(
            Button::new(name.clone())
                .outline()
                .small()
                .disabled(board.busy)
                .label(cx.text("admin.starter.add"))
                .on_click(cx.listener(move |board, _, window, cx| {
                    apply(board, one.clone(), &all, window, cx);
                }))
                .named(name)
                .into_any_element(),
        );
    }
    let under = [said(&pack.description, cx), said(&pack.audience, cx)];
    line(None, said(&pack.name, cx), under, back, cx).into_any_element()
}
